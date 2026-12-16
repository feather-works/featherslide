//! As animações do slide no `.odp` (`anim:par` com `presentation:node-type="timing-root"`). Cada efeito é
//! um `anim:par` com `presentation:preset-class` (entrance/exit/emphasis), `presentation:preset-id`
//! (`ooo-entrance-fly-in`…), `presentation:preset-sub-type` (a direção) e `presentation:node-type` (o
//! começo); o alvo é o `smil:targetElement` (o `draw:id` da forma). A sequência vai em `Animacao::ordem`.
//! Por parágrafo: o LibreOffice grava um efeito por parágrafo, com o alvo no `xml:id` do parágrafo.
//! shortcut: um efeito por forma (o 1º); os outros parágrafos só marcam o "por parágrafo".

use std::collections::{HashMap, HashSet};

use featherslide_core::modelo::{Animacao, Direcao, Elemento, InicioAnimacao, TipoAnimacao};

use crate::xml::No;

/// O efeito do app para o nome do LibreOffice (sem o `ooo-entrance-`/`ooo-exit-`/`ooo-emphasis-`).
fn tipo_de(classe: &str, nome: &str) -> TipoAnimacao {
    use TipoAnimacao as T;
    if classe == "emphasis" {
        return match nome {
            "spin" => T::Giro,
            "grow-and-shrink" => T::Aumentar,
            "transparency" => T::Transparencia,
            "teeter" => T::Oscilar,
            "blink" => T::Piscar,
            _ => T::Pulsar,
        };
    }
    let tem = |p: &[&str]| p.iter().any(|p| nome.contains(p));
    match nome {
        "appear" | "disappear" => T::Aparecer,
        _ if tem(&["fly-in-slow", "fly-out-slow", "crawl"]) => T::Deslizar,
        _ if tem(&["fly-"]) => T::Voar,
        _ if tem(&["zoom"]) => T::Zoom,
        _ if tem(&["stretchy"]) => T::Revelar,
        _ if tem(&["peek"]) => T::Surgir,
        _ if tem(&["ascend", "descend", "float", "rise-up", "sink-down"]) => T::Flutuar,
        _ if tem(&["split"]) => T::Dividir,
        _ if tem(&["wipe"]) => T::Apagar,
        _ if tem(&["box", "circle", "diamond", "plus", "checkerboard"]) => T::Forma,
        _ if tem(&["wheel", "wedge"]) => T::Roda,
        _ if tem(&["venetian-blinds", "random-bars"]) => T::Barras,
        _ if tem(&["turn-and-grow", "pinwheel", "spinner"]) => T::Girar,
        _ if tem(&["bounce"]) => T::Rebote,
        _ if tem(&["expand"]) => T::Expandir,
        _ if tem(&["compress", "contract"]) => T::Contrair,
        _ => T::Esmaecer,
    }
}

fn direcao_de(sub: Option<&str>) -> Direcao {
    match sub.unwrap_or("") {
        s if s.ends_with("-top") => Direcao::Cima,
        s if s.ends_with("-bottom") => Direcao::Baixo,
        s if s.ends_with("-left") => Direcao::Esquerda,
        s if s.ends_with("-right") => Direcao::Direita,
        _ => Direcao::default(),
    }
}

/// Os nós de efeito (os que têm `presentation:preset-class`), na ordem do arquivo.
fn efeitos<'a>(no: &'a No, saida: &mut Vec<&'a No>) {
    for f in &no.filhos {
        if f.attr("presentation:preset-class").is_some() {
            saida.push(f);
        } else {
            efeitos(f, saida);
        }
    }
}

/// O primeiro `smil:targetElement` do efeito.
fn alvo(no: &No) -> Option<&str> {
    no.attr("smil:targetElement").or_else(|| no.filhos.iter().find_map(alvo))
}

