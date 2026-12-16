//! As animações do slide no `.pptx` (`p:timing`), só na leitura. Cada efeito do PowerPoint é um
//! `p:cTn` com `presetClass` (entr/exit/emph) e `presetID`, o alvo em `p:spTgt spid` e o começo em
//! `nodeType` (clickEffect/withEffect/afterEffect). Efeito por parágrafo aparece como um efeito por
//! parágrafo (`p:txEl`) ou como `p:bldP build="p"`. A sequência vai em `Animacao::ordem`.
//! shortcut: um efeito por forma (o 1º); trajetórias e efeitos sem par aqui viram Esmaecer — ler mais quando pedirem.
//! Na gravação, Aparecer, Voar e Apagar (o "Limpar" do PowerPoint) vão com o efeito e a direção deles;
//! as outras entradas e saídas vão como Esmaecer e ênfase fica de fora: a ordem, os cliques, os tempos e
//! o "por parágrafo" vão certos. shortcut: gravar os outros efeitos (Zoom, Surgir…) quando pedirem.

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

/// O inverso de [`direcao_de`], para gravar.
fn subtipo_de(d: Direcao) -> u32 {
    match d {
        Direcao::Cima => 1,
        Direcao::Direita => 2,
        Direcao::Baixo => 4,
        Direcao::Esquerda => 8,
    }
}

/// Lê o `p:timing` de `slide` e põe as animações nos elementos: `spids` liga o `id` da forma no
/// `.pptx` aos elementos que ela virou. A sequência do arquivo vai em `Animacao::ordem`.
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
            ordem: 0,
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
    // A ordem de tocar vai em `Animacao::ordem`; a pilha (quem fica na frente) não muda.
    for e in elementos.iter_mut() {
        if let Some(n) = ordem.iter().position(|id| *id == e.id) {
            e.animacao.ordem = n as u32 + 1;
        }
    }
}

