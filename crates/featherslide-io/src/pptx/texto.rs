//! O texto de uma forma do `.pptx` e o estilo dele, com a herança do PowerPoint: a letra do
//! trecho → o estilo da própria forma → o da caixa equivalente no layout → no mestre → os
//! estilos de texto do mestre (`p:txStyles`). O que nenhum nível diz fica com o padrão.
//!
//! O FeatherSlide guarda **um** estilo por caixa: vale o predominante (o que cobre mais área: letras × tamanho). Os
//! marcadores viram o caractere "•" no começo do parágrafo (o motor ainda não tem lista).

use featherslide_core::modelo::{Alinhamento, EstiloDoTexto, Vertical};

use super::cores::Tema;
use crate::xml::No;

/// Os níveis de onde o estilo de uma forma pode vir, do mais próximo ao mais geral.
pub struct Heranca<'a> {
    /// O `p:txBody` da própria forma.
    pub proprio: Option<&'a No>,
    /// O `p:txBody` da caixa equivalente no layout e no mestre.
    pub layout: Option<&'a No>,
    pub mestre: Option<&'a No>,
    /// O estilo do mestre para este tipo de caixa (`p:titleStyle`, `p:bodyStyle`, `p:otherStyle`).
    pub estilo_mestre: Option<&'a No>,
    /// O número do slide, que entra no campo `a:fld type="slidenum"` (0 = deixar o texto do campo).
    pub numero: usize,
}

impl<'a> Heranca<'a> {
    /// Os `a:lvlNpPr` do nível `nivel` (0 = primeiro), do mais próximo ao mais geral.
    fn niveis(&self, nivel: usize) -> Vec<&'a No> {
        let nome = format!("a:lvl{}pPr", nivel + 1);
        [self.proprio, self.layout, self.mestre]
            .into_iter()
            .flatten()
            .filter_map(|t| t.filho("a:lstStyle")?.filho(&nome))
            .chain(self.estilo_mestre.and_then(|e| e.filho(&nome)))
            .collect()
    }

    /// O `a:bodyPr` de cada nível.
    pub(super) fn corpos(&self) -> Vec<&'a No> {
        [self.proprio, self.layout, self.mestre].into_iter().flatten().filter_map(|t| t.filho("a:bodyPr")).collect()
    }
}

/// O nível (0, 1…) de um parágrafo.
fn nivel_de(p: &No) -> usize {
    p.filho("a:pPr").and_then(|pp| pp.num("lvl")).map_or(0, |n| n.max(0.0) as usize).min(8)
}

/// O marcador de um parágrafo: um sinal ou a numeração automática (`a:buAutoNum`: o `type` e o `startAt`).
enum Marcador {
    Sinal,
    Numero(String, u32),
}

/// O marcador do parágrafo, olhando o próprio `a:pPr` e depois os níveis.
fn marcador(p: &No, niveis: &[&No]) -> Option<Marcador> {
    let proprio = p.filho("a:pPr");
    for pp in proprio.into_iter().chain(niveis.iter().copied()) {
        if pp.filho("a:buNone").is_some() {
            return None;
        }
        if let Some(c) = pp.filho("a:buChar") {
            // Marcador invisível (espaço de largura zero) é o jeito de um modelo não mostrar marcador.
            return c.attr("char").filter(|c| !c.trim_matches(|x: char| x.is_whitespace() || x == '\u{200b}').is_empty()).map(|_| Marcador::Sinal);
        }
        if let Some(n) = pp.filho("a:buAutoNum") {
            let inicio = n.num("startAt").map_or(1, |v| v.clamp(1.0, 1000.0) as u32);
            return Some(Marcador::Numero(n.attr("type").unwrap_or("arabicPeriod").to_string(), inicio));
        }
    }
    None
}

