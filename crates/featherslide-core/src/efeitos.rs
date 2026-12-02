//! Design, Transições e Animações: comandos da sessão que mexem no tema, na transição de
//! cada slide e na animação de cada elemento. A reprodução (o que se vê na apresentação) é
//! da interface; aqui está o que se grava e a ordem em que as animações acontecem.

use crate::modelo::{Animacao, InicioAnimacao, Papel, TipoAnimacao, Transicao};
use crate::sessao::{Mudanca, Sessao};
use crate::temas;

/// Um passo da apresentação de um slide: os elementos que entram juntos (com o atraso de
/// cada um, em segundos, contado desde o começo do passo) e quanto o passo dura no total.
#[derive(Clone, Debug, PartialEq)]
pub struct PassoDeAnimacao {
    pub elementos: Vec<(u64, f32)>,
    pub duracao: f32,
}

impl Sessao {
    /// O tema da apresentação (id).
    pub fn tema_atual(&self) -> &str {
        if self.ap.tema.is_empty() { temas::TEMAS[0].id } else { &self.ap.tema }
    }

    /// Aplica o tema à apresentação inteira.
    pub fn tema_aplicar(&mut self, id: &str) -> Result<Mudanca, String> {
        if !temas::TEMAS.iter().any(|t| t.id == id) {
            return Err("Esse tema não existe.".into());
        }
        self.editar(|s| {
            temas::aplicar(&mut s.ap, id);
            Ok(((0..s.ap.slides.len()).collect(), false))
        })
    }

    /// A transição do slide atual (e, com `todos`, de todos os slides).
    pub fn transicao_definir(&mut self, t: Transicao, todos: bool) -> Result<Mudanca, String> {
        if !(0.05..=10.0).contains(&t.duracao) {
            return Err("A duração da transição deve ficar entre 0,05 e 10 segundos.".into());
        }
        self.editar(|s| {
            let alvos: Vec<usize> = if todos { (0..s.ap.slides.len()).collect() } else { vec![s.atual] };
            for &i in &alvos {
                s.ap.slides[i].transicao = t.clone();
            }
            Ok((alvos, false))
        })
    }

    /// Os tempos de um ensaio (id do slide, segundos na tela) viram o "avançar depois de" de
    /// cada slide, numa edição só (um Ctrl+Z desfaz). Slides fora do ensaio não mudam.
    pub fn tempos_do_ensaio(&mut self, tempos: &[(u64, f32)]) -> Result<Mudanca, String> {
        if tempos.is_empty() {
            return Err("O ensaio não passou por nenhum slide.".into());
        }
        self.editar(|s| {
            let mut mudados = Vec::new();
            for (i, slide) in s.ap.slides.iter_mut().enumerate() {
                if let Some(&(_, seg)) = tempos.iter().find(|(id, _)| *id == slide.id) {
                    // 0 quer dizer "ao clicar": um slide passado rápido fica com 0,1 s.
                    slide.transicao.apos = ((seg * 10.0).round() / 10.0).clamp(0.1, 3600.0);
                    mudados.push(i);
                }
            }
            Ok((mudados, false))
        })
    }

    /// A animação dos elementos selecionados.
    pub fn animacao_definir(&mut self, a: Animacao) -> Result<Mudanca, String> {
        self.exigir_selecao()?;
        if !(0.05..=20.0).contains(&a.duracao) || !(0.0..=30.0).contains(&a.atraso) {
            return Err("Duração ou atraso fora do limite.".into());
        }
        self.editar(|s| {
            // A ordem fica com o elemento; quem passa a ser animado num slide já ordenado vai para o fim.
            let mut ultima = s.slide().elementos.iter().map(|e| e.animacao.ordem).max().unwrap_or(0);
            for e in s.selecionados_mut() {
                let ordem = match e.animacao.ordem {
                    0 if ultima > 0 => {
                        ultima += 1;
                        ultima
                    }
                    o => o,
                };
                e.animacao = Animacao { ordem, ..a.clone() };
            }
            Ok((vec![s.atual], false))
        })
    }

    /// Troca a ordem da animação do elemento `id` com a do vizinho na sequência (`-1` antes, `1` depois).
    /// Só a sequência muda (`Animacao::ordem`, todos os animados renumerados); a pilha fica como está.
    pub fn animacao_ordem(&mut self, id: u64, delta: i32) -> Result<Mudanca, String> {
        self.editar(|s| {
            let mut fila: Vec<u64> = Self::animados_em_ordem(s.slide());
            let pos = fila.iter().position(|&i| i == id).ok_or("Esse elemento não tem animação.")?;
            let alvo = pos as i32 + delta.signum();
            if alvo < 0 || alvo as usize >= fila.len() {
                return Err("Já está no limite da ordem.".into());
            }
            fila.swap(pos, alvo as usize);
            for e in &mut s.slide_mut().elementos {
                if let Some(n) = fila.iter().position(|&i| i == e.id) {
                    e.animacao.ordem = n as u32 + 1;
                }
            }
            Ok((vec![s.atual], false))
        })
    }

