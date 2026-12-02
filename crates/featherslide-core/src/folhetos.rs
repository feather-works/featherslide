//! Folhetos e anotações para imprimir: cada página A4 em pé é um slide "de papel" com os slides
//! encolhidos nas células (fundo, elementos e rodapé de cada um), a moldura e, conforme o modo,
//! linhas para escrever ou as anotações do apresentador. Sai como `Quadro`, então o PDF e a
//! impressão usam o mesmo exportador dos slides.

use crate::modelo::{Elemento, Slide, Tipo};
use crate::quadro::{self, ElementoDesenhado, Quadro};
use crate::sessao::Sessao;

/// A4 em pé, em pontos.
pub const PAGINA: (f32, f32) = (595.0, 842.0);
const MARGEM: f32 = 36.0;
const VAO: f32 = 18.0;

/// O que vai em cada página.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    /// `n` slides por página (1, 2, 3, 4, 6 ou 9); com 3, linhas para anotar ao lado.
    Folheto(u8),
    /// Um slide por página, em cima, e as anotações dele embaixo.
    Anotacoes,
}

impl Modo {
    fn grade(self) -> (usize, usize) {
        match self {
            Modo::Folheto(1) | Modo::Anotacoes => (1, 1),
            Modo::Folheto(2) => (1, 2),
            Modo::Folheto(3) => (1, 3),
            Modo::Folheto(4) => (2, 2),
            Modo::Folheto(6) => (2, 3),
            _ => (3, 3),
        }
    }

    fn por_pagina(self) -> usize {
        let (c, l) = self.grade();
        c * l
    }
}

/// O slide `indice` desenhado no tamanho dele (fundo, elementos e rodapé) e levado ao retângulo
/// `[x, y, w, h]` da página, com a mesma proporção, sobre a cor de fundo e com uma moldura.
fn slide_na_celula(s: &Sessao, indice: usize, caixa: [f32; 4]) -> Vec<ElementoDesenhado> {
    let Ok(Some(q)) = s.quadro(indice, None, false) else { return Vec::new() };
    let f = (caixa[2] / q.largura).min(caixa[3] / q.altura);
    let (w, h) = (q.largura * f, q.altura * f);
    let (ox, oy) = (caixa[0] + (caixa[2] - w) / 2.0, caixa[1] + (caixa[3] - h) / 2.0);
    let moldura = |preenchimento: &str, contorno: &str| {
        let e = Elemento { tipo: Tipo::Retangulo, x: ox, y: oy, largura: w, altura: h, preenchimento: preenchimento.into(), contorno: contorno.into(), espessura: if contorno.is_empty() { 0.0 } else { 0.75 }, ..Elemento::default() };
        quadro::quadro(&Slide { elementos: vec![e], ..pagina_vazia(s) }, PAGINA, 0, &crate::quadro::Dicas::default(), false).elementos.remove(0)
    };
    let mut v = vec![moldura(&q.fundo, "")];
    for mut el in q.elementos {
        quadro::escalar(&mut el, f, (ox, oy));
        v.push(el);
    }
    v.push(moldura("", "#9aa0a6"));
    v
}

/// Uma página em branco (as outras colunas do slide ficam como as do primeiro, sem efeito no papel).
fn pagina_vazia(s: &Sessao) -> Slide {
    Slide { elementos: Vec::new(), fundo: String::new(), fundo_config: Default::default(), ocultar_mestre: false, ..s.apresentacao().slides[0].clone() }
}

fn texto(id: u64, caixa: [f32; 4], t: &str, tamanho: f32) -> Elemento {
    let mut e = Elemento { id, tipo: Tipo::Texto, x: caixa[0], y: caixa[1], largura: caixa[2], altura: caixa[3], texto: t.into(), ..Elemento::default() };
    e.estilo.tamanho = tamanho;
    e.estilo.cor = "#202124".into();
    e
}

fn linha(id: u64, x1: f32, y: f32, x2: f32) -> Elemento {
    Elemento { id, tipo: Tipo::Linha, x: x1, y, largura: x2 - x1, altura: 0.0, contorno: "#bdc1c6".into(), espessura: 0.75, ..Elemento::default() }
}