/// O texto de um parágrafo: trechos, campos e quebras de linha.
/// `cap="all"` (caixa alta) vem no trecho ou nos níveis; o texto sai em maiúsculas.
fn texto_do_paragrafo(p: &No, niveis: &[&No], numero: usize) -> String {
    let mut s = String::new();
    for f in &p.filhos {
        match f.nome.as_str() {
            "a:r" | "a:fld" => {
                let numero = (numero > 0 && f.attr("type") == Some("slidenum")).then(|| numero.to_string());
                let t = numero.as_deref().unwrap_or_else(|| f.filho("a:t").map_or("", |t| t.texto.as_str()));
                let cap = f.filho("a:rPr").into_iter().chain(niveis.iter().filter_map(|n| n.filho("a:defRPr"))).find_map(|n| n.attr("cap"));
                // shortcut: caixa alta vira o próprio texto em maiúsculas (editar mostra maiúsculas); guardar a opção se pedirem.
                if cap == Some("all") { s.push_str(&t.to_uppercase()) } else { s.push_str(t) }
            }
            "a:br" => s.push(featherslide_core::quadro::QUEBRA_DE_LINHA),
            _ => {}
        }
    }
    s
}

/// O número `n` no estilo do `buAutoNum` (`arabicPeriod` = "1.", `alphaLcParenR` = "a)",
/// `romanUcPeriod` = "I."…).
fn numerar(tipo: &str, n: u32) -> String {
    let romano = |mut n: u32| {
        let mut s = String::new();
        for (v, r) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
            while n >= v {
                s.push_str(r);
                n -= v;
            }
        }
        s
    };
    // a, b … z, aa, bb … como no PowerPoint.
    // Teto: a letra se repete n/26 vezes; um arquivo com milhares de itens pedia gigabytes de texto.
    let letra = |n: u32| { let n = n.min(1000); ((((n - 1) % 26) as u8 + b'a') as char).to_string().repeat(((n - 1) / 26 + 1) as usize) };
    let num = if tipo.starts_with("alphaLc") {
        letra(n)
    } else if tipo.starts_with("alphaUc") {
        letra(n).to_uppercase()
    } else if tipo.starts_with("romanLc") {
        romano(n)
    } else if tipo.starts_with("romanUc") {
        romano(n).to_uppercase()
    } else {
        n.to_string()
    };
    if tipo.ends_with("ParenBoth") {
        format!("({num})")
    } else if tipo.ends_with("ParenR") {
        format!("{num})")
    } else if tipo.ends_with("Plain") {
        num
    } else {
        format!("{num}.")
    }
}

/// O texto inteiro da caixa, um parágrafo por linha, com os marcadores.
pub fn texto(corpo: &No, h: &Heranca) -> String {
    // A numeração conta por nível: um parágrafo sem número no mesmo nível recomeça; um nível acima zera os de baixo.
    let mut contagem = [0u32; 9];
    let mut linhas: Vec<String> = corpo
        .filhos("a:p")
        .map(|p| {
            let nivel = nivel_de(p);
            let niveis = h.niveis(nivel);
            let t = texto_do_paragrafo(p, &niveis, h.numero);
            if t.is_empty() {
                return t;
            }
            contagem[nivel + 1..].iter_mut().for_each(|c| *c = 0);
            let recuo = "    ".repeat(nivel);
            match marcador(p, &niveis) {
                Some(Marcador::Sinal) => format!("{recuo}• {t}"),
                Some(Marcador::Numero(tipo, inicio)) => {
                    contagem[nivel] = if contagem[nivel] == 0 { inicio } else { contagem[nivel] + 1 };
                    format!("{recuo}{} {t}", numerar(&tipo, contagem[nivel]))
                }
                None => {
                    contagem[nivel] = 0;
                    t
                }
            }
        })
        .collect();
    while linhas.last().is_some_and(|l| l.trim().is_empty()) {
        linhas.pop();
    }
    linhas.join("\n")
}

/// O primeiro parágrafo com texto (é o alinhamento dele que vale para a caixa).
fn primeiro_paragrafo(corpo: &No) -> Option<&No> {
    corpo.filhos("a:p").find(|p| !texto_do_paragrafo(p, &[], 0).trim().is_empty()).or_else(|| corpo.filho("a:p"))
}