/// O `p:timing` das animações de um slide: `animados` = (id da forma no `.pptx`, elemento), na ordem
/// de tocar. Vazio quando nada se anima.
pub fn gravar(animados: &[(usize, &Elemento)]) -> String {
    use std::fmt::Write;
    let mut id = 2; // 1 = raiz, 2 = sequência principal
    let mut prox = || {
        id += 1;
        id
    };
    let mut cliques = String::new();
    let mut aberto = String::new();
    let mut fim_do_anterior = 0.0_f32;
    let mut construcoes = String::new();
    let fechar = |aberto: &mut String, cliques: &mut String, prox: &mut dyn FnMut() -> usize| {
        if !aberto.is_empty() {
            let _ = write!(cliques, r#"<p:par><p:cTn id="{}" fill="hold"><p:stCondLst><p:cond delay="indefinite"/></p:stCondLst><p:childTnLst>{aberto}</p:childTnLst></p:cTn></p:par>"#, prox());
            aberto.clear();
        }
    };
    for &(spid, e) in animados {
        let a = &e.animacao;
        if a.tipo == TipoAnimacao::Nenhuma || a.tipo.enfase() {
            continue;
        }
        // Por parágrafo: um efeito por parágrafo com texto (os índices contam os vazios, como no .pptx).
        let paragrafos: Vec<Option<usize>> = if a.por_paragrafo && e.tipo.aceita_texto() {
            let v: Vec<Option<usize>> = e.texto.split('\n').enumerate().filter(|(_, p)| !p.trim().is_empty()).map(|(i, _)| Some(i)).collect();
            if v.is_empty() { vec![None] } else { v }
        } else {
            vec![None]
        };
        if a.por_paragrafo && paragrafos[0].is_some() {
            let _ = write!(construcoes, r#"<p:bldP spid="{spid}" grpId="0" build="p"/>"#);
        } else if e.tipo.aceita_texto() && !e.texto.is_empty() {
            let _ = write!(construcoes, r#"<p:bldP spid="{spid}" grpId="0"/>"#);
        }
        for (k, par) in paragrafos.iter().enumerate() {
            let inicio = match (k, a.inicio) {
                (0, i) => i,
                (_, InicioAnimacao::ComAnterior) => InicioAnimacao::AposAnterior,
                (_, i) => i,
            };
            let abre = inicio == InicioAnimacao::AoClicar || aberto.is_empty();
            if abre {
                fechar(&mut aberto, &mut cliques, &mut prox);
                fim_do_anterior = 0.0;
            }
            let comeco = if inicio == InicioAnimacao::AposAnterior && !abre { fim_do_anterior } else { 0.0 };
            fim_do_anterior = comeco + a.atraso + a.duracao;
            let alvo = match par {
                Some(p) => format!(r#"<p:spTgt spid="{spid}"><p:txEl><p:pRg st="{p}" end="{p}"/></p:txEl></p:spTgt>"#),
                None => format!(r#"<p:spTgt spid="{spid}"/>"#),
            };
            let no = match inicio {
                InicioAnimacao::AoClicar => "clickEffect",
                InicioAnimacao::ComAnterior => "withEffect",
                InicioAnimacao::AposAnterior => "afterEffect",
            };
            let ms = |s: f32| (s * 1000.0).round() as i64;
            let aparecer = a.tipo == TipoAnimacao::Aparecer;
            let classe = if a.saida { "exit" } else { "entr" };
            let (preset, subtipo) = match a.tipo {
                TipoAnimacao::Aparecer => (1, 0),
                TipoAnimacao::Voar => (2, subtipo_de(a.direcao)),
                TipoAnimacao::Apagar => (22, subtipo_de(a.direcao)),
                _ => (10, 0),
            };
            let (externo, efeito) = (prox(), prox());
            let mut corpo = String::new();
            let visivel = |corpo: &mut String, id: usize, atraso: i64, valor: &str| {
                let _ = write!(corpo, r#"<p:set><p:cBhvr><p:cTn id="{id}" dur="1" fill="hold"><p:stCondLst><p:cond delay="{atraso}"/></p:stCondLst></p:cTn><p:tgtEl>{alvo}</p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="{valor}"/></p:to></p:set>"#);
            };
            if !a.saida {
                visivel(&mut corpo, prox(), 0, "visible");
            }
            corpo.push_str(&movimento(a, &alvo, &mut prox));
            if a.saida {
                visivel(&mut corpo, prox(), if aparecer { 0 } else { ms(a.duracao) - 1 }.max(0), "hidden");
            }
            let _ = write!(
                aberto,
                r#"<p:par><p:cTn id="{externo}" fill="hold"><p:stCondLst><p:cond delay="{}"/></p:stCondLst><p:childTnLst><p:par><p:cTn id="{efeito}" presetID="{preset}" presetClass="{classe}" presetSubtype="{subtipo}" fill="hold" grpId="0" nodeType="{no}"><p:stCondLst><p:cond delay="{}"/></p:stCondLst><p:childTnLst>{corpo}</p:childTnLst></p:cTn></p:par></p:childTnLst></p:cTn></p:par>"#,
                ms(comeco),
                ms(a.atraso)
            );
        }
    }
    fechar(&mut aberto, &mut cliques, &mut prox);
    if cliques.is_empty() {
        return String::new();
    }
    let bld = if construcoes.is_empty() { String::new() } else { format!("<p:bldLst>{construcoes}</p:bldLst>") };
    format!(
        r#"<p:timing><p:tnLst><p:par><p:cTn id="1" dur="indefinite" restart="never" nodeType="tmRoot"><p:childTnLst><p:seq concurrent="1" nextAc="seek"><p:cTn id="2" dur="indefinite" nodeType="mainSeq"><p:childTnLst>{cliques}</p:childTnLst></p:cTn><p:prevCondLst><p:cond evt="onPrev" delay="0"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:prevCondLst><p:nextCondLst><p:cond evt="onNext" delay="0"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:nextCondLst></p:seq></p:childTnLst></p:cTn></p:par></p:tnLst>{bld}</p:timing>"#
    )
}

/// O que mexe no efeito de entrada/saída (Aparecer não mexe: só o `style.visibility` de fora).
fn movimento(a: &Animacao, alvo: &str, prox: &mut dyn FnMut() -> usize) -> String {
    use std::fmt::Write;
    let dur = (a.duracao * 1000.0).round() as i64;
    let mut corpo = String::new();
    let sentido = if a.saida { "out" } else { "in" };
    match a.tipo {
        TipoAnimacao::Aparecer => {}
        TipoAnimacao::Voar => {
            // Sai de fora do slide (ou vai para fora, na saída), do lado de `direcao`.
            let (fx, fy) = match a.direcao {
                Direcao::Esquerda => ("0-#ppt_w/2", "#ppt_y"),
                Direcao::Direita => ("1+#ppt_w/2", "#ppt_y"),
                Direcao::Cima => ("#ppt_x", "0-#ppt_h/2"),
                Direcao::Baixo => ("#ppt_x", "1+#ppt_h/2"),
            };
            for (eixo, fora) in [("ppt_x", fx), ("ppt_y", fy)] {
                let lugar = format!("#{eixo}");
                let (de, para) = if a.saida { (lugar.as_str(), fora) } else { (fora, lugar.as_str()) };
                let _ = write!(corpo, r#"<p:anim calcmode="lin" valueType="num"><p:cBhvr additive="base"><p:cTn id="{}" dur="{}" fill="hold"/><p:tgtEl>{alvo}</p:tgtEl><p:attrNameLst><p:attrName>{eixo}</p:attrName></p:attrNameLst></p:cBhvr><p:tavLst><p:tav tm="0"><p:val><p:strVal val="{de}"/></p:val></p:tav><p:tav tm="100000"><p:val><p:strVal val="{para}"/></p:val></p:tav></p:tavLst></p:anim>"#, prox(), dur);
            }
        }
        _ => {
            // A cortina do Limpar anda para o lado oposto ao de onde ela vem.
            let filtro = match (a.tipo, a.direcao) {
                (TipoAnimacao::Apagar, Direcao::Cima) => "wipe(down)",
                (TipoAnimacao::Apagar, Direcao::Baixo) => "wipe(up)",
                (TipoAnimacao::Apagar, Direcao::Esquerda) => "wipe(right)",
                (TipoAnimacao::Apagar, Direcao::Direita) => "wipe(left)",
                _ => "fade",
            };
            let _ = write!(corpo, r#"<p:animEffect transition="{sentido}" filter="{filtro}"><p:cBhvr><p:cTn id="{}" dur="{}"/><p:tgtEl>{alvo}</p:tgtEl></p:cBhvr></p:animEffect>"#, prox(), dur);
        }
    }
    corpo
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
        assert_eq!(ids, vec![1, 2, 3, 4], "a pilha não muda");
        let ordens: Vec<u32> = els.iter().map(|e| e.animacao.ordem).collect();
        assert_eq!(ordens, vec![0, 2, 1, 3], "o 3 toca antes do 2");
        let els = [els[0].clone(), els[2].clone(), els[1].clone(), els[3].clone()];
        let voar = &els[1].animacao;
        assert_eq!((voar.tipo, voar.direcao, voar.duracao, voar.atraso), (TipoAnimacao::Voar, Direcao::Baixo, 0.75, 0.25));
        let texto = &els[2].animacao;
        assert!(texto.por_paragrafo && texto.inicio == InicioAnimacao::AposAnterior && texto.tipo == TipoAnimacao::Esmaecer);
        assert!(els[3].animacao.saida && els[3].animacao.inicio == InicioAnimacao::ComAnterior);
        assert_eq!(els[0].animacao.tipo, TipoAnimacao::Nenhuma);
    }

    #[test]
    fn voar_e_limpar_gravam_o_efeito_e_a_direcao_do_powerpoint() {
        let anima = |tipo, direcao, saida| Elemento {
            animacao: Animacao { tipo, direcao, saida, ..Animacao::default() },
            ..Elemento::default()
        };
        let voar = gravar(&[(2, &anima(TipoAnimacao::Voar, Direcao::Baixo, false))]);
        assert!(voar.contains(r#"presetID="2" presetClass="entr" presetSubtype="4""#), "{voar}");
        assert!(voar.contains(r##"<p:strVal val="1+#ppt_h/2"/></p:val></p:tav><p:tav tm="100000"><p:val><p:strVal val="#ppt_y"/>"##), "entra de baixo até o lugar: {voar}");
        let sai = gravar(&[(2, &anima(TipoAnimacao::Voar, Direcao::Esquerda, true))]);
        assert!(sai.contains(r##"<p:strVal val="#ppt_x"/></p:val></p:tav><p:tav tm="100000"><p:val><p:strVal val="0-#ppt_w/2"/>"##), "sai do lugar para a esquerda: {sai}");
        assert!(sai.contains(r#"<p:strVal val="hidden"/>"#));
        let limpar = gravar(&[(2, &anima(TipoAnimacao::Apagar, Direcao::Cima, true))]);
        assert!(limpar.contains(r#"presetID="22" presetClass="exit" presetSubtype="1""#) && limpar.contains(r#"transition="out" filter="wipe(down)""#), "{limpar}");
    }
}
