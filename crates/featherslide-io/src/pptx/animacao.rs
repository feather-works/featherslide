//! As animações do slide no `.pptx` (`p:timing`), só na leitura. Cada efeito do PowerPoint é um
//! `p:cTn` com `presetClass` (entr/exit/emph) e `presetID`, o alvo em `p:spTgt spid` e o começo em
//! `nodeType` (clickEffect/withEffect/afterEffect). Efeito por parágrafo aparece como um efeito por
//! parágrafo (`p:txEl`) ou como `p:bldP build="p"`. A sequência vai em `Animacao::ordem`.
//! shortcut: um efeito por forma (o 1º); trajetórias e efeitos sem par aqui viram Esmaecer — ler mais quando pedirem.
//! Na gravação, cada efeito (entrada, saída e ênfase) vai com o `presetID` dele ([`preset_de`]), a
//! direção no `presetSubtype` e comportamentos que o PowerPoint toca parecidos com os do app; a ordem,
//! os cliques, os tempos e o "por parágrafo" vão certos.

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
        (_, 7) => T::Deslizar,
        (_, 12) => T::Surgir,
        (_, 16) => T::Dividir,
        (_, 17) => T::Revelar,
        (_, 31) => T::Girar,
        (_, 50) => T::Contrair,
        (_, 55) => T::Expandir,
        (_, 21) => T::Roda,
        (_, 22) => T::Apagar,
        (_, 23 | 53) => T::Zoom,
        (_, 26) => T::Rebote,
        (_, 37 | 42 | 47) => T::Flutuar,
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
        // Duração de verdade: `autoRev` toca de novo ao contrário e `repeatCount` vem em milésimos.
        let total = |d: &&No| {
            let vezes = d.num("repeatCount").map_or(1.0, |r| r / 1000.0) * if d.attr("autoRev") == Some("1") { 2.0 } else { 1.0 };
            d.num("dur").map(|ms| ms * vezes)
        };
        let duracao = durs.iter().filter_map(total).fold(0.0_f64, f64::max);
        let atraso = c.caminho(&["p:stCondLst", "p:cond"]).and_then(|d| d.num("delay")).unwrap_or(0.0);
        let preset = c.num("presetID").unwrap_or(0.0) as u32;
        let mut tipo = tipo_de(classe, preset);
        if tipo == TipoAnimacao::Aumentar {
            // Crescer/Encolher é o mesmo preset; o `p:by` abaixo de 100 % é o Diminuir.
            let mut por = Vec::new();
            c.todos("p:by", &mut por);
            if por.iter().any(|b| b.num("x").is_some_and(|x| x < 100_000.0)) {
                tipo = TipoAnimacao::Diminuir;
            }
        }
        let a = Animacao {
            tipo,
            inicio: match c.attr("nodeType") {
                Some("withEffect") => InicioAnimacao::ComAnterior,
                Some("afterEffect") => InicioAnimacao::AposAnterior,
                _ => InicioAnimacao::AoClicar,
            },
            direcao: direcao_de(c.num("presetSubtype").unwrap_or(8.0) as u32),
            // Só o `set` de visibilidade (1 ms, o Aparecer): o arquivo não diz duração, vale a padrão (0,5 s).
            // Em centésimos: o Piscar grava 1/6 da duração em ms e voltaria 1,248 s em vez de 1,25 s.
            duracao: if duracao > 10.0 { ((duracao / 1000.0).clamp(0.05, 60.0) * 100.0).round() as f32 / 100.0 } else { Animacao::default().duracao },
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
        if a.tipo == TipoAnimacao::Nenhuma {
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
            let enfase = a.tipo.enfase();
            let saida = a.saida && !enfase;
            let classe = if enfase { "emph" } else if saida { "exit" } else { "entr" };
            let (preset, subtipo) = preset_de(a);
            let (externo, efeito) = (prox(), prox());
            let mut corpo = String::new();
            let visivel = |corpo: &mut String, id: usize, atraso: i64, valor: &str| {
                let _ = write!(corpo, r#"<p:set><p:cBhvr><p:cTn id="{id}" dur="1" fill="hold"><p:stCondLst><p:cond delay="{atraso}"/></p:stCondLst></p:cTn><p:tgtEl>{alvo}</p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="{valor}"/></p:to></p:set>"#);
            };
            if !saida && !enfase {
                visivel(&mut corpo, prox(), 0, "visible");
            }
            corpo.push_str(&movimento(a, &alvo, &mut prox));
            if saida {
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

/// `presetID` e `presetSubtype` do PowerPoint para o efeito (o inverso de [`tipo_de`]); o subtipo
/// leva a direção nos efeitos que têm direção.
fn preset_de(a: &Animacao) -> (u32, u32) {
    use TipoAnimacao as T;
    let preset = match a.tipo {
        T::Nenhuma | T::Esmaecer => 10,
        T::Aparecer => 1,
        T::Voar => 2,
        T::Barras => 3,
        T::Forma => 6,
        T::Deslizar => 7,
        T::Surgir => 12,
        T::Dividir => 16,
        T::Revelar => 17,
        T::Roda => 21,
        T::Apagar => 22,
        T::Rebote | T::Pulsar => 26,
        T::Girar => 31,
        T::Flutuar => 42,
        T::Contrair => 50,
        T::Zoom => 53,
        T::Expandir => 55,
        T::Aumentar | T::Diminuir => 6,
        T::Giro => 8,
        T::Transparencia => 9,
        T::Oscilar => 32,
        T::Piscar => 35,
    };
    let subtipo = match a.tipo {
        t if t.tem_direcao() => subtipo_de(a.direcao),
        T::Barras => 10,
        T::Forma => 32,
        T::Roda => 1,
        T::Dividir => 21,
        T::Zoom => 16,
        _ => 0,
    };
    (preset, subtipo)
}

/// Um `p:anim` de `attr` indo de `de` a `para` (número vira `fltVal`, fórmula do PowerPoint vira `strVal`).
fn anim(corpo: &mut String, id: usize, dur: i64, alvo: &str, attr: &str, de: &str, para: &str) {
    anim_quadros(corpo, id, dur, alvo, attr, &[(0, de), (100_000, para)]);
}

/// Um `p:anim` com quadros-chave: (tempo em milésimos de 100 %, valor).
fn anim_quadros(corpo: &mut String, id: usize, dur: i64, alvo: &str, attr: &str, quadros: &[(u32, &str)]) {
    use std::fmt::Write;
    let val = |v: &str| if v.parse::<f64>().is_ok() { format!(r#"<p:fltVal val="{v}"/>"#) } else { format!(r#"<p:strVal val="{v}"/>"#) };
    let tavs: String = quadros.iter().map(|(tm, v)| format!(r#"<p:tav tm="{tm}"><p:val>{}</p:val></p:tav>"#, val(v))).collect();
    let _ = write!(corpo, r#"<p:anim calcmode="lin" valueType="num"><p:cBhvr additive="base"><p:cTn id="{id}" dur="{dur}" fill="hold"/><p:tgtEl>{alvo}</p:tgtEl><p:attrNameLst><p:attrName>{attr}</p:attrName></p:attrNameLst></p:cBhvr><p:tavLst>{tavs}</p:tavLst></p:anim>"#);
}

/// Rebote: cai de cima e quica três vezes, cada quique mais baixo (como o `quique` do app).
const QUIQUE: [(u32, &str); 7] = [(0, "#ppt_y-.25"), (36_364, "#ppt_y"), (54_545, "#ppt_y-.0625"), (72_727, "#ppt_y"), (81_818, "#ppt_y-.0156"), (90_909, "#ppt_y"), (100_000, "#ppt_y")];

/// O que mexe no efeito (Aparecer não mexe: só o `style.visibility` de fora).
fn movimento(a: &Animacao, alvo: &str, prox: &mut dyn FnMut() -> usize) -> String {
    let dur = (a.duracao * 1000.0).round() as i64;
    let mut corpo = String::new();
    if a.tipo.enfase() {
        enfase(&mut corpo, a.tipo, dur, alvo, prox);
        return corpo;
    }
    // (atributo, valor fora do lugar): a entrada vai dele ao lugar, a saída do lugar a ele.
    let (filtro, movimentos): (Option<String>, Vec<(&str, &str)>) = match a.tipo {
        TipoAnimacao::Aparecer => (None, vec![]),
        TipoAnimacao::Voar | TipoAnimacao::Deslizar => (None, vec![match a.direcao {
            Direcao::Esquerda => ("ppt_x", "0-#ppt_w/2"),
            Direcao::Direita => ("ppt_x", "1+#ppt_w/2"),
            Direcao::Cima => ("ppt_y", "0-#ppt_h/2"),
            Direcao::Baixo => ("ppt_y", "1+#ppt_h/2"),
        }]),
        TipoAnimacao::Flutuar => (Some("fade".into()), vec![match a.direcao {
            Direcao::Esquerda => ("ppt_x", "#ppt_x-.1"),
            Direcao::Direita => ("ppt_x", "#ppt_x+.1"),
            Direcao::Cima => ("ppt_y", "#ppt_y-.1"),
            Direcao::Baixo => ("ppt_y", "#ppt_y+.1"),
        }]),
        // Cresce a partir da borda de onde vem: o tamanho sai de 0 e o centro sai da borda.
        TipoAnimacao::Revelar => (None, match a.direcao {
            Direcao::Esquerda => vec![("ppt_w", "0"), ("ppt_x", "#ppt_x-#ppt_w/2")],
            Direcao::Direita => vec![("ppt_w", "0"), ("ppt_x", "#ppt_x+#ppt_w/2")],
            Direcao::Cima => vec![("ppt_h", "0"), ("ppt_y", "#ppt_y-#ppt_h/2")],
            Direcao::Baixo => vec![("ppt_h", "0"), ("ppt_y", "#ppt_y+#ppt_h/2")],
        }),
        TipoAnimacao::Zoom => (Some("fade".into()), vec![("ppt_w", "0"), ("ppt_h", "0")]),
        TipoAnimacao::Expandir => (Some("fade".into()), vec![("ppt_w", "0.05*#ppt_w"), ("ppt_h", "0.75*#ppt_h")]),
        TipoAnimacao::Contrair => (Some("fade".into()), vec![("ppt_w", "1.65*#ppt_w"), ("ppt_h", "1.65*#ppt_h")]),
        TipoAnimacao::Rebote => {
            // Na saída, o quique de trás para a frente.
            let mut quadros: Vec<(u32, &str)> = QUIQUE.to_vec();
            if a.saida {
                quadros = quadros.into_iter().rev().map(|(tm, v)| (100_000 - tm, v)).collect();
            }
            anim_quadros(&mut corpo, prox(), dur, alvo, "ppt_y", &quadros);
            (None, vec![])
        }
        TipoAnimacao::Girar => (Some("fade".into()), vec![("style.rotation", "-90")]),
        _ => (Some(filtro_de(a)), vec![]),
    };
    for (attr, fora) in movimentos {
        // A rotação não é uma posição: o lugar dela é 0°.
        let lugar = if attr == "style.rotation" { "0".to_string() } else { format!("#{attr}") };
        let (de, para) = if a.saida { (lugar.as_str(), fora) } else { (fora, lugar.as_str()) };
        anim(&mut corpo, prox(), dur, alvo, attr, de, para);
    }
    if let Some(filtro) = filtro {
        use std::fmt::Write;
        let sentido = if a.saida { "out" } else { "in" };
        let _ = write!(corpo, r#"<p:animEffect transition="{sentido}" filter="{filtro}"><p:cBhvr><p:cTn id="{}" dur="{dur}"/><p:tgtEl>{alvo}</p:tgtEl></p:cBhvr></p:animEffect>"#, prox());
    }
    corpo
}

/// O filtro de transição (`animEffect`) dos efeitos que são só uma máscara ou um esmaecer.
fn filtro_de(a: &Animacao) -> String {
    // A cortina anda para o lado oposto ao de onde ela vem; o "slide" diz de onde o elemento vem.
    let (cortina, de_onde) = match a.direcao {
        Direcao::Cima => ("down", "fromTop"),
        Direcao::Baixo => ("up", "fromBottom"),
        Direcao::Esquerda => ("right", "fromLeft"),
        Direcao::Direita => ("left", "fromRight"),
    };
    match a.tipo {
        TipoAnimacao::Apagar => format!("wipe({cortina})"),
        TipoAnimacao::Surgir => format!("slide({de_onde})"),
        TipoAnimacao::Dividir => "barn(inHorizontal)".into(),
        TipoAnimacao::Forma => "circle(in)".into(),
        TipoAnimacao::Roda => "wheel(1)".into(),
        TipoAnimacao::Barras => "blinds(horizontal)".into(),
        _ => "fade".into(),
    }
}

/// Os comportamentos de uma ênfase: o elemento já está na tela e o efeito acontece no passo dele.
fn enfase(corpo: &mut String, tipo: TipoAnimacao, dur: i64, alvo: &str, prox: &mut dyn FnMut() -> usize) {
    use std::fmt::Write;
    let id = prox();
    let _ = match tipo {
        TipoAnimacao::Aumentar | TipoAnimacao::Diminuir | TipoAnimacao::Pulsar => {
            let (por, volta) = match tipo {
                TipoAnimacao::Aumentar => (150_000, ""),
                TipoAnimacao::Diminuir => (67_000, ""),
                _ => (105_000, r#" autoRev="1""#),
            };
            let dur = if volta.is_empty() { dur } else { dur / 2 };
            write!(corpo, r#"<p:animScale><p:cBhvr><p:cTn id="{id}" dur="{dur}"{volta} fill="hold"/><p:tgtEl>{alvo}</p:tgtEl></p:cBhvr><p:by x="{por}" y="{por}"/></p:animScale>"#)
        }
        TipoAnimacao::Giro | TipoAnimacao::Oscilar => {
            // Em 60 000 avos de grau: a volta inteira; ou 8° e volta, duas vezes.
            let (por, volta) = if tipo == TipoAnimacao::Giro { (21_600_000, "") } else { (480_000, r#" autoRev="1" repeatCount="2000""#) };
            write!(corpo, r#"<p:animRot by="{por}"><p:cBhvr><p:cTn id="{id}" dur="{}"{volta} fill="hold"/><p:tgtEl>{alvo}</p:tgtEl><p:attrNameLst><p:attrName>r</p:attrName></p:attrNameLst></p:cBhvr></p:animRot>"#, if volta.is_empty() { dur } else { dur / 4 })
        }
        TipoAnimacao::Transparencia => write!(corpo, r#"<p:set><p:cBhvr><p:cTn id="{id}" dur="{dur}" fill="hold"/><p:tgtEl>{alvo}</p:tgtEl><p:attrNameLst><p:attrName>style.opacity</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="0.5"/></p:to></p:set>"#),
        // Piscar: some e volta três vezes.
        _ => write!(corpo, r#"<p:set><p:cBhvr><p:cTn id="{id}" dur="{}" autoRev="1" repeatCount="3000" fill="hold"/><p:tgtEl>{alvo}</p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="hidden"/></p:to></p:set>"#, dur / 6),
    };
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
    fn todo_efeito_vai_e_volta_com_o_proprio_preset() {
        for tipo in TipoAnimacao::TODOS.into_iter().filter(|t| *t != TipoAnimacao::Nenhuma) {
            for saida in [false, true] {
                let e = Elemento {
                    id: 7,
                    animacao: Animacao { tipo, direcao: Direcao::Cima, saida, duracao: 0.6, ..Animacao::default() },
                    ..Elemento::default()
                };
                let timing = gravar(&[(2, &e)]);
                let xml = format!(r#"<p:sld xmlns:p="p">{timing}</p:sld>"#);
                let no = crate::xml::ler(xml.as_bytes(), "slide1.xml").unwrap();
                let mut els = vec![Elemento { id: 7, ..Elemento::default() }];
                ler(&no, &[("2".into(), vec![7])].into(), &mut els);
                let lido = &els[0].animacao;
                let saida = saida && !tipo.enfase();
                assert_eq!((lido.tipo, lido.saida), (tipo, saida), "{timing}");
                // Aparecer não grava duração (é instantâneo): volta com a padrão, não com o 1 ms do `set`.
                assert_eq!(lido.duracao, if tipo == TipoAnimacao::Aparecer { 0.5 } else { 0.6 }, "{tipo:?}");
                if tipo.tem_direcao() {
                    assert_eq!(lido.direcao, Direcao::Cima, "{tipo:?}");
                }
                let (preset, _) = preset_de(&e.animacao);
                let classe = if tipo.enfase() { "emph" } else if saida { "exit" } else { "entr" };
                assert!(timing.contains(&format!(r#"presetID="{preset}" presetClass="{classe}""#)), "{timing}");
                assert_eq!(timing.contains("style.visibility"), !tipo.enfase() || tipo == TipoAnimacao::Piscar, "{tipo:?}");
            }
        }
        let gravado = |tipo| gravar(&[(2, &Elemento { animacao: Animacao { tipo, ..Animacao::default() }, ..Elemento::default() })]);
        assert!(gravado(TipoAnimacao::Giro).contains(r#"<p:animRot by="21600000">"#));
        assert!(gravado(TipoAnimacao::Diminuir).contains(r#"<p:by x="67000" y="67000"/>"#));
        assert!(gravado(TipoAnimacao::Zoom).contains(r#"<p:attrName>ppt_w</p:attrName></p:attrNameLst></p:cBhvr><p:tavLst><p:tav tm="0"><p:val><p:fltVal val="0"/>"#));
        assert!(gravado(TipoAnimacao::Girar).contains(r#"<p:fltVal val="-90"/>"#));
        assert!(gravado(TipoAnimacao::Rebote).contains(r##"<p:tav tm="54545"><p:val><p:strVal val="#ppt_y-.0625"/>"##), "quica");
        let revelar = gravar(&[(2, &Elemento { animacao: Animacao { tipo: TipoAnimacao::Revelar, direcao: Direcao::Direita, ..Animacao::default() }, ..Elemento::default() })]);
        assert!(revelar.contains(r##"<p:strVal val="#ppt_x+#ppt_w/2"/></p:val></p:tav><p:tav tm="100000"><p:val><p:strVal val="#ppt_x"/>"##), "cresce da borda direita: {revelar}");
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