impl Sessao {
    /// As páginas A4 dos slides `indices` no `modo` (folheto ou anotações), prontas para o PDF.
    pub fn paginas_de_papel(&self, indices: &[usize], modo: Modo) -> Vec<Quadro> {
        crate::medida::registrar_embutidas(&self.apresentacao().fontes);
        let indices: Vec<usize> = indices.iter().copied().filter(|&i| i < self.apresentacao().slides.len()).collect();
        let (cols, lins) = modo.grade();
        let (pw, ph) = PAGINA;
        let util = (pw - 2.0 * MARGEM, ph - 2.0 * MARGEM - 20.0);
        let mut paginas = Vec::new();
        for (n, grupo) in indices.chunks(modo.por_pagina()).enumerate() {
            let mut id = 0u64;
            let (mut elementos, mut celulas) = (Vec::new(), Vec::new());
            for (k, &i) in grupo.iter().enumerate() {
                match modo {
                    Modo::Anotacoes => {
                        let altura = util.1 * 0.45;
                        celulas.extend(slide_na_celula(self, i, [MARGEM, MARGEM, util.0, altura]));
                        let notas = &self.apresentacao().slides[i].notas;
                        id += 1;
                        // Como corpo de layout a letra encolhe até caber (até 40 %): notas longas não saem da folha.
                        let mut caixa = texto(id, [MARGEM, MARGEM + altura + VAO, util.0, util.1 - altura - VAO], notas, 12.0);
                        caixa.papel = crate::modelo::Papel::Corpo;
                        elementos.push(caixa);
                    }
                    _ => {
                        let (c, l) = (k % cols, k / cols);
                        let cw = (util.0 - VAO * (cols - 1) as f32) / cols as f32;
                        let ch = (util.1 - VAO * (lins - 1) as f32) / lins as f32;
                        let (x, y) = (MARGEM + c as f32 * (cw + VAO), MARGEM + l as f32 * (ch + VAO));
                        if modo == Modo::Folheto(3) {
                            // Slide à esquerda, linhas para anotar à direita.
                            let metade = cw * 0.5;
                            celulas.extend(slide_na_celula(self, i, [x, y, metade, ch]));
                            let (sw, sh) = self.apresentacao().tamanho();
                            let alto = sh * (metade / sw).min(ch / sh);
                            let topo = y + (ch - alto) / 2.0;
                            for r in 0..6 {
                                id += 1;
                                elementos.push(linha(id, x + metade + VAO, topo + 14.0 + r as f32 * (alto - 14.0) / 5.0, x + cw));
                            }
                        } else {
                            celulas.extend(slide_na_celula(self, i, [x, y, cw, ch]));
                        }
                    }
                }
            }
            id += 1;
            let mut rodape = texto(id, [MARGEM, ph - MARGEM - 14.0, util.0, 14.0], &(n + 1).to_string(), 9.0);
            rodape.estilo.alinhamento = crate::modelo::Alinhamento::Direita;
            rodape.estilo.cor = "#80868b".into();
            elementos.push(rodape);
            let mut q = quadro::quadro(&Slide { elementos, ..pagina_vazia(self) }, PAGINA, n as u64 + 1, &self.dicas, false);
            celulas.append(&mut q.elementos);
            q.elementos = celulas;
            paginas.push(q);
        }
        paginas
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn folhetos_e_anotacoes_repartem_os_slides_nas_paginas() {
        let mut s = Sessao::default();
        for _ in 0..6 {
            s.slide_novo("titulo_e_conteudo").unwrap();
        }
        let todos: Vec<usize> = (0..7).collect();
        assert_eq!(s.paginas_de_papel(&todos, Modo::Folheto(3)).len(), 3);
        assert_eq!(s.paginas_de_papel(&todos, Modo::Folheto(6)).len(), 2);
        assert_eq!(s.paginas_de_papel(&todos, Modo::Anotacoes).len(), 7);
        let p = &s.paginas_de_papel(&todos, Modo::Folheto(4))[0];
        assert_eq!((p.largura, p.altura), PAGINA);
        // Tudo dentro da página e o texto encolhido junto com o slide.
        assert!(p.elementos.iter().all(|e| e.x >= MARGEM - 0.01 && e.x + e.largura <= PAGINA.0 - MARGEM + 0.01), "dentro das margens");
        let titulo = s.apresentacao().slides[0].elementos[0].estilo.tamanho;
        assert!(p.elementos.iter().any(|e| e.tamanho < titulo * 0.5 && e.tamanho > 0.0));
    }

    #[test]
    fn anotacoes_levam_o_texto_das_notas() {
        let mut s = Sessao::default();
        s.notas_definir("Falar do orçamento").unwrap();
        let p = &s.paginas_de_papel(&[0], Modo::Anotacoes)[0];
        assert!(p.elementos.iter().any(|e| e.linhas.iter().any(|l| l.texto.contains("orçamento"))));
    }

    #[test]
    fn notas_longas_encolhem_e_ficam_na_folha() {
        let mut s = Sessao::default();
        let notas: Vec<String> = (1..=45).map(|i| format!("linha {i}")).collect();
        s.notas_definir(&notas.join("\n")).unwrap();
        let p = &s.paginas_de_papel(&[0], Modo::Anotacoes)[0];
        let ultima = p.elementos.iter().flat_map(|e| &e.linhas).find(|l| l.texto == "linha 45").expect("a última linha");
        assert!(ultima.y < p.altura, "{} cabe na folha de {}", ultima.y, p.altura);
    }
}
