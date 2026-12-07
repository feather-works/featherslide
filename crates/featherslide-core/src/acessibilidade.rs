//! Verificar acessibilidade (Revisão): o que atrapalha quem lê com leitor de tela ou enxerga pouco —
//! foto sem texto alternativo, slide sem título e letra com pouco contraste com o fundo (WCAG 2).

use crate::modelo::{Papel, Tipo};
use crate::sessao::Sessao;

#[derive(Clone, Debug, PartialEq)]
pub enum Problema {
    SemTitulo,
    SemTextoAlternativo,
    /// A razão de contraste (1 a 21) abaixo do mínimo para o tamanho da letra.
    Contraste(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Aviso {
    pub slide: usize,
    /// O elemento a selecionar; `None` = o slide todo.
    pub elemento: Option<u64>,
    pub problema: Problema,
}

/// A luminância relativa de uma cor `#rrggbb` (WCAG 2). `None` se não é hex.
fn luminancia(cor: &str) -> Option<f32> {
    let c = cor.strip_prefix('#').filter(|c| c.len() >= 6 && c.is_ascii())?;
    let canal = |i: usize| -> Option<f32> {
        let v = u8::from_str_radix(&c[i..i + 2], 16).ok()? as f32 / 255.0;
        Some(if v <= 0.039_28 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) })
    };
    Some(0.2126 * canal(0)? + 0.7152 * canal(2)? + 0.0722 * canal(4)?)
}

/// A razão de contraste entre duas cores (1 = igual, 21 = preto no branco).
pub fn contraste(a: &str, b: &str) -> Option<f32> {
    let (la, lb) = (luminancia(a)?, luminancia(b)?);
    Some((la.max(lb) + 0.05) / (la.min(lb) + 0.05))
}

impl Sessao {
    /// Os avisos de acessibilidade dos slides, na ordem dos slides.
    pub fn acessibilidade(&self) -> Vec<Aviso> {
        let mut avisos = Vec::new();
        for (i, s) in self.ap.slides.iter().enumerate() {
            if !s.elementos.iter().any(|e| e.papel == Papel::Titulo && !e.texto.trim().is_empty()) {
                avisos.push(Aviso { slide: i, elemento: None, problema: Problema::SemTitulo });
            }
            // Fundo com foto ou degradê: a cor atrás da letra varia; fica sem conta.
            let fundo_liso = s.fundo_config.tipo.is_empty() || s.fundo_config.tipo == "solido";
            let fundo = if s.fundo.is_empty() { "#ffffff" } else { &s.fundo };
            for e in s.elementos.iter().filter(|e| !e.oculto && e.papel != Papel::Fundo) {
                if e.tipo == Tipo::Imagem && e.texto_alternativo.trim().is_empty() {
                    avisos.push(Aviso { slide: i, elemento: Some(e.id), problema: Problema::SemTextoAlternativo });
                }
                if e.texto.trim().is_empty() || matches!(e.tipo, Tipo::Imagem | Tipo::Tabela | Tipo::Grafico) {
                    continue;
                }
                let atras = if e.preenchimento.is_empty() && fundo_liso { Some(fundo) } else if e.gradiente.is_none() && !e.preenchimento.is_empty() { Some(e.preenchimento.as_str()) } else { None };
                // Letra grande (18 pt, ou 14 pt em negrito) pede 3:1; a comum, 4,5:1.
                let minimo = if e.estilo.tamanho >= 18.0 || (e.estilo.negrito && e.estilo.tamanho >= 14.0) { 3.0 } else { 4.5 };
                if let Some(r) = atras.and_then(|a| contraste(&e.estilo.cor, a)).filter(|r| *r < minimo) {
                    avisos.push(Aviso { slide: i, elemento: Some(e.id), problema: Problema::Contraste(r) });
                }
            }
        }
        avisos
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_foto_sem_alt_slide_sem_titulo_e_pouco_contraste() {
        assert!((contraste("#000000", "#ffffff").unwrap() - 21.0).abs() < 0.01);
        assert!((contraste("#777777", "#ffffff").unwrap() - 4.48).abs() < 0.02);
        let mut s = Sessao::default();
        s.slide_novo("em_branco").unwrap();
        s.elemento_inserir(Tipo::Texto, None, None).unwrap();
        let e = s.slide_mut().elementos.last_mut().unwrap();
        (e.texto, e.estilo.cor, e.estilo.tamanho) = ("Quase invisível".into(), "#dddddd".into(), 12.0);
        let id = e.id;
        let foto = 9_999;
        s.slide_mut().elementos.push(crate::modelo::Elemento { id: foto, tipo: Tipo::Imagem, largura: 50.0, altura: 50.0, ..Default::default() });
        let avisos = s.acessibilidade();
        assert!(avisos.contains(&Aviso { slide: 1, elemento: None, problema: Problema::SemTitulo }), "{avisos:?}");
        assert!(avisos.contains(&Aviso { slide: 1, elemento: Some(foto), problema: Problema::SemTextoAlternativo }));
        assert!(avisos.iter().any(|a| a.elemento == Some(id) && matches!(a.problema, Problema::Contraste(r) if r < 2.0)));
        // Letra escura na mesma caixa: sem aviso de contraste.
        s.slide_mut().elementos.iter_mut().find(|e| e.id == id).unwrap().estilo.cor = "#202124".into();
        assert!(!s.acessibilidade().iter().any(|a| a.elemento == Some(id)));
    }
}
