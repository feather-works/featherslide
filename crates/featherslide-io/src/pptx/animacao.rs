//! As animações do slide no `.pptx` (`p:timing`), só na leitura. Cada efeito do PowerPoint é um
//! `p:cTn` com `presetClass` (entr/exit/emph) e `presetID`, o alvo em `p:spTgt spid` e o começo em
//! `nodeType` (clickEffect/withEffect/afterEffect). Efeito por parágrafo aparece como um efeito por
//! parágrafo (`p:txEl`) ou como `p:bldP build="p"`.
//! shortcut: um efeito por forma (o 1º); trajetórias e efeitos sem par aqui viram Esmaecer — ler mais quando pedirem.

use std::collections::HashMap;

use featherslide_core::modelo::{Animacao, Direcao, Elemento, InicioAnimacao, TipoAnimacao};

use crate::xml::No;

fn tipo_de(classe: &str, preset: u32) -> TipoAnimacao {
    use TipoAnimacao as T;
    match (classe, preset) {
        ("emph", 6) => T::Aumentar,
        ("emph", 8) => T::Giro,
        ("emph", 9) => T::Transparencia,
        ("emph", 32) => T::Oscilar,
        ("emph", 35) => T::Piscar,
        ("emph", _) => T::Pulsar,
        (_, 1) => T::Aparecer,
        (_, 2) => T::Voar,
        (_, 3 | 14) => T::Barras,
        (_, 4 | 5 | 6 | 8) => T::Forma,
        (_, 16) => T::Dividir,
        (_, 21) => T::Roda,
        (_, 22) => T::Apagar,
        (_, 23 | 53) => T::Zoom,
        (_, 26) => T::Rebote,
        (_, 12 | 37 | 42 | 47) => T::Flutuar,
        _ => T::Esmaecer,
    }
}

/// `presetSubtype` de Voar/Apagar: 1 = de cima, 2 = da direita, 4 = de baixo, 8 = da esquerda.
fn direcao_de(sub: u32) -> Direcao {
    match sub {
        1 => Direcao::Cima,
        2 => Direcao::Direita,
        4 => Direcao::Baixo,
        _ => Direcao::Esquerda,
    }
}