    /// Os ids dos elementos animados do slide, na ordem em que tocam.
    fn animados_em_ordem(s: &crate::modelo::Slide) -> Vec<u64> {
        let mut v: Vec<&crate::modelo::Elemento> = s.elementos.iter().filter(|e| e.papel != Papel::Fundo && e.animacao.tipo != TipoAnimacao::Nenhuma).collect();
        v.sort_by_key(|e| e.animacao.ordem);
        v.into_iter().map(|e| e.id).collect()
    }

    /// Os elementos do slide `indice` com animação, na ordem em que acontecem.
    pub fn animacoes_do_slide(&self, indice: usize) -> Vec<(u64, Animacao)> {
        let Some(s) = self.ap.slides.get(indice) else { return Vec::new() };
        let mut v = Vec::new();
        let mut animados: Vec<&crate::modelo::Elemento> = s.elementos.iter().filter(|e| e.papel != Papel::Fundo && e.animacao.tipo != TipoAnimacao::Nenhuma).collect();
        animados.sort_by_key(|e| e.animacao.ordem);
        for e in animados {
            v.push((e.id, e.animacao.clone()));
            // Por parágrafo: os seguintes entram cada um no seu passo ("com a anterior" vira "após a anterior").
            let mut seguinte = e.animacao.clone();
            if seguinte.inicio == InicioAnimacao::ComAnterior {
                seguinte.inicio = InicioAnimacao::AposAnterior;
            }
            v.extend((1..paragrafos_animados(e)).map(|k| (parte_id(e.id, k), seguinte.clone())));
        }
        v
    }

    /// Os passos da apresentação do slide `indice`: cada clique dispara um passo. "Ao clicar"
    /// abre um passo novo; "com a anterior" entra junto; "após a anterior" entra quando o
    /// anterior termina. O primeiro elemento sempre abre um passo.
    pub fn passos_de_animacao(&self, indice: usize) -> Vec<PassoDeAnimacao> {
        let mut passos: Vec<PassoDeAnimacao> = Vec::new();
        let mut fim_do_anterior = 0.0_f32;
        for (id, a) in self.animacoes_do_slide(indice) {
            let abre = a.inicio == InicioAnimacao::AoClicar || passos.is_empty();
            if abre {
                passos.push(PassoDeAnimacao { elementos: Vec::new(), duracao: 0.0 });
                fim_do_anterior = 0.0;
            }
            let passo = passos.last_mut().expect("passo aberto");
            let comeco = match a.inicio {
                InicioAnimacao::AposAnterior if !abre => fim_do_anterior + a.atraso,
                _ => a.atraso,
            };
            passo.elementos.push((id, comeco));
            fim_do_anterior = comeco + a.duracao;
            passo.duracao = passo.duracao.max(fim_do_anterior);
        }
        passos
    }
}

/// O id da parte `k` (k ≥ 1) de um elemento animado por parágrafo; a parte 0 é o próprio elemento.
pub fn parte_id(id: u64, k: usize) -> u64 {
    id.wrapping_add((k as u64) << 40)
}

/// Em quantos passos o texto do elemento entra: um por parágrafo com texto quando animado por
/// parágrafo, senão um.
pub fn paragrafos_animados(e: &crate::modelo::Elemento) -> usize {
    // Id enorme (arquivo forjado) não divide: `parte_id` passaria do u64 ou cairia no id de outro.
    if !e.animacao.por_paragrafo || !e.tipo.aceita_texto() || e.id >= 1 << 40 {
        return 1;
    }
    e.texto.split('\n').filter(|p| !p.trim().is_empty()).count().clamp(1, 1 << 20)
}

/// Na apresentação, cada elemento animado por parágrafo vira uma parte por parágrafo: a 0 leva a
/// caixa (fundo, contorno, sombra) e o 1º parágrafo; as outras, só as linhas do seu parágrafo.
/// Linhas vazias ficam com o parágrafo de antes.
pub(crate) fn dividir_por_paragrafo(q: &mut crate::quadro::Quadro, slide: &crate::modelo::Slide) {
    let alvos: Vec<u64> = slide.elementos.iter().filter(|e| e.animacao.tipo != TipoAnimacao::Nenhuma && paragrafos_animados(e) > 1).map(|e| e.id).collect();
    if alvos.is_empty() {
        return;
    }
    let mut saida = Vec::with_capacity(q.elementos.len());
    for el in std::mem::take(&mut q.elementos) {
        if !alvos.contains(&el.id) {
            saida.push(el);
            continue;
        }
        let mut grupos: Vec<Vec<crate::quadro::LinhaDeTexto>> = vec![Vec::new()];
        let mut ultimo = None;
        for l in &el.linhas {
            let vazia = l.texto.trim().is_empty();
            let com_texto = grupos.last().is_some_and(|g| g.iter().any(|x| !x.texto.trim().is_empty()));
            if !vazia && com_texto && ultimo != Some(l.paragrafo) {
                grupos.push(Vec::new());
            }
            if !vazia {
                ultimo = Some(l.paragrafo);
            }
            grupos.last_mut().expect("um grupo").push(l.clone());
        }
        for (k, linhas) in grupos.into_iter().enumerate() {
            let mut parte = if k == 0 { el.clone() } else {
                let mut p = el.clone();
                p.id = parte_id(el.id, k);
                p.preenchimento.clear();
                p.gradiente = None;
                p.contorno.clear();
                p.espessura = 0.0;
                p.sombra = None;
                p.primitivas.clear();
                p.imagem = Default::default();
                p
            };
            parte.linhas = linhas;
            saida.push(parte);
        }
    }
    q.elementos = saida;
}