/// A duração do efeito em segundos: o comportamento mais longo, contando `smil:autoReverse` (toca de novo
/// ao contrário) e `smil:repeatCount` (o `anim:set` de visibilidade, de 1 ms, não passa dos outros).
fn duracao(no: &No) -> f32 {
    let mut d = 0.0_f32;
    for f in &no.filhos {
        if let Some(s) = f.attr("smil:dur").and_then(super::segundos) {
            let vezes = f.attr("smil:repeatCount").and_then(|r| r.parse::<f32>().ok()).unwrap_or(1.0) * if f.attr("smil:autoReverse") == Some("true") { 2.0 } else { 1.0 };
            d = d.max(s * vezes);
        }
        d = d.max(duracao(f));
    }
    d
}

/// Lê as animações de `pagina` e põe nos elementos: `ids` liga o `draw:id` da forma aos elementos que ela virou.
/// `paragrafos`: os ids que são de parágrafo (o efeito neles é "por parágrafo").
pub fn ler(pagina: &No, ids: &HashMap<String, Vec<u64>>, paragrafos: &HashSet<String>, elementos: &mut [Elemento]) {
    let Some(raiz) = pagina.filhos("anim:par").find(|p| p.attr("presentation:node-type") == Some("timing-root")) else { return };
    let mut lista = Vec::new();
    efeitos(raiz, &mut lista);
    let mut ordem: Vec<u64> = Vec::new();
    for ef in lista {
        let classe = ef.attr("presentation:preset-class").unwrap_or("");
        if !matches!(classe, "entrance" | "exit" | "emphasis") {
            continue; // trajetória, mídia
        }
        let Some((alvo_id, alvos)) = alvo(ef).and_then(|a| Some((a, ids.get(a)?))) else { continue };
        let por_paragrafo = paragrafos.contains(alvo_id);
        if alvos.iter().any(|id| ordem.contains(id)) {
            continue;
        }
        let id_preset = ef.attr("presentation:preset-id").unwrap_or("");
        let nome = ["ooo-entrance-", "ooo-exit-", "ooo-emphasis-"].iter().find_map(|p| id_preset.strip_prefix(p)).unwrap_or(id_preset);
        let mut tipo = tipo_de(classe, nome);
        if tipo == TipoAnimacao::Aumentar {
            // Crescer/Encolher é um efeito só: o `smil:by` negativo (-0.33) é o Diminuir.
            let mut escala = Vec::new();
            ef.todos("anim:animateTransform", &mut escala);
            if escala.iter().filter_map(|t| t.attr("smil:by")).any(|b| b.trim_start().starts_with('-')) {
                tipo = TipoAnimacao::Diminuir;
            }
        }
        let d = duracao(ef);
        let a = Animacao {
            tipo,
            inicio: match ef.attr("presentation:node-type") {
                Some("with-previous") => InicioAnimacao::ComAnterior,
                Some("after-previous") => InicioAnimacao::AposAnterior,
                _ => InicioAnimacao::AoClicar,
            },
            direcao: direcao_de(ef.attr("presentation:preset-sub-type")),
            // Em centésimos: o Piscar grava 1/6 da duração em ms e voltaria 1,248 s em vez de 1,25 s.
            duracao: if d > 0.01 { (d.clamp(0.05, 60.0) * 100.0).round() / 100.0 } else { Animacao::default().duracao },
            atraso: ef.attr("smil:begin").and_then(super::segundos).unwrap_or(0.0).clamp(0.0, 60.0),
            saida: classe == "exit",
            por_paragrafo,
            ordem: 0,
        };
        for e in elementos.iter_mut().filter(|e| alvos.contains(&e.id)) {
            e.animacao = a.clone();
        }
        ordem.extend(alvos);
    }
    for e in elementos.iter_mut() {
        if let Some(n) = ordem.iter().position(|id| *id == e.id) {
            e.animacao.ordem = n as u32 + 1;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn efeitos_do_impress_viram_animacoes() {
        // Trechos como o LibreOffice grava (abrindo o .pptx exportado pelo app).
        let xml = r#"<draw:page xmlns:draw="d" xmlns:anim="a" xmlns:smil="s" xmlns:presentation="p" xmlns:svg="v"><anim:par smil:dur="indefinite" presentation:node-type="timing-root"><anim:seq presentation:node-type="main-sequence">
<anim:par smil:begin="next"><anim:par smil:begin="0s"><anim:par smil:begin="0s" presentation:node-type="on-click" presentation:preset-class="exit" presentation:preset-id="ooo-exit-fly-out" presentation:preset-sub-type="from-top"><anim:animate smil:dur="1s" smil:targetElement="id7" smil:attributeName="y"/><anim:set smil:begin="0.999s" smil:dur="0.001s" smil:targetElement="id7" smil:attributeName="visibility" smil:to="hidden"/></anim:par></anim:par>
<anim:par smil:begin="1s"><anim:par smil:begin="0.25s" presentation:node-type="after-previous" presentation:preset-class="entrance" presentation:preset-id="ooo-entrance-wipe" presentation:preset-sub-type="from-right"><anim:set smil:dur="0.001s" smil:targetElement="id5" smil:attributeName="visibility" smil:to="visible"/><anim:transitionFilter smil:dur="0.75s" smil:targetElement="id5" smil:type="barWipe"/></anim:par></anim:par></anim:par>
<anim:par smil:begin="next"><anim:par smil:begin="0s"><anim:par smil:begin="0s" presentation:node-type="with-previous" presentation:preset-class="emphasis" presentation:preset-id="ooo-emphasis-grow-and-shrink"><anim:animateTransform smil:dur="0.5s" smil:targetElement="id9" smil:by="-0.33,-0.33" svg:type="scale"/></anim:par></anim:par>
<anim:par smil:begin="0s"><anim:par smil:begin="0s" presentation:node-type="after-previous" presentation:preset-class="emphasis" presentation:preset-id="ooo-emphasis-blink"><anim:set smil:dur="0.1s" smil:autoReverse="true" smil:repeatCount="3" smil:targetElement="id11"/></anim:par></anim:par></anim:par>
</anim:seq></anim:par></draw:page>"#;
        let no = crate::xml::ler(xml.as_bytes(), "content.xml").unwrap();
        let mut els: Vec<Elemento> = (1..=5).map(|id| Elemento { id, ..Elemento::default() }).collect();
        let ids: HashMap<String, Vec<u64>> = [("id5".into(), vec![1]), ("id7".into(), vec![2]), ("id9".into(), vec![3]), ("id11".into(), vec![4])].into();
        ler(&no, &ids, &HashSet::new(), &mut els);
        let a: Vec<_> = els.iter().map(|e| (e.animacao.tipo, e.animacao.ordem)).collect();
        assert_eq!(a, vec![(TipoAnimacao::Apagar, 2), (TipoAnimacao::Voar, 1), (TipoAnimacao::Diminuir, 3), (TipoAnimacao::Piscar, 4), (TipoAnimacao::Nenhuma, 0)]);
        let voar = &els[1].animacao;
        assert!(voar.saida && voar.direcao == Direcao::Cima && voar.duracao == 1.0 && voar.inicio == InicioAnimacao::AoClicar);
        let limpar = &els[0].animacao;
        assert_eq!((limpar.direcao, limpar.duracao, limpar.atraso, limpar.inicio, limpar.saida), (Direcao::Direita, 0.75, 0.25, InicioAnimacao::AposAnterior, false));
        assert_eq!(els[2].animacao.inicio, InicioAnimacao::ComAnterior);
        // Piscar: o anim:set de 0,1 s que volta e repete 3 vezes dura 0,6 s; não é a visibilidade de 1 ms.
        let mut piscar = vec![Elemento { id: 9, ..Elemento::default() }];
        ler(&no, &[("id11".into(), vec![9])].into(), &HashSet::new(), &mut piscar);
        assert_eq!(piscar[0].animacao.tipo, TipoAnimacao::Piscar);
        assert!((piscar[0].animacao.duracao - 0.6).abs() < 1e-4, "{}", piscar[0].animacao.duracao);
        // O mesmo efeito apontado para um parágrafo da caixa (o `xml:id` dele) é "por parágrafo".
        let mut texto = vec![Elemento { id: 9, ..Elemento::default() }];
        ler(&no, &[("id5".into(), vec![9])].into(), &["id5".to_string()].into(), &mut texto);
        assert!(texto[0].animacao.por_paragrafo && texto[0].animacao.tipo == TipoAnimacao::Apagar);
    }
}
