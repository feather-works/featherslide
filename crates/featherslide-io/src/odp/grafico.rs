//! O gráfico do `.odp`: o objeto embutido (`draw:object xlink:href="./Object 1"`) com `chart:chart`. Os dados
//! vêm da tabela local (`table:table`), pelas faixas de cada série (`chart:values-cell-range-address`), das
//! categorias (`chart:categories`) e, na dispersão, do x (`chart:domain`). O tipo é o `chart:class` com o
//! `chart:vertical`/`chart:stacked`/`chart:percentage` do estilo da área; as cores, as das séries (e das fatias).

use featherslide_core::dados::{Grafico, COLUNAS_MAX, LINHAS_MAX};

use super::Estilos;
use crate::xml::No;

/// A célula `$B$2` (coluna, linha) a partir de 0.
fn celula(ref_: &str) -> Option<(usize, usize)> {
    let r: String = ref_.chars().filter(|c| *c != '$' && *c != '.').collect();
    let corte = r.find(|c: char| c.is_ascii_digit())?;
    let (letras, numero) = r.split_at(corte);
    // Arquivo estragado com coluna ou linha gigante não estoura a conta: o Calc vai até XFD e 1 048 576.
    if letras.len() > 3 || numero.len() > 7 {
        return None;
    }
    let col = letras.chars().try_fold(0usize, |n, c| c.is_ascii_uppercase().then(|| n * 26 + (c as usize - 'A' as usize + 1)))?;
    let lin: usize = numero.parse().ok()?;
    (col > 0 && lin > 0).then(|| (col - 1, lin - 1))
}

/// As células de uma faixa (`local-table.$B$2:.$B$5`), em coluna ou em linha.
fn faixa(tabela: &[Vec<String>], endereco: &str) -> Vec<String> {
    let corpo = endereco.split_once('.').map_or(endereco, |(_, r)| r);
    let (a, b) = corpo.split_once(':').unwrap_or((corpo, corpo));
    let (Some((c0, l0)), Some((c1, l1))) = (celula(a), celula(b)) else { return Vec::new() };
    let pegar = |l: usize, c: usize| tabela.get(l).and_then(|v| v.get(c)).cloned().unwrap_or_default();
    if c0 == c1 {
        (l0..=l1.min(l0 + LINHAS_MAX)).map(|l| pegar(l, c0)).collect()
    } else {
        (c0..=c1.min(c0 + COLUNAS_MAX)).map(|c| pegar(l0, c)).collect()
    }
}