#[cfg(test)]
mod testes {
    use crate::sessao::Sessao;

    #[test]
    fn por_paragrafo_cada_marcador_e_um_passo_e_uma_parte() {
        use crate::modelo::{Animacao, TipoAnimacao};
        let mut s = Sessao::default();
        s.slide_novo("titulo_conteudo").unwrap();
        let id = s.slide().elementos[1].id;
        s.texto_definir(id, "• um\n\n• dois com bastante texto para quebrar em mais de uma linha dentro da caixa do corpo do slide e seguir adiante, ainda mais longo do que a largura inteira da caixa\n• três").unwrap();
        s.selecionar_por_id(id);
        s.animacao_definir(Animacao { tipo: TipoAnimacao::Surgir, por_paragrafo: true, ..Animacao::default() }).unwrap();
        let i = s.atual();
        assert_eq!(s.passos_de_animacao(i).len(), 3, "um clique por marcador");
        let q = s.quadro(i, None, false).unwrap().unwrap();
        let partes: Vec<_> = q.elementos.iter().filter(|e| e.id & ((1 << 40) - 1) == id).collect();
        assert_eq!(partes.len(), 3);
        assert!(partes[1].linhas.len() > 1 && partes[1].linhas[0].texto.starts_with("• dois"), "{:?}", partes[1].linhas);
        assert!(partes[2].linhas[0].texto.starts_with("• três"));
        assert!(partes[1].preenchimento.is_empty() && partes[1].primitivas.is_empty());
        // No editor a caixa continua uma só.
        assert_eq!(s.quadro(i, None, true).unwrap().unwrap().elementos.iter().filter(|e| e.id & ((1 << 40) - 1) == id).count(), 1);
    }

    #[test]
    fn mudar_a_ordem_da_animacao_nao_mexe_em_quem_fica_na_frente() {
        use crate::modelo::{Animacao, TipoAnimacao};
        let mut s = Sessao::default();
        s.slide_novo("em_branco").unwrap();
        for _ in 0..3 {
            s.elemento_inserir(crate::modelo::Tipo::Retangulo, None, None).unwrap();
            s.animacao_definir(Animacao { tipo: TipoAnimacao::Esmaecer, ..Animacao::default() }).unwrap();
        }
        let pilha: Vec<u64> = s.slide().elementos.iter().map(|e| e.id).collect();
        let ultimo = pilha[2];
        s.animacao_ordem(ultimo, -1).unwrap();
        s.animacao_ordem(ultimo, -1).unwrap();
        assert_eq!(s.slide().elementos.iter().map(|e| e.id).collect::<Vec<_>>(), pilha, "a pilha fica");
        let tocam: Vec<u64> = s.animacoes_do_slide(s.atual()).into_iter().map(|(id, _)| id).collect();
        assert_eq!(tocam, vec![pilha[2], pilha[0], pilha[1]]);
        // Animar outro depois de ordenar põe ele no fim da sequência.
        s.elemento_inserir(crate::modelo::Tipo::Retangulo, None, None).unwrap();
        s.animacao_definir(Animacao { tipo: TipoAnimacao::Aparecer, ..Animacao::default() }).unwrap();
        let novo = s.slide().elementos.last().unwrap().id;
        assert_eq!(s.animacoes_do_slide(s.atual()).last().unwrap().0, novo);
    }

    #[test]
    fn id_enorme_nao_se_divide_por_paragrafo() {
        use crate::modelo::{Animacao, Elemento, TipoAnimacao};
        let e = Elemento { id: u64::MAX - 1, texto: "a\nb\nc".into(), animacao: Animacao { tipo: TipoAnimacao::Esmaecer, por_paragrafo: true, ..Animacao::default() }, ..Elemento::default() };
        assert_eq!(super::paragrafos_animados(&e), 1);
    }

    #[test]
    fn tempos_do_ensaio_viram_avanco_automatico_com_um_desfazer() {
        let mut s = Sessao::default();
        s.slide_novo("em_branco").unwrap();
        s.slide_novo("em_branco").unwrap();
        let ids: Vec<u64> = s.apresentacao().slides.iter().map(|sl| sl.id).collect();
        s.tempos_do_ensaio(&[(ids[0], 12.34), (ids[2], 0.0)]).unwrap();
        let apos: Vec<f32> = s.apresentacao().slides.iter().map(|sl| sl.transicao.apos).collect();
        assert_eq!(apos, vec![12.3, 0.0, 0.1], "o slide 2 ficou fora do ensaio; o 3 passou rápido");
        s.desfazer().unwrap();
        assert!(s.apresentacao().slides.iter().all(|sl| sl.transicao.apos == 0.0));
        assert!(s.tempos_do_ensaio(&[]).is_err());
    }
}