/// Lê o `p:timing` de `slide` e põe as animações nos elementos: `spids` liga o `id` da forma no
/// `.pptx` aos elementos que ela virou. Os animados ficam, entre si, na ordem da sequência do arquivo.
pub fn ler(slide: &No, spids: &HashMap<String, Vec<u64>>, elementos: &mut [Elemento]) {
    let Some(timing) = slide.filho("p:timing") else { return };
    let mut ctns = Vec::new();
    timing.todos("p:cTn", &mut ctns);
    let mut ordem: Vec<u64> = Vec::new();
    for c in ctns {
        let Some(classe) = c.attr("presetClass") else { continue };
        if !matches!(classe, "entr" | "exit" | "emph") {
            continue; // trajetória (path), mídia, verbo
        }
        let mut alvos = Vec::new();
        c.todos("p:spTgt", &mut alvos);
        let Some(alvo) = alvos.first() else { continue };
        let Some(ids) = alvo.attr("spid").and_then(|s| spids.get(s)) else { continue };
        let por_paragrafo = alvo.filho("p:txEl").is_some();
        let ja = ids.iter().any(|id| ordem.contains(id));
        if ja {
            // O mesmo texto de novo, parágrafo a parágrafo: é a mesma animação "por parágrafo".
            if por_paragrafo {
                for e in elementos.iter_mut().filter(|e| ids.contains(&e.id)) {
                    e.animacao.por_paragrafo = true;
                }
            }
            continue;
        }
        let mut durs = Vec::new();
        c.todos("p:cTn", &mut durs);
        let duracao = durs.iter().filter_map(|d| d.num("dur")).fold(0.0_f64, f64::max);
        let atraso = c.caminho(&["p:stCondLst", "p:cond"]).and_then(|d| d.num("delay")).unwrap_or(0.0);
        let preset = c.num("presetID").unwrap_or(0.0) as u32;
        let a = Animacao {
            tipo: tipo_de(classe, preset),
            inicio: match c.attr("nodeType") {
                Some("withEffect") => InicioAnimacao::ComAnterior,
                Some("afterEffect") => InicioAnimacao::AposAnterior,
                _ => InicioAnimacao::AoClicar,
            },
            direcao: direcao_de(c.num("presetSubtype").unwrap_or(8.0) as u32),
            duracao: if duracao > 0.0 { (duracao / 1000.0).clamp(0.05, 60.0) as f32 } else { 0.5 },
            atraso: (atraso / 1000.0).clamp(0.0, 60.0) as f32,
            saida: classe == "exit",
            por_paragrafo: false,
        };
        for e in elementos.iter_mut().filter(|e| ids.contains(&e.id)) {
            e.animacao = a.clone();
        }
        ordem.extend(ids);
    }
    // `p:bldP build="p"`: o texto entra parágrafo a parágrafo.
    if let Some(lista) = timing.filho("p:bldLst") {
        for b in lista.filhos("p:bldP").filter(|b| b.attr("build") == Some("p")) {
            if let Some(ids) = b.attr("spid").and_then(|s| spids.get(s)) {
                for e in elementos.iter_mut().filter(|e| ids.contains(&e.id) && e.animacao.tipo != TipoAnimacao::Nenhuma) {
                    e.animacao.por_paragrafo = true;
                }
            }
        }
    }
    // A ordem de tocar é a dos elementos no slide: os animados trocam de lugar entre si.
    let lugares: Vec<usize> = elementos.iter().enumerate().filter(|(_, e)| ordem.contains(&e.id)).map(|(i, _)| i).collect();
    let mut animados: Vec<Elemento> = lugares.iter().map(|&i| elementos[i].clone()).collect();
    animados.sort_by_key(|e| ordem.iter().position(|id| *id == e.id));
    for (i, e) in lugares.into_iter().zip(animados) {
        elementos[i] = e;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn efeito(spid: &str, classe: &str, preset: u32, no: &str, extra: &str) -> String {
        format!(r#"<p:par><p:cTn presetID="{preset}" presetClass="{classe}" presetSubtype="4" nodeType="{no}"><p:stCondLst><p:cond delay="250"/></p:stCondLst><p:childTnLst><p:animEffect><p:cBhvr><p:cTn dur="750"/><p:tgtEl><p:spTgt spid="{spid}">{extra}</p:spTgt></p:tgtEl></p:cBhvr></p:animEffect></p:childTnLst></p:cTn></p:par>"#)
    }

    #[test]
    fn efeitos_viram_animacoes_na_ordem_do_arquivo() {
        let pr = |i: u32| format!(r#"<p:txEl><p:pRg st="{i}" end="{i}"/></p:txEl>"#);
        let xml = format!(
            r#"<p:sld xmlns:p="p"><p:timing><p:tnLst><p:par><p:cTn nodeType="tmRoot"><p:childTnLst>{}{}{}{}{}</p:childTnLst></p:cTn></p:par></p:tnLst></p:timing></p:sld>"#,
            efeito("3", "entr", 2, "clickEffect", ""),
            efeito("2", "entr", 10, "afterEffect", &pr(0)),
            efeito("2", "entr", 10, "clickEffect", &pr(1)),
            efeito("4", "exit", 10, "withEffect", ""),
            efeito("9", "path", 0, "clickEffect", ""),
        );
        let no = crate::xml::ler(xml.as_bytes(), "slide1.xml").unwrap();
        let mut els: Vec<Elemento> = (1..=4).map(|id| Elemento { id, ..Elemento::default() }).collect();
        let spids: HashMap<String, Vec<u64>> = [("2".into(), vec![2]), ("3".into(), vec![3]), ("4".into(), vec![4])].into();
        ler(&no, &spids, &mut els);
        let ids: Vec<u64> = els.iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![1, 3, 2, 4], "o 3 toca antes do 2");
        let voar = &els[1].animacao;
        assert_eq!((voar.tipo, voar.direcao, voar.duracao, voar.atraso), (TipoAnimacao::Voar, Direcao::Baixo, 0.75, 0.25));
        let texto = &els[2].animacao;
        assert!(texto.por_paragrafo && texto.inicio == InicioAnimacao::AposAnterior && texto.tipo == TipoAnimacao::Esmaecer);
        assert!(els[3].animacao.saida && els[3].animacao.inicio == InicioAnimacao::ComAnterior);
        assert_eq!(els[0].animacao.tipo, TipoAnimacao::Nenhuma);
    }
}