/// O gráfico de um `content.xml` de objeto (`office:document-content`). `None` se não for gráfico ou não tiver série.
pub fn ler(doc: &No) -> Option<Grafico> {
    let grafico = doc.caminho(&["office:body", "office:chart", "chart:chart"])?;
    let area = grafico.filho("chart:plot-area")?;
    let estilos = Estilos::juntar(&[doc]);
    let prop = |estilo: Option<&str>, grupo: &str, a: &str| estilos.propriedade(estilo, grupo, a);
    let sim = |a: &str| prop(area.attr("chart:style-name"), "style:chart-properties", a).as_deref() == Some("true");
    let sufixo = |area_: bool| if sim("chart:percentage") { "_100" } else if sim("chart:stacked") { if area_ { "_empilhada" } else { "_empilhadas" } } else { "" };
    let tipo = match grafico.attr("chart:class")? {
        "chart:bar" => format!("{}{}", if sim("chart:vertical") { "barras" } else { "colunas" }, sufixo(false)),
        "chart:line" => "linhas".into(),
        "chart:circle" => "pizza".into(),
        "chart:ring" => "rosca".into(),
        "chart:area" => format!("area{}", sufixo(true)),
        "chart:scatter" => "dispersao".into(),
        "chart:radar" | "chart:filled-radar" => "radar".into(),
        _ => return None,
    };
    let mut tabela = Vec::new();
    if let Some(t) = grafico.filho("table:table") {
        super::grade_da_tabela(t, &mut tabela, &mut Vec::new());
    }
    let pizza = tipo == "pizza" || tipo == "rosca";
    let series: Vec<&No> = area.filhos("chart:series").take(if pizza { 1 } else { COLUNAS_MAX - 1 }).collect();
    let primeira = series.first()?;
    let dispersao = tipo == "dispersao";
    let valores: Vec<Vec<String>> = series.iter().map(|s| s.attr("chart:values-cell-range-address").map_or_else(Vec::new, |r| faixa(&tabela, r))).collect();
    let categorias = if dispersao {
        primeira.filho("chart:domain").and_then(|d| d.attr("table:cell-range-address")).map(|r| faixa(&tabela, r))
    } else {
        area.filhos("chart:axis").find_map(|e| e.filho("chart:categories")).and_then(|c| c.attr("table:cell-range-address")).map(|r| faixa(&tabela, r))
    }
    .unwrap_or_default();
    let linhas = valores.iter().map(Vec::len).chain([categorias.len()]).max().unwrap_or(0).min(LINHAS_MAX - 1);
    let nome = |i: usize, s: &No| s.attr("chart:label-cell-address").and_then(|r| faixa(&tabela, r).into_iter().next()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Série {}", i + 1));
    let mut grade = vec![std::iter::once(if dispersao { "x".to_string() } else { String::new() }).chain(series.iter().enumerate().map(|(i, s)| nome(i, s))).collect::<Vec<_>>()];
    for c in 0..linhas {
        let mut l = vec![categorias.get(c).cloned().filter(|v| !v.is_empty()).unwrap_or_else(|| if dispersao { (c + 1).to_string() } else { format!("Categoria {}", c + 1) })];
        l.extend(valores.iter().map(|v| v.get(c).cloned().unwrap_or_default()));
        grade.push(l);
    }
    // A cor de cada série (na linha, a do traço), ou de cada fatia na pizza e na rosca.
    let linha = matches!(tipo.as_str(), "linhas" | "radar" | "dispersao");
    let cor = |estilo: Option<&str>| {
        let g = |a: &str| prop(estilo, "style:graphic-properties", a);
        super::cor(if linha { g("svg:stroke-color").or_else(|| g("draw:fill-color")) } else { g("draw:fill-color") }).unwrap_or_default()
    };
    let cores = if pizza {
        primeira.filhos("chart:data-point").take(linhas).map(|d| cor(d.attr("chart:style-name"))).collect()
    } else {
        series.iter().map(|s| cor(s.attr("chart:style-name"))).collect()
    };
    let titulo = grafico.filho("chart:title").map(super::texto_da_caixa).unwrap_or_default();
    Some(Grafico { tipo, titulo, grade, cores })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn colunas_empilhadas_e_dispersao_do_impress() {
        // Como o LibreOffice grava (trechos do `Object N/content.xml`).
        let doc = |classe: &str, estilo: &str, series: &str, eixo: &str, tabela: &str| {
            format!(r##"<office:document-content xmlns:office="o" xmlns:chart="c" xmlns:table="t" xmlns:text="x" xmlns:style="s" xmlns:draw="d" xmlns:svg="v"><office:automatic-styles><style:style style:name="pa"><style:chart-properties {estilo}/></style:style><style:style style:name="s1"><style:graphic-properties draw:fill-color="#1a73e8" svg:stroke-color="#ff0000"/></style:style></office:automatic-styles><office:body><office:chart><chart:chart chart:class="{classe}"><chart:title><text:p>Vendas</text:p></chart:title><chart:plot-area chart:style-name="pa">{eixo}{series}</chart:plot-area><table:table table:name="local-table"><table:table-header-rows>{}</table:table-header-rows><table:table-rows>{tabela}</table:table-rows></table:table></chart:chart></office:chart></office:body></office:document-content>"##, linha(&["", "A", "B"]))
        };
        fn linha(c: &[&str]) -> String {
            format!("<table:table-row>{}</table:table-row>", c.iter().map(|v| format!("<table:table-cell><text:p>{v}</text:p></table:table-cell>")).collect::<String>())
        }
        let ler_xml = |s: String| ler(&crate::xml::ler(s.as_bytes(), "content.xml").unwrap()).unwrap();
        let series = r#"<chart:series chart:style-name="s1" chart:values-cell-range-address="local-table.$B$2:.$B$3" chart:label-cell-address="local-table.$B$1"/><chart:series chart:values-cell-range-address="local-table.$C$2:.$C$3" chart:label-cell-address="local-table.$C$1"/>"#;
        let eixo = r#"<chart:axis chart:dimension="x"><chart:categories table:cell-range-address="local-table.$A$2:.$A$3"/></chart:axis>"#;
        let g = ler_xml(doc("chart:bar", r#"chart:vertical="true" chart:stacked="true""#, series, eixo, &(linha(&["Jan", "1", "2"]) + &linha(&["Fev", "3", "4"]))));
        assert_eq!((g.tipo.as_str(), g.titulo.as_str()), ("barras_empilhadas", "Vendas"));
        assert_eq!(g.grade, vec![vec!["", "A", "B"], vec!["Jan", "1", "2"], vec!["Fev", "3", "4"]]);
        assert_eq!(g.cores, vec!["#1a73e8".to_string(), String::new()]);
        // Dispersão: o x vem do `chart:domain` (o LibreOffice põe numa coluna ao lado).
        let disp = r#"<chart:series chart:style-name="s1" chart:values-cell-range-address="local-table.$B$2:.$B$3" chart:label-cell-address="local-table.$B$1"><chart:domain table:cell-range-address="local-table.$C$2:.$C$3"/></chart:series>"#;
        let g = ler_xml(doc("chart:scatter", "", disp, "", &(linha(&["", "12", "1"]) + &linha(&["", "30", "2.5"]))));
        assert_eq!(g.tipo, "dispersao");
        assert_eq!(g.grade, vec![vec!["x", "A"], vec!["1", "12"], vec!["2.5", "30"]]);
        assert_eq!(g.cores, vec!["#ff0000".to_string()], "na dispersão, a cor do traço");
        assert_eq!(faixa(&[vec!["a".into(), "b".into(), "c".into()]], "local-table.$A$1:.$C$1"), vec!["a", "b", "c"]);
        assert_eq!(celula("$AB$10"), Some((27, 9)));
        assert_eq!(celula("$AAAAAAAAAAAAAAAAAAAA$1"), None, "coluna gigante não estoura");
        assert!(faixa(&[], "local-table.$A$1:.$A$99999999999999999999").is_empty());
    }
}
