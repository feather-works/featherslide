//! Desfazer e refazer: antes de cada edição a apresentação inteira é guardada (um
//! retrato). Na pilha, os slides iguais aos do passo vizinho são compartilhados: um
//! passo custa os slides que mudaram, não a apresentação. Depois de desfazer, só os slides que de fato
//! mudaram ganham versão nova (as outras miniaturas ficam).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::modelo::Slide;
use crate::sessao::{Mudanca, Retrato, Sessao};

/// Quantos passos o desfazer guarda.
const PASSOS: usize = 200;

/// Um retrato guardado na pilha: `resto.ap.slides` fica vazio e os slides vão em `slides`.
#[derive(Clone)]
pub(crate) struct Passo {
    resto: Retrato,
    slides: Vec<Arc<Slide>>,
}

impl Passo {
    /// O retrato inteiro de volta (só copia o slide que outro passo ainda usa).
    fn abrir(self) -> Retrato {
        let mut r = self.resto;
        r.ap.slides = self.slides.into_iter().map(Arc::unwrap_or_clone).collect();
        r
    }
}

/// A pilha do desfazer (ou do refazer). Sem compartilhar, 200 passos em 200 slides gastavam 356 MB.
#[derive(Clone, Default)]
pub(crate) struct Passos(Vec<Passo>);

impl Passos {
    /// Guarda o retrato; passando do teto, o mais antigo sai.
    pub(crate) fn push(&mut self, mut r: Retrato) {
        let vizinho: HashMap<u64, &Arc<Slide>> = self.0.last().map(|p| p.slides.iter().map(|s| (s.id, s)).collect()).unwrap_or_default();
        let slides = std::mem::take(&mut r.ap.slides).into_iter().map(|s| match vizinho.get(&s.id) {
            Some(v) if ***v == s => Arc::clone(v),
            _ => Arc::new(s),
        }).collect();
        self.0.push(Passo { resto: r, slides });
        if self.0.len() > PASSOS {
            self.0.remove(0);
        }
    }

    pub(crate) fn pop(&mut self) -> Option<Passo> {
        self.0.pop()
    }