/// O estilo de um trecho (`a:rPr`, ou nenhum) no nível dado, com a herança resolvida.
fn estilo_do_trecho(trecho: Option<&No>, niveis: &[&No], h: &Heranca, tema: &Tema, escala: f32) -> EstiloDoTexto {
    let fontes: Vec<&No> = trecho.into_iter().chain(niveis.iter().filter_map(|n| n.filho("a:defRPr"))).collect();
    let achar = |f: &dyn Fn(&No) -> Option<String>| fontes.iter().find_map(|n| f(n));
    let padrao = EstiloDoTexto::default();
    let tamanho = achar(&|n| n.attr("sz").map(String::from)).and_then(|s| s.parse::<f32>().ok()).map_or(18.0, |s| s / 100.0);
    let fator = h.corpos().first().and_then(|b| b.filho("a:normAutofit")).and_then(|a| a.num("fontScale")).map_or(1.0, |f| f as f32 / 100_000.0);
    let liga = |nome: &str| achar(&|n| n.attr(nome).map(String::from)).is_some_and(|v| v == "1" || v == "true");
    EstiloDoTexto {
        fonte: achar(&|n| n.filho("a:latin").and_then(|l| l.attr("typeface")).map(|f| tema.fonte(f))).filter(|f| !f.is_empty()).unwrap_or(padrao.fonte),
        tamanho: (tamanho * fator * escala * 10.0).round() / 10.0,
        // shortcut: letra vazada (`a:noFill` + `a:ln`) sai cheia na cor do contorno; desenhar só o contorno se pedirem.
        cor: achar(&|n| n.filho("a:solidFill").and_then(|s| tema.cor(s)).or_else(|| n.filho("a:noFill").and(n.caminho(&["a:ln", "a:solidFill"])).and_then(|s| tema.cor(s))))
            .unwrap_or_else(|| tema.cor_do_texto()),
        negrito: liga("b"),
        italico: liga("i"),
        sublinhado: achar(&|n| n.attr("u").map(String::from)).is_some_and(|u| u != "none"),
        sublinhado_duplo: achar(&|n| n.attr("u").map(String::from)).is_some_and(|u| u.starts_with("dbl")),
        tachado: achar(&|n| n.attr("strike").map(String::from)).is_some_and(|s| s != "noStrike"),
        tachado_duplo: achar(&|n| n.attr("strike").map(String::from)).is_some_and(|s| s == "dblStrike"),
        ..padrao
    }
}

/// O espaçamento entre letras da caixa (`spc`, centésimos de ponto), em pontos do slide: o dos trechos que mais
/// pesam (letras × tamanho, como o estilo predominante; "T É C N I C O" num rótulo). Antes ficava de fora e o rótulo saía colado.
pub fn espacamento_letras(corpo: Option<&No>, h: &Heranca, escala: f32) -> f32 {
    let mut contagem: Vec<(i64, usize)> = Vec::new();
    for p in corpo.into_iter().flat_map(|c| c.filhos("a:p")) {
        let niveis = h.niveis(nivel_de(p));
        // O campo (`a:fld`: número do slide, data) conta como trecho: senão o número sozinho saía no tamanho padrão.
        for r in p.filhos.iter().filter(|r| matches!(r.nome.as_str(), "a:r" | "a:fld")) {
            let letras = r.filho("a:t").map_or(0, |t| t.texto.trim().chars().count());
            if letras == 0 {
                continue;
            }
            let fontes = || r.filho("a:rPr").into_iter().chain(niveis.iter().filter_map(|n| n.filho("a:defRPr")));
            let spc = fontes().find_map(|n| n.num("spc")).filter(|v| v.is_finite()).unwrap_or(0.0) as i64;
            // O mesmo peso do estilo predominante (letras × tamanho): senão o rótulo miúdo e espaçado embaixo do
            // título da caixa espalhava o título também ("Ação ou entrega" / "RESPONSÁVEL · PRAZO").
            let sz = fontes().find_map(|n| n.num("sz")).filter(|v| v.is_finite() && *v > 0.0).map_or(1800, |v| v as usize);
            let peso = letras * sz;
            match contagem.iter_mut().find(|(v, _)| *v == spc) {
                Some((_, n)) => *n += peso,
                None => contagem.push((spc, peso)),
            }
        }
    }
    let spc = contagem.into_iter().max_by_key(|(_, n)| *n).map_or(0, |(v, _)| v);
    // Um valor absurdo do arquivo não espalha o texto pela tela.
    (spc as f32 / 100.0 * escala).clamp(-20.0, 100.0)
}