    /// Põe `p` no lugar do último passo (duas edições que viram uma).
    pub(crate) fn trocar_ultimo(&mut self, p: Option<Passo>) {
        if let (Some(p), Some(ultimo)) = (p, self.0.last_mut()) {
            *ultimo = p;
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn clear(&mut self) {
        self.0.clear();
    }

    fn truncate(&mut self, n: usize) {
        self.0.truncate(n);
    }
}

/// `Elemento::destino` é a posição do slide (1 = o primeiro): quando a lista muda (mover, excluir,
/// inserir), o gatilho segue o mesmo slide; se ele saiu, o gatilho fica sem destino. Só nos slides
/// que já existiam: os novos (colar, importar, duplicar) chegam com o destino já contado na lista nova.
fn seguir_destinos(antes: &[Slide], depois: &mut [Slide]) {
    let velhos: std::collections::HashSet<u64> = antes.iter().map(|s| s.id).collect();
    let posicao: HashMap<u64, u32> = depois.iter().enumerate().map(|(i, s)| (s.id, i as u32 + 1)).collect();
    for s in depois.iter_mut().filter(|s| velhos.contains(&s.id)) {
        for e in s.elementos.iter_mut().filter(|e| e.destino > 0) {
            if let Some(alvo) = antes.get(e.destino as usize - 1) {
                e.destino = posicao.get(&alvo.id).copied().unwrap_or(0);
            }
        }
    }
}

impl Sessao {
    pub(crate) fn retrato(&self) -> Retrato {
        Retrato { ap: self.ap.clone(), atual: self.atual, selecao: self.selecao.clone() }
    }

    /// Roda `f` como uma edição: guarda o retrato antes e, se `f` recusar, nada fica.
    /// `f` devolve os índices dos slides tocados e se a lista de slides mudou.
    pub(crate) fn editar(&mut self, f: impl FnOnce(&mut Self) -> Result<(Vec<usize>, bool), String>) -> Result<Mudanca, String> {
        self.confirmar_previa();
        let antes = self.retrato();
        match f(self) {
            Ok((slides, lista)) => {
                if lista && self.no_mestre {
                    self.restaurar(antes);
                    return Err("Feche o slide mestre para mexer na lista de slides.".into());
                }
                // Com o mestre aberto só ele muda: fundo, layout, transição ou ocultar iam para o slide escondido atrás.
                if self.no_mestre && self.ap.slides != antes.ap.slides {
                    self.restaurar(antes);
                    return Err("Feche o slide mestre para mudar os slides.".into());
                }
                // O mestre aparece em todos: mudou ele, mudaram todos os slides.
                let slides = if self.no_mestre { (0..self.ap.slides.len()).collect() } else { slides };
                if lista {
                    seguir_destinos(&antes.ap.slides, &mut self.ap.slides);
                }
                for slide in &mut self.ap.slides { crate::outras_galerias::atualizar_conectores(slide); }
                // Texto que mudou (digitado, Substituir, Tópicos, MCP…) deixa de ter o tamanho do .pptx: volta a caber sozinho.
                for &i in &slides {
                    let (Some(novo), Some(velho)) = (self.ap.slides.get_mut(i), antes.ap.slides.get(i)) else { continue };
                    for e in novo.elementos.iter_mut().filter(|e| e.sem_encolher) {
                        if velho.elementos.iter().find(|v| v.id == e.id).is_some_and(|v| v.texto != e.texto) {
                            e.sem_encolher = false;
                        }
                    }
                }
                self.desfazer.push(antes);
                self.refazer.clear();
                Ok(self.mudou(slides, lista))
            }
            Err(e) => {
                self.restaurar(antes);
                Err(e)
            }
        }
    }

    /// Anota a mudança: versão nova, slides tocados com versão nova, documento sujo.
    pub(crate) fn mudou(&mut self, slides: Vec<usize>, lista: bool) -> Mudanca {
        self.versao += 1;
        // Estatísticas de edição são metadados automáticos: não dependem do teclado ou de login.
        let agora = Instant::now();
        if let Some(ultima) = self.ultima_edicao {
            // Intervalos longos representam inatividade; não contar tempo com o app ocioso.
            let intervalo = agora.saturating_duration_since(ultima).as_secs();
            if (1..=300).contains(&intervalo) {
                self.ap.metadados.tempo_edicao_segundos = self.ap.metadados
                    .tempo_edicao_segundos.saturating_add(intervalo);
            }
        }
        self.ultima_edicao = Some(agora);
        self.ap.metadados.modificado_em_utc = crate::metadados::agora_utc();
        self.ap.metadados.revisoes = self.ap.metadados.revisoes.saturating_add(1);
        if !self.ap.autor.is_empty() {
            self.ap.metadados.ultimo_autor.clone_from(&self.ap.autor);
        }
        if self.ap.metadados.criado_em_utc == 0 {
            self.ap.metadados.criado_em_utc = self.ap.metadados.modificado_em_utc;
        }
        if self.ap.metadados.identificador.is_empty() {
            self.ap.metadados.identificador = crate::metadados::novo_identificador();
        }
        for &i in &slides {
            if let Some(s) = self.ap.slides.get(i) {
                *self.versoes.entry(s.id).or_insert(0) += 1;
            }
        }
        self.sujo = true;
        Mudanca { versao: self.versao, slides, lista }
    }

    fn restaurar(&mut self, r: Retrato) {
        self.ap = r.ap;
        self.atual = r.atual.min(self.ap.slides.len().saturating_sub(1));
        self.selecao = r.selecao;
    }

    /// Troca o estado atual pelo retrato e devolve o que mudou de fato.
    fn trocar(&mut self, r: Retrato) -> Mudanca {
        let antigos: HashMap<u64, Slide> = self.ap.slides.iter().map(|s| (s.id, s.clone())).collect();
        let ordem_antiga: Vec<u64> = self.ap.slides.iter().map(|s| s.id).collect();
        let mestre_antigo = self.ap.mestre.clone();
        // Desfazer altera o conteúdo, mas não volta o relógio nem o contador de revisões.
        let revisoes = self.ap.metadados.revisoes;
        let tempo = self.ap.metadados.tempo_edicao_segundos;
        let criado = self.ap.metadados.criado_em_utc;
        let id = self.ap.metadados.identificador.clone();
        self.restaurar(r);
        // Desfazer até antes de o mestre existir: o editor volta aos slides (senão o "mestre" seria o slide 1).
        if self.no_mestre && self.ap.mestre.is_none() {
            self.no_mestre = false;
        }
        self.ap.metadados.revisoes = self.ap.metadados.revisoes.max(revisoes);
        self.ap.metadados.tempo_edicao_segundos = self.ap.metadados.tempo_edicao_segundos.max(tempo);
        if criado != 0 { self.ap.metadados.criado_em_utc = criado; }
        if !id.is_empty() { self.ap.metadados.identificador = id; }
        let mestre_mudou = self.ap.mestre != mestre_antigo;
        let tocados: Vec<usize> = self.ap.slides.iter().enumerate().filter(|(_, s)| mestre_mudou || antigos.get(&s.id) != Some(s)).map(|(i, _)| i).collect();
        let lista = ordem_antiga != self.ap.slides.iter().map(|s| s.id).collect::<Vec<_>>();
        self.mudou(tocados, lista)
    }

    /// Fecha a prévia em andamento: o estado de antes dela vira um único passo do desfazer
    /// (cor antiga → cor nova), não um passo por movimento do mouse.
    pub fn confirmar_previa(&mut self) {
        if let Some(antes) = self.previa.take() {
            self.desfazer.push(antes);
            self.refazer.clear();
        }
    }

    /// Descarta a prévia sem criar um passo de desfazer nem alterar os metadados originais.
    pub fn cancelar_previa(&mut self)->Option<Mudanca>{
        let antes=self.previa.take()?;
        let meta=antes.ap.metadados.clone();let sujo=self.previa_sujo;
        let m=self.trocar(antes);self.ap.metadados=meta;self.sujo=sujo;Some(m)
    }

    /// Quantos passos de desfazer existem agora: a marca para [`Sessao::juntar_desfazer_desde`].
    pub fn marca_desfazer(&self) -> usize {
        self.desfazer.len()
    }

    /// Junta num passo só tudo o que foi editado depois de `marca` (um pedido do agente do MCP
    /// vira um Ctrl+Z). shortcut: se o desfazer chegou ao teto de passos no meio, a marca perde a
    /// conta e nada é juntado — contar por número de série se isso incomodar.
    pub fn juntar_desfazer_desde(&mut self, marca: usize) {
        self.confirmar_previa();
        if self.desfazer.len() > marca + 1 {
            self.desfazer.truncate(marca + 1);
        }
    }

    /// Desfaz a última edição (`None` se não há o que desfazer).
    pub fn desfazer(&mut self) -> Option<Mudanca> {
        self.confirmar_previa();
        let r = self.desfazer.pop()?.abrir();
        let agora = self.retrato();
        self.refazer.push(agora);
        Some(self.trocar(r))
    }

    /// Refaz o que foi desfeito (`None` se não há o que refazer).
    pub fn refazer(&mut self) -> Option<Mudanca> {
        self.confirmar_previa();
        let r = self.refazer.pop()?.abrir();
        let agora = self.retrato();
        self.desfazer.push(agora);
        Some(self.trocar(r))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::Tipo;

    /// Editar um slide guarda só ele de novo; desfazer tudo e refazer tudo devolve o mesmo documento.
    #[test]
    fn os_passos_dividem_os_slides_iguais_e_voltam_exatos() {
        let mut s = Sessao::default();
        for _ in 0..4 {
            s.slide_novo("em_branco").unwrap();
            s.elemento_inserir(Tipo::Retangulo, None, None).unwrap();
        }
        let id = s.slide().elementos[0].id;
        let mut estados = vec![s.apresentacao().slides.clone()];
        for k in 0..5 {
            s.texto_definir(id, &format!("texto {k}")).unwrap();
            estados.push(s.apresentacao().slides.clone());
        }
        // Mexer na lista também: mover desloca os índices e o par de cada slide segue pelo `id`.
        s.slide_mover(0, 3).unwrap();
        estados.push(s.apresentacao().slides.clone());
        let onde = s.apresentacao().slides.iter().position(|x| x.elementos.iter().any(|e| e.id == id)).unwrap();
        s.slide_ir(onde).unwrap();
        s.texto_definir(id, "fim").unwrap();
        estados.push(s.apresentacao().slides.clone());

        let p = &s.desfazer.0;
        let (a, b) = (&p[p.len() - 2], &p[p.len() - 1]);
        assert!(b.slides.iter().all(|x| a.slides.iter().any(|y| Arc::ptr_eq(x, y))), "mover não copia slide nenhum");
        let (c, d) = (&p[p.len() - 4], &p[p.len() - 3]);
        assert_eq!(d.slides.iter().zip(&c.slides).filter(|(x, y)| !Arc::ptr_eq(x, y)).count(), 1, "digitar guarda só o slide mexido");

        for e in estados.iter().rev().skip(1) {
            s.desfazer().unwrap();
            assert_eq!(&s.apresentacao().slides, e);
        }
        for e in estados.iter().skip(1) {
            s.refazer().unwrap();
            assert_eq!(&s.apresentacao().slides, e);
        }
    }

    #[test]
    fn o_desfazer_para_no_teto() {
        let mut s = Sessao::default();
        s.elemento_inserir(Tipo::Retangulo, None, None).unwrap();
        let id = s.slide().elementos.last().unwrap().id;
        for k in 0..PASSOS + 30 {
            s.texto_definir(id, &k.to_string()).unwrap();
        }
        assert_eq!(s.marca_desfazer(), PASSOS);
    }
}