/// O estilo da caixa, já com a herança resolvida: o **predominante** (o que cobre mais área: letras × tamanho),
/// porque a caixa guarda um estilo só — um rótulo em negrito no começo não deixa tudo em negrito.
/// `escala` converte pontos do `.pptx` para os do slide.
pub fn estilo(corpo: Option<&No>, h: &Heranca, tema: &Tema, escala: f32) -> EstiloDoTexto {
    let mut contagem: Vec<(EstiloDoTexto, usize)> = Vec::new();
    for p in corpo.into_iter().flat_map(|c| c.filhos("a:p")) {
        let niveis = h.niveis(nivel_de(p));
        // O campo (`a:fld`: número do slide, data) conta como trecho: senão o número sozinho saía no tamanho padrão.
        for r in p.filhos.iter().filter(|r| matches!(r.nome.as_str(), "a:r" | "a:fld")) {
            let letras = r.filho("a:t").map_or(0, |t| t.texto.trim().chars().count());
            if letras == 0 {
                continue;
            }
            let e = estilo_do_trecho(r.filho("a:rPr"), &niveis, h, tema, escala);
            // Peso = letras × tamanho: o "000" de 140 pt vale mais que o " mil bpd" de 54 pt ao lado.
            let peso = letras * e.tamanho.max(1.0) as usize;
            match contagem.iter_mut().find(|(x, _)| *x == e) {
                Some((_, n)) => *n += peso,
                None => contagem.push((e, peso)),
            }
        }
    }
    let paragrafo = corpo.and_then(primeiro_paragrafo);
    let niveis = h.niveis(paragrafo.map_or(0, nivel_de));
    // Caixa sem texto: o estilo do fim do parágrafo (`a:endParaRPr`), senão o subtítulo vazio voltava no tamanho e cor do layout.
    let base = contagem.into_iter().max_by_key(|(_, n)| *n).map(|(e, _)| e)
        .unwrap_or_else(|| estilo_do_trecho(paragrafo.and_then(|p| p.filho("a:endParaRPr")), &niveis, h, tema, escala));
    let alinhar = paragrafo.and_then(|p| p.filho("a:pPr")).and_then(|pp| pp.attr("algn")).or_else(|| niveis.iter().find_map(|n| n.attr("algn")));
    let ancora = h.corpos().iter().find_map(|b| b.attr("anchor"));
    // Entrelinha: `spcPct` é fração da linha simples (1,2 × a letra); `spcPts`, em centésimos de ponto.
    let lnspc = paragrafo.and_then(|p| p.filho("a:pPr")).into_iter().chain(niveis.iter().copied()).find_map(|n| n.filho("a:lnSpc"));
    let entrelinha = lnspc.and_then(|l| l.filho("a:spcPct")).and_then(|s| s.num("val")).map(|v| (v / 100_000.0) as f32 * featherslide_core::quadro::ENTRELINHA)
        .or_else(|| lnspc.and_then(|l| l.filho("a:spcPts")).and_then(|s| s.num("val")).filter(|_| base.tamanho > 0.0).map(|v| (v / 100.0) as f32 * escala / base.tamanho))
        .filter(|e| e.is_finite() && *e > 0.0)
        .unwrap_or(base.entrelinha);
    // Recuos (`marL`, `marR`, `indent`, em EMU) e espaço antes/depois (`spcPts` em centésimos de
    // ponto; `spcPct` em fração da linha), do 1º parágrafo ou herdados do nível dele.
    let cadeia: Vec<&No> = paragrafo.and_then(|p| p.filho("a:pPr")).into_iter().chain(niveis.iter().copied()).collect();
    let emu = |nome: &str| cadeia.iter().find_map(|n| n.num(nome)).map_or(0.0, |v| v as f32 / 12_700.0 * escala);
    let espaco = |nome: &str| {
        let s = cadeia.iter().find_map(|n| n.filho(nome));
        s.and_then(|s| s.filho("a:spcPts")).and_then(|p| p.num("val")).map(|v| v as f32 / 100.0 * escala)
            .or_else(|| s.and_then(|s| s.filho("a:spcPct")).and_then(|p| p.num("val")).map(|v| v as f32 / 100_000.0 * base.tamanho * entrelinha))
            .unwrap_or(0.0)
    };
    let paragrafo_estilo = featherslide_core::modelo::Paragrafo { recuo: emu("marL"), recuo_direito: emu("marR"), primeira_linha: emu("indent"), antes: espaco("a:spcBef"), depois: espaco("a:spcAft") }.limitado();
    EstiloDoTexto {
        entrelinha,
        paragrafo: paragrafo_estilo,
        alinhamento: match alinhar {
            Some("ctr") => Alinhamento::Centro,
            Some("r") => Alinhamento::Direita,
            Some("just" | "dist" | "justLow" | "thaiDist") => Alinhamento::Justificado,
            _ => Alinhamento::Esquerda,
        },
        vertical: match ancora {
            Some("ctr") => Vertical::Meio,
            Some("b") => Vertical::Base,
            _ => Vertical::Topo,
        },
        ..base
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn numeracao_automatica_por_tipo_e_por_nivel() {
        assert_eq!((numerar("arabicPeriod", 3), numerar("alphaLcParenR", 2), numerar("romanUcPeriod", 4), numerar("arabicParenBoth", 1)), ("3.".into(), "b)".into(), "IV.".into(), "(1)".into()));
        assert_eq!(numerar("alphaUcPeriod", 27), "AA.");
        assert!(numerar("alphaLcPeriod", u32::MAX).len() < 50, "letras com teto");
        let par = |lvl: u8, num: &str, t: &str| format!(r#"<a:p><a:pPr lvl="{lvl}">{num}</a:pPr><a:r><a:t>{t}</a:t></a:r></a:p>"#);
        let auto = r#"<a:buAutoNum type="arabicPeriod"/>"#;
        let sub = r#"<a:buAutoNum type="alphaLcParenR"/>"#;
        let xml = format!("<p:txBody>{}{}{}{}{}</p:txBody>", par(0, auto, "um"), par(1, sub, "a"), par(1, sub, "b"), par(0, auto, "dois"), par(1, sub, "de novo"));
        let corpo = crate::xml::ler(xml.as_bytes(), "t").unwrap();
        let h = Heranca { proprio: Some(&corpo), layout: None, mestre: None, estilo_mestre: None, numero: 1 };
        assert_eq!(texto(&corpo, &h), "1. um\n    a) a\n    b) b\n2. dois\n    a) de novo");
    }

    #[test]
    fn numero_grande_vale_mais_que_a_unidade_pequena_ao_lado() {
        let xml = r#"<p:txBody><a:p><a:r><a:rPr sz="14000" b="1"/><a:t>000</a:t></a:r><a:r><a:rPr sz="5400"/><a:t> mil bpd</a:t></a:r></a:p></p:txBody>"#;
        let corpo = crate::xml::ler(xml.as_bytes(), "t").unwrap();
        let h = Heranca { proprio: Some(&corpo), layout: None, mestre: None, estilo_mestre: None, numero: 1 };
        let e = estilo(Some(&corpo), &h, &Tema::default(), 1.0);
        assert_eq!((e.tamanho, e.negrito), (140.0, true));
    }
}
