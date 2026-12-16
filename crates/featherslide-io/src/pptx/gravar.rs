//! Grava a apresentação como `.pptx`, para abrir no PowerPoint, no Google Apresentações e no
//! Impress: slides no tamanho certo, caixas de texto (fonte, tamanho, cor, negrito, itálico,
//! sublinhado, alinhamento, margem), formas prontas com cor e contorno, fotos, giro, fundo
//! sólido e anotações do apresentador.
//!
//! Tabelas viram `a:tbl` e gráficos viram gráficos nativos (`c:chartSpace` com os valores guardados
//! no próprio XML), que o PowerPoint e o Impress desenham e deixam formatar.
//!
//! shortcut: ícones, WordArt e caminhos vetoriais ainda não têm equivalente e ficam de fora (a função
//! devolve quantos); animações e transições também; o gráfico vai sem a planilha embutida (editar os
//! dados no PowerPoint pede uma). Gravar cada um quando a pessoa pedir.

use std::fmt::Write as _;
use std::io::{Cursor, Write};

use featherslide_core::modelo::{Alinhamento, Apresentacao, Elemento, Papel, Slide, Tipo, Vertical};
use zip::write::SimpleFileOptions;

use super::EMU_POR_PT;
use crate::base64::de_data_url;

/// O que a gravação fez: os bytes do `.pptx` e quantos elementos ficaram de fora.
pub struct Gravado {
    pub bytes: Vec<u8>,
    pub de_fora: usize,
}

const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const R_SLIDE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide";
const R_LAYOUT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout";
const R_MESTRE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster";
const R_TEMA: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme";
const R_IMAGEM: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const R_NOTAS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide";
const R_COMENTARIOS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";
const R_MESTRE_NOTAS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesMaster";
const R_GRAFICO: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart";
const R_LINK: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";

fn emu(pt: f32) -> i64 {
    (f64::from(pt) * EMU_POR_PT).round() as i64
}

pub(super) fn esc(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            // Controle fora de \t\n\r é proibido em XML 1.0.
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => s.push(c),
        }
    }
    s
}

/// `#rrggbb` → `RRGGBB` (vazio ou inválido: `None`).
fn hex(cor: &str) -> Option<String> {
    let h = cor.trim().strip_prefix('#')?;
    (h.len() >= 6 && h[..6].chars().all(|c| c.is_ascii_hexdigit())).then(|| h[..6].to_ascii_uppercase())
}

/// A geometria pronta do PowerPoint para um tipo (`None`: sem equivalente, fica de fora).
pub(crate) fn geometria(t: Tipo) -> Option<&'static str> {
    Some(match t {
        Tipo::Texto | Tipo::Retangulo => "rect",
        Tipo::RetanguloArredondado => "roundRect",
        Tipo::Elipse | Tipo::Circulo => "ellipse",
        Tipo::Triangulo => "triangle",
        Tipo::TrianguloRetangulo => "rtTriangle",
        Tipo::Seta => "rightArrow",
        Tipo::SetaEsquerda => "leftArrow",
        Tipo::SetaDupla => "leftRightArrow",
        Tipo::SetaCima => "upArrow",
        Tipo::SetaBaixo => "downArrow",
        Tipo::Chevron => "chevron",
        Tipo::Linha => "line",
        Tipo::Setor => "pie",
        Tipo::Losango => "diamond",
        Tipo::Pentagono => "pentagon",
        Tipo::Hexagono => "hexagon",
        Tipo::Heptagono => "heptagon",
        Tipo::Octogono => "octagon",
        Tipo::Decagono => "decagon",
        Tipo::Dodecagono => "dodecagon",
        Tipo::Trapezio => "trapezoid",
        Tipo::Paralelogramo => "parallelogram",
        Tipo::Estrela => "star5",
        Tipo::Estrela4 => "star4",
        Tipo::Estrela6 => "star6",
        Tipo::Estrela8 => "star8",
        Tipo::Estrela10 => "star10",
        Tipo::Estrela12 => "star12",
        Tipo::Cruz => "plus",
        Tipo::Documento => "flowChartDocument",
        Tipo::Anel => "donut",
        Tipo::Arco => "arc",
        Tipo::Corda => "chord",
        Tipo::Cubo => "cube",
        Tipo::Cilindro => "can",
        Tipo::Moldura => "frame",
        Tipo::CantoEmL => "corner",
        Tipo::Placa => "plaque",
        Tipo::Sol => "sun",
        Tipo::Lua => "moon",
        Tipo::Coracao => "heart",
        Tipo::Raio => "lightningBolt",
        Tipo::Nuvem => "cloud",
        // shortcut: vídeo e áudio ficam de fora do .pptx (contados em `de_fora`); gravar como p:pic com p:videoFile quando houver pedido.
        Tipo::Imagem | Tipo::Tabela | Tipo::Grafico | Tipo::Icone | Tipo::WordArt | Tipo::Caminho | Tipo::Midia => return None,
    })
}

/// O `a:xfrm` de um elemento (posição, tamanho, giro).
fn xfrm(e: &Elemento, prefixo: &str) -> String {
    let rot = if e.rotacao.rem_euclid(360.0) > 0.01 { format!(r#" rot="{}""#, (e.rotacao.rem_euclid(360.0) * 60_000.0).round() as i64) } else { String::new() };
    let (x, w, flip_h) = if e.largura < 0.0 { (e.x + e.largura, -e.largura, r#" flipH="1""#) } else { (e.x, e.largura, "") };
    let (y, h, flip_v) = if e.altura < 0.0 { (e.y + e.altura, -e.altura, r#" flipV="1""#) } else { (e.y, e.altura, "") };
    format!(r#"<{prefixo}:xfrm{rot}{flip_h}{flip_v}><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></{prefixo}:xfrm>"#, emu(x), emu(y), emu(w).max(0), emu(h).max(0))
}

/// O corpo de texto (`p:txBody`) de uma caixa.
fn corpo(e: &Elemento, escala: f32) -> String {
    let est = &e.estilo;
    let [esq, cima, dir, baixo] = e.margens();
    let ancora = match est.vertical {
        Vertical::Topo => "t",
        Vertical::Meio => "ctr",
        Vertical::Base => "b",
    };
    let algn = match est.alinhamento {
        Alinhamento::Esquerda => "l",
        Alinhamento::Centro => "ctr",
        Alinhamento::Direita => "r",
        Alinhamento::Justificado => "just",
    };
    let mut s = format!(
        r#"<p:txBody><a:bodyPr wrap="square" lIns="{}" tIns="{}" rIns="{}" bIns="{}" anchor="{ancora}"{}>{}</a:bodyPr><a:lstStyle/>"#,
        emu(esq),
        emu(cima),
        emu(dir),
        emu(baixo),
        if est.colunas == 2 { r#" numCol="2""# } else { "" },
        // A letra que o slide encolheu para caber encolhe igual no PowerPoint (a do grupo, como na tela).
        match escala {
            f if f < 1.0 => format!(r#"<a:normAutofit fontScale="{}"/>"#, (f * 100_000.0).round() as i64),
            _ => "<a:noAutofit/>".into(),
        }
    );
    let mut rpr = format!(r#" lang="pt-BR" sz="{}""#, (est.tamanho * 100.0).round().clamp(100.0, 400_000.0) as i64);
    if est.negrito {
        rpr.push_str(r#" b="1""#);
    }
    if est.italico {
        rpr.push_str(r#" i="1""#);
    }
    if est.sublinhado || est.sublinhado_duplo {
        rpr.push_str(if est.sublinhado_duplo { r#" u="dbl""# } else { r#" u="sng""# });
    }
    if est.tachado || est.tachado_duplo {
        rpr.push_str(if est.tachado_duplo { r#" strike="dblStrike""# } else { r#" strike="sngStrike""# });
    }
    // Espaçamento entre letras (`spc`, centésimos de ponto).
    if e.espacamento_letras.abs() > 0.01 {
        let _ = write!(rpr, r#" spc="{}""#, (e.espacamento_letras * 100.0).round() as i64);
    }
    let mut dentro = String::new();
    if let Some(c) = hex(&est.cor) {
        let _ = write!(dentro, r#"<a:solidFill><a:srgbClr val="{c}"/></a:solidFill>"#);
    }
    if !est.fonte.trim().is_empty() {
        let _ = write!(dentro, r#"<a:latin typeface="{}"/>"#, esc(&est.fonte));
    }
    // A entrelinha guardada é a do PowerPoint × 1,2 (a mesma conta da leitura): sem dividir, cada ida e volta somava 20 %.
    let entrelinha = if est.entrelinha > 0.0 { format!(r#"<a:lnSpc><a:spcPct val="{}"/></a:lnSpc>"#, (est.entrelinha / featherslide_core::quadro::ENTRELINHA * 100_000.0).round() as i64) } else { String::new() };
    let par = est.paragrafo;
    let pt = |v: f32| (v * 100.0).round() as i64;
    let recuos = format!(r#" marL="{}" marR="{}" indent="{}""#, emu(par.recuo), emu(par.recuo_direito), emu(par.primeira_linha));
    let espacos = format!(r#"<a:spcBef><a:spcPts val="{}"/></a:spcBef><a:spcAft><a:spcPts val="{}"/></a:spcAft>"#, pt(par.antes), pt(par.depois));
    let paragrafos: Vec<&str> = if e.texto.is_empty() { vec![""] } else { e.texto.split('\n').collect() };
    for p in paragrafos {
        let _ = write!(s, r#"<a:p><a:pPr algn="{algn}"{recuos}>{entrelinha}{espacos}</a:pPr>"#);
        // A quebra de linha dentro do parágrafo vai como `a:br` (o PowerPoint não põe o espaço do parágrafo).
        for (i, linha) in p.split(featherslide_core::quadro::QUEBRA_DE_LINHA).enumerate() {
            if i > 0 {
                let _ = write!(s, r#"<a:br><a:rPr{rpr}>{dentro}</a:rPr></a:br>"#);
            }
            if !linha.is_empty() {
                // O número do rodapé vai como campo: o PowerPoint e o LibreOffice renumeram ao mudar a ordem.
                let (abre, fecha) = if e.id == featherslide_core::rodape::PRIMEIRO_ID + 2 {
                    (r#"<a:fld id="{5C8D3F7A-1B2C-4D5E-8F90-A1B2C3D4E5F6}" type="slidenum">"#, "</a:fld>")
                } else if e.id == featherslide_core::rodape::PRIMEIRO_ID && e.dados == DATA_DE_HOJE {
                    // A data curta do idioma do PowerPoint, atualizada ao abrir (a nossa "de hoje").
                    (r#"<a:fld id="{5C8D3F7A-1B2C-4D5E-8F90-A1B2C3D4E5F7}" type="datetime1">"#, "</a:fld>")
                } else {
                    ("<a:r>", "</a:r>")
                };
                let _ = write!(s, r#"{abre}<a:rPr{rpr}>{dentro}</a:rPr><a:t>{}</a:t>{fecha}"#, esc(linha));
            }
        }
        let _ = write!(s, r#"<a:endParaRPr{rpr}>{dentro}</a:endParaRPr></a:p>"#);
    }
    s.push_str("</p:txBody>");
    s
}

/// O tipo de caixa de layout do PowerPoint para o papel (título vira título no outro programa).
fn ph(papel: Papel, idx: usize) -> String {
    match papel {
        Papel::Titulo => r#"<p:nvPr><p:ph type="title"/></p:nvPr>"#.into(),
        Papel::Subtitulo => format!(r#"<p:nvPr><p:ph type="subTitle" idx="{idx}"/></p:nvPr>"#),
        Papel::Corpo => format!(r#"<p:nvPr><p:ph idx="{idx}"/></p:nvPr>"#),
        _ => "<p:nvPr/>".into(),
    }
}

/// Marca da caixa de data do rodapé quando a data é a de hoje (vai como campo `datetime1`).
const DATA_DE_HOJE: &str = "#DATA_DE_HOJE";

/// Uma forma ou caixa de texto.
fn forma(e: &Elemento, id: usize, geom: &str, escala: f32) -> String {
    forma_com(e, id, geom, &format!(r#"<a:prstGeom prst="{geom}"><a:avLst/></a:prstGeom>"#), "", escala)
}

/// `geom_xml`: o `a:prstGeom` ou `a:custGeom`; `pontas`: o que vai dentro do `a:ln` depois da cor (a seta).
fn forma_com(e: &Elemento, id: usize, geom: &str, geom_xml: &str, pontas: &str, escala: f32) -> String {
    let nome = match e.id.checked_sub(featherslide_core::rodape::PRIMEIRO_ID) {
        Some(k) => crate::pptx::NOMES_DO_RODAPE.get(k as usize).copied().unwrap_or("Forma"),
        None if e.tipo == Tipo::Texto => "Caixa de texto",
        None => "Forma",
    };
    let caixa = if e.tipo == Tipo::Texto { r#" txBox="1""# } else { "" };
    let mut s = format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{nome} {id}"/><p:cNvSpPr{caixa}/>{}</p:nvSpPr><p:spPr>{}{geom_xml}"#, ph(e.papel, id), xfrm(e, "a"));
    match hex(&e.preenchimento) {
        Some(c) if geom != "line" && geom != "arc" => {
            let _ = write!(s, r#"<a:solidFill><a:srgbClr val="{c}"/></a:solidFill>"#);
        }
        _ => s.push_str("<a:noFill/>"),
    }
    match hex(&e.contorno) {
        Some(c) => {
            let _ = write!(s, r#"<a:ln w="{}"><a:solidFill><a:srgbClr val="{c}"/></a:solidFill>{pontas}</a:ln>"#, emu(e.espessura.max(0.25)));
        }
        None => s.push_str("<a:ln><a:noFill/></a:ln>"),
    }
    s.push_str("</p:spPr>");
    if geom != "line" {
        s.push_str(&corpo(e, escala));
    }
    s.push_str("</p:sp>");
    s
}

/// Um caminho (conector, desenho livre, forma mesclada, SVG) como `a:custGeom`. `None` se não decodifica.
fn caminho(e: &Elemento, id: usize) -> Option<String> {
    use featherslide_core::vetores::Segmento;
    let (_, segmentos) = featherslide_core::vetores::decodificar(e).ok()?;
    if segmentos.is_empty() || e.largura.abs() < 0.01 || e.altura.abs() < 0.01 {
        return None;
    }
    if let Some(x) = conector_reto(e, id, &segmentos) {
        return Some(x);
    }
    let (w, h) = (emu(e.largura.abs()), emu(e.altura.abs()));
    // Pela caixa sem virar: o `flipH`/`flipV` do `xfrm` faz o espelho, como no slide.
    let pt = |p: &[f32; 2]| format!(r#"<a:pt x="{}" y="{}"/>"#, ((p[0] - e.x) / e.largura * w as f32).round() as i64, ((p[1] - e.y) / e.altura * h as f32).round() as i64);
    let mut d = String::new();
    for sg in &segmentos {
        match sg {
            Segmento::M(p) => d += &format!("<a:moveTo>{}</a:moveTo>", pt(p)),
            Segmento::L(p) => d += &format!("<a:lnTo>{}</a:lnTo>", pt(p)),
            Segmento::Q(a, b) => d += &format!("<a:quadBezTo>{}{}</a:quadBezTo>", pt(a), pt(b)),
            Segmento::C(a, b, c) => d += &format!("<a:cubicBezTo>{}{}{}</a:cubicBezTo>", pt(a), pt(b), pt(c)),
            Segmento::Z => d += "<a:close/>",
        }
    }
    let sem_fundo = if hex(&e.preenchimento).is_none() { r#" fill="none""# } else { "" };
    let geom = format!(r#"<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l="0" t="0" r="r" b="b"/><a:pathLst><a:path w="{w}" h="{h}"{sem_fundo}>{d}</a:path></a:pathLst></a:custGeom>"#);
    // A seta do fluxograma (`#SETA`) vira a ponta do traço.
    let seta = if e.dados.lines().any(|l| l == "#SETA") { r#"<a:tailEnd type="triangle"/>"# } else { "" };
    Some(forma_com(e, id, "custGeom", &geom, seta, 1.0))
}

/// Seta de um `#CON a b` (fluxograma, conector) feita de retas como conector de verdade (`p:cxnSp`): no PowerPoint
/// ela acompanha a forma arrastada. Reta = `straightConnector1`; deitada e depois em pé = `bentConnector2`;
/// deitada, em pé, deitada = `bentConnector3` (a dobra no `adj1`), e mais uma em pé = `bentConnector4`; as que começam em pé vão giradas (`rot`). As pontas vão como marcas `⟦CXN st|end id x y⟧` que `ligar_conectores`
/// troca pelo `a:stCxn`/`a:endCxn` depois que se sabe o id de cada forma no slide.
fn conector_reto(e: &Elemento, id: usize, segmentos: &[featherslide_core::vetores::Segmento]) -> Option<String> {
    use featherslide_core::vetores::Segmento;
    let con = e.dados.lines().find(|l| l.starts_with("#CON "))?;
    let mut partes = con.split_whitespace().skip(1).map(|t| t.parse::<u64>().ok());
    let (a, b) = (partes.next()??, partes.next()??);
    let [Segmento::M(inicio), resto @ ..] = segmentos else { return None };
    let mut pts = vec![*inicio];
    for sg in resto {
        let Segmento::L(p) = sg else { return None };
        pts.push(*p);
    }
    if e.rotacao.rem_euclid(360.0) > 0.01 {
        return None;
    }
    // Acha o giro e os espelhos que levam a forma pronta do PowerPoint (na caixa dela, antes de girar) aos pontos.
    // A caixa vai de uma ponta à outra; a dobra pode passar dela (laço que volta).
    let (p0, p1) = (pts[0], pts[pts.len() - 1]);
    let ([x0, y0], [x1, y1]) = ([p0[0].min(p1[0]), p0[1].min(p1[1])], [p0[0].max(p1[0]), p0[1].max(p1[1])]);
    let centro = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    let perto = |a: f32, b: f32| (a - b).abs() < 0.05;
    let mut achado = None;
    'busca: for giro in [0u32, 90, 180, 270] {
        let (w, h) = if giro % 180 == 0 { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
        let (sen, cos) = (giro as f32).to_radians().sin_cos();
        for (fh, fv) in [(false, false), (true, false), (false, true), (true, true)] {
            let l: Vec<[f32; 2]> = pts
                .iter()
                .map(|p| {
                    let (dx, dy) = (p[0] - centro[0], p[1] - centro[1]);
                    let (u, v) = (dx * cos + dy * sen + w / 2.0, -dx * sen + dy * cos + h / 2.0);
                    [if fh { w - u } else { u }, if fv { h - v } else { v }]
                })
                .collect();
            let comeca = perto(l[0][0], 0.0) && perto(l[0][1], 0.0) && perto(l[l.len() - 1][0], w) && perto(l[l.len() - 1][1], h);
            let forma = match l.len() {
                2 if comeca => Some(("straightConnector1", String::new())),
                3 if comeca && perto(l[1][0], w) && perto(l[1][1], 0.0) => Some(("bentConnector2", String::new())),
                4 if comeca && w > 0.05 && perto(l[1][1], 0.0) && perto(l[2][0], l[1][0]) && perto(l[2][1], h) => {
                    Some(("bentConnector3", format!(r#"<a:gd name="adj1" fmla="val {}"/>"#, (l[1][0] / w * 100_000.0).round() as i64)))
                }
                5 if comeca && w > 0.05 && h > 0.05 && perto(l[1][1], 0.0) && perto(l[2][0], l[1][0]) && perto(l[3][1], l[2][1]) && perto(l[3][0], w) => Some((
                    "bentConnector4",
                    format!(r#"<a:gd name="adj1" fmla="val {}"/><a:gd name="adj2" fmla="val {}"/>"#, (l[1][0] / w * 100_000.0).round() as i64, (l[2][1] / h * 100_000.0).round() as i64),
                )),
                _ => None,
            };
            if let Some(f) = forma {
                achado = Some((f, giro, fh, fv, w, h));
                break 'busca;
            }
        }
    }
    let ((prst, ajuste), giro, fh, fv, w, h) = achado?;
    let rot = if giro > 0 { format!(r#" rot="{}""#, giro * 60_000) } else { String::new() };
    let flip = |v: bool, n: &str| if v { format!(r#" {n}="1""#) } else { String::new() };
    let pontas = if e.dados.lines().any(|l| l == "#SETA") { r#"<a:tailEnd type="triangle"/>"# } else { "" };
    let ln = match hex(&e.contorno) {
        Some(c) => format!(r#"<a:ln w="{}"><a:solidFill><a:srgbClr val="{c}"/></a:solidFill>{pontas}</a:ln>"#, emu(e.espessura.max(0.25))),
        None => "<a:ln><a:noFill/></a:ln>".into(),
    };
    Some(format!(
        r#"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id="{id}" name="Conector {id}"/><p:cNvCxnSpPr>⟦CXN st {a} {} {}⟧⟦CXN end {b} {} {}⟧</p:cNvCxnSpPr><p:nvPr/></p:nvCxnSpPr><p:spPr><a:xfrm{rot}{}{}><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm><a:prstGeom prst="{prst}"><a:avLst>{ajuste}</a:avLst></a:prstGeom>{ln}</p:spPr></p:cxnSp>"#,
        p0[0], p0[1], p1[0], p1[1],
        flip(fh, "flipH"), flip(fv, "flipV"),
        emu(centro[0] - w / 2.0), emu(centro[1] - h / 2.0), emu(w), emu(h),
    ))
}

/// Troca as marcas de `conector_reto` pelo `a:stCxn`/`a:endCxn`, com o ponto de ligação do lado da forma mais
/// perto da ponta. Forma que não foi ao arquivo ou de pontos desconhecidos: a ponta fica solta.
/// `conectores`: onde começa cada `p:cxnSp` em `arvore` (só ali se procura a marca: um texto com "⟦CXN" fica como está).
fn ligar_conectores(arvore: &mut String, conectores: &[usize], formas: &std::collections::HashMap<u64, (usize, &Elemento)>) {
    for &inicio in conectores.iter().rev() {
        let Some(limite) = arvore[inicio..].find("</p:cNvCxnSpPr>").map(|f| f + inicio) else { continue };
        let trecho = &arvore[inicio..limite];
        let mut novo = String::new();
        for marca in trecho.split('⟦').skip(1) {
            let c: Vec<&str> = marca.trim_end_matches(|ch| ch != '⟧').trim_end_matches('⟧').split(' ').collect();
            let alvo = c.get(2).and_then(|t| t.parse::<u64>().ok()).and_then(|a| formas.get(&a));
            let ponto = (c.get(3).and_then(|t| t.parse::<f32>().ok()), c.get(4).and_then(|t| t.parse::<f32>().ok()));
            if let (Some(&(sid, f)), (Some(x), Some(y))) = (alvo, ponto) {
                if let Some(idx) = ponto_de_ligacao(f, x, y) {
                    let _ = write!(novo, r#"<a:{}Cxn id="{sid}" idx="{idx}"/>"#, c[1]);
                }
            }
        }
        let Some(i) = trecho.find('⟦').map(|i| i + inicio) else { continue };
        arvore.replace_range(i..limite, &novo);
    }
}

/// O `idx` do ponto de ligação da forma no lado mais perto de (x, y): cima, esquerda, baixo, direita.
/// shortcut: só as formas cujos pontos do PowerPoint conhecemos (retângulos, losango, elipse); as outras ficam soltas.
fn ponto_de_ligacao(f: &Elemento, x: f32, y: f32) -> Option<usize> {
    let passo = match geometria(f.tipo)? {
        "rect" | "roundRect" | "diamond" | "flowChartDocument" | "plaque" => 1,
        "ellipse" => 2,
        _ => return None,
    };
    let (x0, x1) = (f.x.min(f.x + f.largura), f.x.max(f.x + f.largura));
    let (y0, y1) = (f.y.min(f.y + f.altura), f.y.max(f.y + f.altura));
    let lados = [(y - y0).abs(), (x - x0).abs(), (y - y1).abs(), (x - x1).abs()];
    let lado = (0..4).min_by(|&i, &j| lados[i].total_cmp(&lados[j]))?;
    Some(lado * passo)
}

/// Uma foto (`p:pic`) ligada à mídia `rid`.
fn foto(e: &Elemento, id: usize, rid: &str) -> String {
    format!(
        r#"<p:pic><p:nvPicPr><p:cNvPr id="{id}" name="Imagem {id}" descr="{}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="{rid}"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>"#,
        esc(&e.texto_alternativo),
        xfrm(e, "a")
    )
}

/// O quadro que segura uma tabela ou um gráfico (`p:graphicFrame`).
fn quadro_grafico(e: &Elemento, id: usize, nome: &str, uri: &str, dentro: &str) -> String {
    let x = xfrm(e, "p");
    format!(r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="{id}" name="{nome} {id}"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>{x}<a:graphic><a:graphicData uri="{uri}">{dentro}</a:graphicData></a:graphic></p:graphicFrame>"#)
}

/// Uma tabela: a grade, com a 1ª linha em negrito no fundo do cabeçalho (como o slide desenha).
fn tabela(e: &Elemento, id: usize) -> String {
    let g = featherslide_core::dados::ler_tabela(e);
    let (linhas, colunas) = (g.len().max(1), g.first().map_or(1, Vec::len).max(1));
    let alturas = featherslide_core::dados::fracoes_linhas(e);
    let est = &e.estilo;
    let cabecalho = hex(&e.preenchimento).unwrap_or_else(|| "E8F0FE".into());
    let borda = if e.espessura <= 0.0 { None } else { Some(hex(&e.contorno).unwrap_or_else(|| "BDC1C6".into())) };
    let algn = match est.alinhamento {
        Alinhamento::Centro => "ctr",
        Alinhamento::Direita => "r",
        _ => "l",
    };
    let [faixas, primeira_coluna, totais] = featherslide_core::dados::opcoes_tabela(e);
    let cabecalho_escuro = featherslide_core::dados::cor_escura(&format!("#{cabecalho}"));
    let faixa = if e.preenchimento.is_empty() { "F8F9FA".to_string() } else {
        // A mesma conta do slide: a cor do cabeçalho 85% clareada com branco.
        let c = |i: usize| u8::from_str_radix(&cabecalho[2 * i..2 * i + 2], 16).unwrap_or(255) as f32;
        format!("{:02X}{:02X}{:02X}", (c(0) + (255.0 - c(0)) * 0.85).round() as u8, (c(1) + (255.0 - c(1)) * 0.85).round() as u8, (c(2) + (255.0 - c(2)) * 0.85).round() as u8)
    };
    let cor_de = |destaque: bool| {
        let c = if destaque && cabecalho_escuro { Some("FFFFFF".to_string()) } else { hex(&est.cor) };
        c.map_or(String::new(), |c| format!(r#"<a:solidFill><a:srgbClr val="{c}"/></a:solidFill>"#))
    };
    let n = g.len();
    let mut t = format!(r#"<a:tbl><a:tblPr firstRow="1"{}{}{}/><a:tblGrid>"#, if faixas { r#" bandRow="1""# } else { "" }, if primeira_coluna { r#" firstCol="1""# } else { "" }, if totais { r#" lastRow="1""# } else { "" });
    for f in featherslide_core::dados::fracoes_colunas(e, colunas) {
        let _ = write!(t, r#"<a:gridCol w="{}"/>"#, (f * emu(e.largura.abs()) as f32).round() as i64);
    }
    t.push_str("</a:tblGrid>");
    for (r, linha) in g.iter().enumerate() {
        let alt = (alturas.get(r).copied().unwrap_or(1.0 / linhas as f32) * emu(e.altura.abs()) as f32).round() as i64;
        let _ = write!(t, r#"<a:tr h="{alt}">"#);
        let destaque = r == 0 || (totais && r + 1 == n && n > 1);
        for (c, celula) in linha.iter().enumerate() {
            let cor = cor_de(destaque);
            let negrito = if est.negrito || destaque || (primeira_coluna && c == 0) { r#" b="1""# } else { "" };
            let fonte = if est.fonte.is_empty() { String::new() } else { format!(r#"<a:latin typeface="{}"/>"#, esc(&est.fonte)) };
            let rpr = format!(r#" lang="pt-BR" sz="{}"{negrito}"#, (est.tamanho * 100.0).round().clamp(100.0, 400_000.0) as i64);
            // Mesclagem como o PowerPoint: a dona leva gridSpan/rowSpan, as cobertas hMerge/vMerge.
            let (dr, dc) = featherslide_core::dados::dona(&g, r, c);
            let (rs, cs) = featherslide_core::dados::extensao(&g, r, c);
            let mut vao = String::new();
            if (dr, dc) == (r, c) {
                if cs > 1 { let _ = write!(vao, r#" gridSpan="{cs}""#); }
                if rs > 1 { let _ = write!(vao, r#" rowSpan="{rs}""#); }
            } else {
                if c > dc { vao.push_str(r#" hMerge="1""#); }
                if r > dr { vao.push_str(r#" vMerge="1""#); }
            }
            let celula = if featherslide_core::dados::coberta(celula) { "" } else { celula.as_str() };
            let _ = write!(t, "<a:tc{vao}><a:txBody><a:bodyPr/><a:lstStyle/>");
            for p in celula.split('\n') {
                let _ = write!(t, r#"<a:p><a:pPr algn="{algn}"/>"#);
                if !p.is_empty() {
                    let _ = write!(t, r#"<a:r><a:rPr{rpr}>{cor}{fonte}</a:rPr><a:t>{}</a:t></a:r>"#, esc(p));
                }
                t.push_str("</a:p>");
            }
            t.push_str(r#"</a:txBody><a:tcPr anchor="ctr">"#);
            let fundo = if destaque { cabecalho.clone() } else if faixas && r % 2 == 0 { faixa.clone() } else { "FFFFFF".into() };
            let linha_borda = |lado: &str| match &borda {
                Some(c) => format!(r#"<a:{lado} w="{}"><a:solidFill><a:srgbClr val="{c}"/></a:solidFill></a:{lado}>"#, emu(e.espessura)),
                None => format!(r#"<a:{lado}><a:noFill/></a:{lado}>"#),
            };
            for lado in ["lnL", "lnR", "lnT", "lnB"] {
                t.push_str(&linha_borda(lado));
            }
            let _ = write!(t, r#"<a:solidFill><a:srgbClr val="{fundo}"/></a:solidFill></a:tcPr></a:tc>"#);
        }
        t.push_str("</a:tr>");
    }
    t.push_str("</a:tbl>");
    quadro_grafico(e, id, "Tabela", "http://schemas.openxmlformats.org/drawingml/2006/table", &t)
}

const CORES_SERIES: [&str; 6] = ["1A73E8", "34A853", "FBBC04", "EA4335", "8E24AA", "00ACC1"];

/// O XML do gráfico (`c:chartSpace`): tipo, título e as séries com os valores guardados.
fn grafico_xml(e: &Elemento) -> String {
    let g = featherslide_core::dados::ler_grafico(e);
    let cats: Vec<&str> = g.grade.iter().skip(1).filter_map(|l| l.first().map(String::as_str)).collect();
    let nomes: Vec<&str> = g.grade.first().map_or(Vec::new(), |l| l.iter().skip(1).map(String::as_str).collect());
    let valor = |c: usize, s: usize| g.grade.get(c + 1).and_then(|l| l.get(s + 1)).map_or(0.0, |v| f64::from(featherslide_core::dados::numero(v)));
    let pizza = g.tipo == "pizza" || g.tipo == "rosca";
    let (base, modo) = featherslide_core::dados::modo_do_tipo(&g.tipo);
    let agrupar = match modo {
        featherslide_core::dados::Empilhar::Nao => "standard",
        featherslide_core::dados::Empilhar::Sim => "stacked",
        featherslide_core::dados::Empilhar::Cem => "percentStacked",
    };
    let dispersao = base == "dispersao";
    // A cor do arquivo (veio do .pptx) ou a da paleta; sem o `#`, como pede o `srgbClr`.
    let cor_de = |i: usize| g.cores.get(i).filter(|c| !c.is_empty()).map_or_else(|| CORES_SERIES[i % CORES_SERIES.len()].to_string(), |c| c.trim_start_matches('#').to_string());
    let mut series = String::new();
    for (s, nome) in nomes.iter().enumerate() {
        let cor = cor_de(s);
        let _ = write!(series, r#"<c:ser><c:idx val="{s}"/><c:order val="{s}"/><c:tx><c:v>{}</c:v></c:tx>"#, esc(nome));
        if pizza {
            for (c, _) in cats.iter().enumerate() {
                let cor = cor_de(c);
                let _ = write!(series, r#"<c:dPt><c:idx val="{c}"/><c:bubble3D val="0"/><c:spPr><a:solidFill><a:srgbClr val="{cor}"/></a:solidFill></c:spPr></c:dPt>"#);
            }
        } else if dispersao {
            let _ = write!(series, r#"<c:spPr><a:ln w="19050"><a:noFill/></a:ln></c:spPr><c:marker><c:symbol val="circle"/><c:size val="7"/><c:spPr><a:solidFill><a:srgbClr val="{cor}"/></a:solidFill></c:spPr></c:marker>"#);
        } else if base == "radar" {
            let _ = write!(series, r#"<c:spPr><a:solidFill><a:srgbClr val="{cor}"><a:alpha val="35000"/></a:srgbClr></a:solidFill><a:ln w="19050"><a:solidFill><a:srgbClr val="{cor}"/></a:solidFill></a:ln></c:spPr>"#);
        } else if base == "area" {
            let _ = write!(series, r#"<c:spPr><a:solidFill><a:srgbClr val="{cor}"><a:alpha val="60000"/></a:srgbClr></a:solidFill><a:ln w="19050"><a:solidFill><a:srgbClr val="{cor}"/></a:solidFill></a:ln></c:spPr>"#);
        } else if g.tipo == "linhas" {
            let _ = write!(series, r#"<c:spPr><a:ln w="28575"><a:solidFill><a:srgbClr val="{cor}"/></a:solidFill></a:ln></c:spPr><c:marker><c:symbol val="circle"/></c:marker>"#);
        } else {
            let _ = write!(series, r#"<c:spPr><a:solidFill><a:srgbClr val="{cor}"/></a:solidFill></c:spPr><c:invertIfNegative val="0"/>"#);
            // Uma cor por barra (série única): cada ponto com a sua, como na pizza.
            if featherslide_core::dados::cor_por_barra(&g) {
                for (c, _) in cats.iter().enumerate() {
                    let cor = cor_de(c);
                    let _ = write!(series, r#"<c:dPt><c:idx val="{c}"/><c:invertIfNegative val="0"/><c:bubble3D val="0"/><c:spPr><a:solidFill><a:srgbClr val="{cor}"/></a:solidFill></c:spPr></c:dPt>"#);
                }
            }
        }
        valores_da_serie(&mut series, &cats, dispersao, |c| valor(c, s));
        if g.tipo == "linhas" || dispersao {
            series.push_str(r#"<c:smooth val="0"/>"#);
        }
        series.push_str("</c:ser>");
        if pizza {
            break;
        }
    }
    let eixos = r#"<c:axId val="1"/><c:axId val="2"/>"#;
    let corpo = match g.tipo.as_str() {
        "pizza" => format!(r#"<c:pieChart><c:varyColors val="1"/>{series}<c:firstSliceAng val="0"/></c:pieChart>"#),
        "rosca" => format!(r#"<c:doughnutChart><c:varyColors val="1"/>{series}<c:firstSliceAng val="0"/><c:holeSize val="55"/></c:doughnutChart>"#),
        _ if base == "area" => format!(r#"<c:areaChart><c:grouping val="{agrupar}"/><c:varyColors val="0"/>{series}{eixos}</c:areaChart>"#),
        "linhas" => format!(r#"<c:lineChart><c:grouping val="standard"/><c:varyColors val="0"/>{series}<c:marker val="1"/>{eixos}</c:lineChart>"#),
        "dispersao" => format!(r#"<c:scatterChart><c:scatterStyle val="lineMarker"/><c:varyColors val="0"/>{series}{eixos}</c:scatterChart>"#),
        "radar" => format!(r#"<c:radarChart><c:radarStyle val="filled"/><c:varyColors val="0"/>{series}{eixos}</c:radarChart>"#),
        _ => {
            let (agrupar, sobrepor) = if agrupar == "standard" { ("clustered", "") } else { (agrupar, r#"<c:overlap val="100"/>"#) };
            format!(r#"<c:barChart><c:barDir val="{}"/><c:grouping val="{agrupar}"/><c:varyColors val="0"/>{series}<c:gapWidth val="80"/>{sobrepor}{eixos}</c:barChart>"#, if base == "barras" { "bar" } else { "col" })
        }
    };
    let eixos_xml = eixos_do_grafico(pizza, dispersao, base == "barras", agrupar == "percentStacked");
    let titulo = if g.titulo.trim().is_empty() {
        r#"<c:autoTitleDeleted val="1"/>"#.to_string()
    } else {
        format!(r#"<c:title><c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="pt-BR" sz="1500" b="1"/><a:t>{}</a:t></a:r></a:p></c:rich></c:tx><c:overlay val="0"/></c:title><c:autoTitleDeleted val="0"/>"#, esc(&g.titulo))
    };
    let legenda = if pizza || nomes.len() > 1 { r#"<c:legend><c:legendPos val="b"/><c:overlay val="0"/></c:legend>"# } else { "" };
    let fundo = hex(&e.preenchimento).unwrap_or_else(|| "FFFFFF".into());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><c:roundedCorners val="0"/><c:chart>{titulo}<c:plotArea><c:layout/>{corpo}{eixos_xml}</c:plotArea>{legenda}<c:plotVisOnly val="1"/></c:chart><c:spPr><a:solidFill><a:srgbClr val="{fundo}"/></a:solidFill></c:spPr></c:chartSpace>"#
    )
}

/// As categorias (ou os x, na dispersão) e os valores de uma série.
fn valores_da_serie(series: &mut String, cats: &[&str], dispersao: bool, valor: impl Fn(usize) -> f64) {
    // Na dispersão a 1ª coluna é o x (números); nos outros, o nome da categoria.
    let (tag_cat, tag_val) = if dispersao { ("c:xVal", "c:yVal") } else { ("c:cat", "c:val") };
    if dispersao {
        let _ = write!(series, r#"<c:xVal><c:numLit><c:formatCode>General</c:formatCode><c:ptCount val="{}"/>"#, cats.len());
        for (c, nome) in cats.iter().enumerate() {
            let _ = write!(series, r#"<c:pt idx="{c}"><c:v>{}</c:v></c:pt>"#, featherslide_core::dados::numero(nome));
        }
        series.push_str("</c:numLit></c:xVal>");
    } else {
        let _ = write!(series, r#"<{tag_cat}><c:strLit><c:ptCount val="{}"/>"#, cats.len());
        for (c, nome) in cats.iter().enumerate() {
            let _ = write!(series, r#"<c:pt idx="{c}"><c:v>{}</c:v></c:pt>"#, esc(nome));
        }
        let _ = write!(series, "</c:strLit></{tag_cat}>");
    }
    let _ = write!(series, r#"<{tag_val}><c:numLit><c:formatCode>General</c:formatCode><c:ptCount val="{}"/>"#, cats.len());
    for c in 0..cats.len() {
        let _ = write!(series, r#"<c:pt idx="{c}"><c:v>{}</c:v></c:pt>"#, valor(c));
    }
    let _ = write!(series, "</c:numLit></{tag_val}>");
}

/// Os eixos do gráfico (nenhum na pizza; dois de valor na dispersão; categoria e valor nos outros).
fn eixos_do_grafico(pizza: bool, dispersao: bool, barras: bool, cem: bool) -> String {
    if pizza {
        String::new()
    } else if dispersao {
        let eixo = |id: u32, cruza: u32, pos: &str| format!(r#"<c:valAx><c:axId val="{id}"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="{pos}"/><c:majorGridlines><c:spPr><a:ln w="6350"><a:solidFill><a:srgbClr val="E0E3E7"/></a:solidFill></a:ln></c:spPr></c:majorGridlines><c:numFmt formatCode="General" sourceLinked="0"/><c:tickLblPos val="nextTo"/><c:crossAx val="{cruza}"/><c:crosses val="autoZero"/><c:crossBetween val="midCat"/></c:valAx>"#);
        format!("{}{}", eixo(1, 2, "b"), eixo(2, 1, "l"))
    } else {
        let (pos_cat, pos_val) = if barras { ("l", "b") } else { ("b", "l") };
        // No 100 % empilhado o eixo vai de 0 a 1: com "0%" aparece 0 % … 100 %, como no slide.
        let formato = if cem { "0%" } else { "General" };
        format!(r#"<c:catAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="{pos_cat}"/><c:numFmt formatCode="General" sourceLinked="0"/><c:tickLblPos val="nextTo"/><c:crossAx val="2"/><c:crosses val="autoZero"/><c:auto val="1"/><c:lblAlgn val="ctr"/><c:lblOffset val="100"/></c:catAx><c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="{pos_val}"/><c:majorGridlines><c:spPr><a:ln w="6350"><a:solidFill><a:srgbClr val="E0E3E7"/></a:solidFill></a:ln></c:spPr></c:majorGridlines><c:numFmt formatCode="{formato}" sourceLinked="0"/><c:tickLblPos val="nextTo"/><c:crossAx val="1"/><c:crosses val="autoZero"/><c:crossBetween val="between"/></c:valAx>"#)
    }
}

fn rels(itens: &[(String, &str, String)]) -> String {
    let mut s = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
    for (id, tipo, alvo) in itens {
        let modo = if *tipo == R_LINK { r#" TargetMode="External""# } else { "" };
        let _ = write!(s, r#"<Relationship Id="{id}" Type="{tipo}" Target="{}"{modo}/>"#, esc(alvo));
    }
    s.push_str("</Relationships>");
    s
}

/// A mídia de um slide: (nome no pacote, bytes).
type Midia = Vec<(String, Vec<u8>)>;

/// Os gráficos gravados: (número do gráfico no pacote, XML).
type Graficos = Vec<(usize, String)>;

/// Põe a foto na mídia do pacote e a ligação no slide; devolve o `rId`.
fn guardar_foto(mime: &str, bytes: Vec<u8>, n: usize, ligacoes: &mut Vec<(String, &'static str, String)>, midia: &mut Midia) -> String {
    let ext = match mime {
        "image/jpeg" => "jpeg",
        "image/gif" => "gif",
        "image/bmp" => "bmp",
        "image/svg+xml" => "svg",
        "image/webp" => "webp",
        _ => "png",
    };
    let nome = format!("imagem{}_{}.{ext}", n, midia.len() + 1);
    let rid = format!("rId{}", ligacoes.len() + 1);
    ligacoes.push((rid.clone(), R_IMAGEM, format!("../media/{nome}")));
    midia.push((nome, bytes));
    rid
}

/// O XML de um slide, as ligações dele e as fotos que ele leva.
fn slide(sl: &Slide, n: usize, total: usize, midia: &mut Midia, graficos: &mut Graficos, de_fora: &mut usize) -> (String, String) {
    let mut ligacoes: Vec<(String, &str, String)> = vec![("rId1".into(), R_LAYOUT, "../slideLayouts/slideLayout1.xml".into())];
    let mut arvore = String::new();
    let mut id = 2;
    let mut animados = Vec::new();
    let visiveis: Vec<&Elemento> = sl.elementos.iter().filter(|e| !e.oculto).collect();
    let escalas = featherslide_core::quadro::escalas_dos_textos(&visiveis, &featherslide_core::quadro::Dicas::default(), false);
    let (mut formas, mut conectores) = (std::collections::HashMap::new(), Vec::new());
    for (e, escala) in visiveis.into_iter().zip(escalas) {
        id += 1;
        let inicio = arvore.len();
        elemento(e, escala, id, n, &mut ligacoes, &mut arvore, midia, graficos, de_fora);
        if arvore.len() > inicio {
            formas.insert(e.id, (id, e));
            if arvore[inicio..].starts_with("<p:cxnSp>") {
                conectores.push(inicio);
            }
        }
        if arvore.len() > inicio && e.papel != featherslide_core::modelo::Papel::Fundo {
            animados.push((id, e));
        }
        // Hiperlink ou gatilho (clicar leva ao slide): o `a:hlinkClick` dentro do `p:cNvPr` da forma.
        let clique = if (1..=total).contains(&(e.destino as usize)) {
            Some((R_SLIDE, format!("slide{}.xml", e.destino), r#" action="ppaction://hlinksldjump""#))
        } else if let Some(u) = featherslide_core::links::endereco_valido(&e.link).ok().filter(|u| *u == e.link) {
            // O mesmo filtro de abrir o link: um `javascript:` vindo de um .fsdz recebido não passa adiante.
            Some((R_LINK, u, ""))
        } else {
            None
        };
        if let Some((tipo, alvo, acao)) = clique {
            let rid = format!("rId{}", ligacoes.len() + 1);
            if let Some(p) = arvore[inicio..].find("<p:cNvPr ").map(|p| p + inicio) {
                if let Some(fim) = arvore[p..].find("/>").map(|f| f + p) {
                    arvore.replace_range(fim..fim + 2, &format!(r#"><a:hlinkClick r:id="{rid}"{acao}/></p:cNvPr>"#));
                    ligacoes.push((rid, tipo, alvo));
                }
            }
        }
    }
    ligar_conectores(&mut arvore, &conectores, &formas);
    let foto_de_fundo = de_data_url(&sl.fundo_config.imagem).filter(|_| sl.fundo_config.tipo == "imagem");
    let fundo = match foto_de_fundo {
        Some((mime, bytes)) => {
            let rid = guardar_foto(&mime, bytes, n, &mut ligacoes, midia);
            format!(r#"<p:bg><p:bgPr><a:blipFill><a:blip r:embed="{rid}"/><a:stretch><a:fillRect/></a:stretch></a:blipFill><a:effectLst/></p:bgPr></p:bg>"#)
        }
        None => hex(&sl.fundo).map_or(String::new(), |c| format!(r#"<p:bg><p:bgPr><a:solidFill><a:srgbClr val="{c}"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>"#)),
    };
    let oculto = if sl.oculto { r#" show="0""# } else { "" };
    animados.sort_by_key(|(_, e)| e.animacao.ordem);
    let transicao = super::transicao::gravar(&sl.transicao) + &super::animacao::gravar(&animados);
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sld {NS}{oculto}><p:cSld>{fundo}<p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>{arvore}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>{transicao}</p:sld>"#
    );
    if !sl.notas.trim().is_empty() {
        ligacoes.push((format!("rId{}", ligacoes.len() + 1), R_NOTAS, format!("../notesSlides/notesSlide{n}.xml")));
    }
    if !sl.comentarios.is_empty() {
        ligacoes.push((format!("rId{}", ligacoes.len() + 1), R_COMENTARIOS, format!("../comments/comment{n}.xml")));
    }
    (xml, rels(&ligacoes))
}

/// O XML de um elemento do slide, com as ligações (mídia, gráfico) que ele pede.
#[allow(clippy::too_many_arguments)]
fn elemento(e: &Elemento, escala: f32, id: usize, n: usize, ligacoes: &mut Vec<(String, &'static str, String)>, arvore: &mut String, midia: &mut Midia, graficos: &mut Graficos, de_fora: &mut usize) {
    if e.tipo == Tipo::Imagem {
        match de_data_url(&e.imagem) {
            Some((mime, bytes)) => {
                let rid = guardar_foto(&mime, bytes, n, ligacoes, midia);
                arvore.push_str(&foto(e, id, &rid));
            }
            None => *de_fora += 1,
        }
        return;
    }
    match e.tipo {
        Tipo::Tabela => arvore.push_str(&tabela(e, id)),
        Tipo::Grafico => {
            let k = graficos.len() + 1;
            let rid = format!("rId{}", ligacoes.len() + 1);
            ligacoes.push((rid.clone(), R_GRAFICO, format!("../charts/chart{k}.xml")));
            graficos.push((k, grafico_xml(e)));
            let dentro = format!(r#"<c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="{rid}"/>"#);
            arvore.push_str(&quadro_grafico(e, id, "Gráfico", "http://schemas.openxmlformats.org/drawingml/2006/chart", &dentro));
        }
        Tipo::Caminho => match caminho(e, id) {
            Some(x) => arvore.push_str(&x),
            None => *de_fora += 1,
        },
        _ => match geometria(e.tipo) {
            Some(g) => arvore.push_str(&forma(e, id, g, escala)),
            None => *de_fora += 1,
        },
    }
}

/// As anotações de um slide.
fn notas(texto: &str, n: usize) -> (String, String) {
    let paragrafos: String = texto.split('\n').map(|p| if p.is_empty() { "<a:p/>".to_string() } else { format!("<a:p><a:r><a:rPr lang=\"pt-BR\"/><a:t>{}</a:t></a:r></a:p>", esc(p)) }).collect();
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:notes {NS}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id="2" name="Imagem do slide"/><p:cNvSpPr><a:spLocks noGrp="1" noRot="1" noChangeAspect="1"/></p:cNvSpPr><p:nvPr><p:ph type="sldImg"/></p:nvPr></p:nvSpPr><p:spPr/></p:sp><p:sp><p:nvSpPr><p:cNvPr id="3" name="Anotações"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/>{paragrafos}</p:txBody></p:sp></p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:notes>"#
    );
    let r = rels(&[("rId1".into(), R_MESTRE_NOTAS, "../notesMasters/notesMaster1.xml".into()), ("rId2".into(), R_SLIDE, format!("../slides/slide{n}.xml"))]);
    (xml, r)
}

const TEMA: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="FeatherSlide"><a:themeElements><a:clrScheme name="FeatherSlide"><a:dk1><a:srgbClr val="202124"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="44546A"/></a:dk2><a:lt2><a:srgbClr val="E7E6E6"/></a:lt2><a:accent1><a:srgbClr val="1A73E8"/></a:accent1><a:accent2><a:srgbClr val="EA4335"/></a:accent2><a:accent3><a:srgbClr val="FBBC04"/></a:accent3><a:accent4><a:srgbClr val="34A853"/></a:accent4><a:accent5><a:srgbClr val="FF6D01"/></a:accent5><a:accent6><a:srgbClr val="46BDC6"/></a:accent6><a:hlink><a:srgbClr val="1A73E8"/></a:hlink><a:folHlink><a:srgbClr val="681DA8"/></a:folHlink></a:clrScheme><a:fontScheme name="FeatherSlide"><a:majorFont><a:latin typeface="Liberation Sans"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="Liberation Sans"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme><a:fmtScheme name="FeatherSlide"><a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:fillStyleLst><a:lnStyleLst><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="19050"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="28575"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln></a:lnStyleLst><a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst><a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#;

const GRUPO_VAZIO: &str = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>"#;
const MAPA_CORES: &str = r#"<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>"#;

/// Os comentários de um slide (`p:cmLst`); `autores` = (nome, último `idx`), que cresce com quem aparece.
fn comentarios_xml(comentarios: &[featherslide_core::modelo::Comentario], autores: &mut Vec<(String, usize)>) -> String {
    let mut xml = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:cmLst {NS}>"#);
    for (j, c) in comentarios.iter().enumerate() {
        let a = autores.iter().position(|(nome, _)| *nome == c.autor).unwrap_or_else(|| {
            autores.push((c.autor.clone(), 0));
            autores.len() - 1
        });
        autores[a].1 += 1;
        let dt = match c.data.len() {
            10 => format!(r#" dt="{}T00:00:00.000""#, esc(&c.data)),
            19 => format!(r#" dt="{}.000""#, esc(&c.data)),
            _ => String::new(),
        };
        let _ = write!(xml, r#"<p:cm authorId="{a}"{dt} idx="{}"><p:pos x="10" y="{}"/><p:text>{}</p:text></p:cm>"#, autores[a].1, 10 + 100 * j, esc(&c.texto));
    }
    xml.push_str("</p:cmLst>");
    xml
}

/// A lista de autores dos comentários (`p:cmAuthorLst`).
fn autores_xml(autores: &[(String, usize)]) -> String {
    let mut xml = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:cmAuthorLst {NS}>"#);
    for (i, (nome, ultimo)) in autores.iter().enumerate() {
        let iniciais: String = nome.split_whitespace().filter_map(|p| p.chars().next()).take(3).collect();
        let _ = write!(xml, r#"<p:cmAuthor id="{i}" name="{}" initials="{}" lastIdx="{ultimo}" clrIdx="{}"/>"#, esc(nome), esc(&iniciais), i % 8);
    }
    xml.push_str("</p:cmAuthorLst>");
    xml
}

/// Grava a apresentação como `.pptx` em memória.
/// `hoje`: a data local do rodapé ("" = a data em UTC).
pub fn gravar(ap: &Apresentacao, hoje: &str) -> Result<Gravado, String> {
    let (w, h) = ap.tamanho();
    let mut partes: Vec<(String, Vec<u8>)> = Vec::new();
    let mut midia: Midia = Vec::new();
    let mut graficos: Graficos = Vec::new();
    let mut de_fora = 0;
    let mut tipos = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/><Default Extension="bmp" ContentType="image/bmp"/><Default Extension="svg" ContentType="image/svg+xml"/><Default Extension="webp" ContentType="image/webp"/><Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/><Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/><Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/><Override PartName="/ppt/theme/theme2.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/><Override PartName="/ppt/notesMasters/notesMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.notesMaster+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>"#);
    let mut lista_slides = String::new();
    // Comentários no formato antigo (`p:cm`), que o LibreOffice também lê: autor = posição em `autores`,
    // `idx` único por autor. O "resolvido" não existe nesse formato e fica de fora.
    let mut autores: Vec<(String, usize)> = Vec::new();
    let mut rels_pres: Vec<(String, &str, String)> = vec![("rId1".into(), R_MESTRE, "slideMasters/slideMaster1.xml".into()), ("rId2".into(), R_TEMA, "theme/theme1.xml".into()), ("rId3".into(), R_MESTRE_NOTAS, "notesMasters/notesMaster1.xml".into())];
    for (i, sl) in ap.slides.iter().enumerate() {
        let k = i + 1;
        // O rodapé (data, número, texto) vai como caixas de texto comuns em cada slide.
        let mut rodape = featherslide_core::rodape::elementos(ap, i, hoje);
        // A data "de hoje" (sem data fixa) vai como campo: marca a caixa gerada (ela nunca é guardada).
        for e in rodape.iter_mut().filter(|e| e.id == featherslide_core::rodape::PRIMEIRO_ID && ap.rodape.data_fixa.trim().is_empty()) {
            e.dados = DATA_DE_HOJE.into();
        }
        // As formas do mestre não se animam na nossa apresentação; sem a animação, cada slide do .pptx também não.
        // shortcut: o slide mestre vai como formas comuns em cada slide (atrás das dele), não no slideMaster1; gravar lá quando o .pptx tiver mais de um mestre.
        let mestre = ap.mestre.as_ref().filter(|_| !sl.ocultar_mestre).map_or(&[][..], |m| &m.elementos[..]);
        let com_rodape;
        let sl = if rodape.is_empty() && mestre.is_empty() {
            sl
        } else {
            com_rodape = Slide { elementos: mestre.iter().map(|e| Elemento { animacao: Default::default(), ..e.clone() }).chain(sl.elementos.iter().cloned()).chain(rodape).collect(), ..sl.clone() };
            &com_rodape
        };
        let (xml, r) = slide(sl, k, ap.slides.len(), &mut midia, &mut graficos, &mut de_fora);
        partes.push((format!("ppt/slides/slide{k}.xml"), xml.into_bytes()));
        partes.push((format!("ppt/slides/_rels/slide{k}.xml.rels"), r.into_bytes()));
        let _ = write!(tipos, r#"<Override PartName="/ppt/slides/slide{k}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>"#);
        if !sl.notas.trim().is_empty() {
            let (xml, r) = notas(&sl.notas, k);
            partes.push((format!("ppt/notesSlides/notesSlide{k}.xml"), xml.into_bytes()));
            partes.push((format!("ppt/notesSlides/_rels/notesSlide{k}.xml.rels"), r.into_bytes()));
            let _ = write!(tipos, r#"<Override PartName="/ppt/notesSlides/notesSlide{k}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml"/>"#);
        }
        if !sl.comentarios.is_empty() {
            let xml = comentarios_xml(&sl.comentarios, &mut autores);
            partes.push((format!("ppt/comments/comment{k}.xml"), xml.into_bytes()));
            let _ = write!(tipos, r#"<Override PartName="/ppt/comments/comment{k}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.comments+xml"/>"#);
        }
        let rid = format!("rId{}", rels_pres.len() + 1);
        let _ = write!(lista_slides, r#"<p:sldId id="{}" r:id="{rid}"/>"#, 256 + i);
        rels_pres.push((rid, R_SLIDE, format!("slides/slide{k}.xml")));
    }
    for (k, _) in &graficos {
        let _ = write!(tipos, r#"<Override PartName="/ppt/charts/chart{k}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawingml.chart+xml"/>"#);
    }
    if !autores.is_empty() {
        partes.push(("ppt/commentAuthors.xml".into(), autores_xml(&autores).into_bytes()));
        let _ = write!(tipos, r#"<Override PartName="/ppt/commentAuthors.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.commentAuthors+xml"/>"#);
        let rid = format!("rId{}", rels_pres.len() + 1);
        rels_pres.push((rid, "http://schemas.openxmlformats.org/officeDocument/2006/relationships/commentAuthors", "commentAuthors.xml".into()));
    }
    // As fontes que o documento leva (vieram embutidas no arquivo aberto): sem elas o título sai em Calibri no outro PC.
    let fontes = super::fontes::gravar(&ap.fontes, &mut rels_pres, &mut partes);
    if !fontes.is_empty() {
        tipos.push_str(r#"<Default Extension="fntdata" ContentType="application/x-fontdata"/>"#);
    }
    let embutir = if fontes.is_empty() { "" } else { r#" embedTrueTypeFonts="1""# };
    // O número do 1º slide (o campo do número do rodapé conta a partir dele).
    let primeiro = if ap.rodape.numero && ap.rodape.numero_inicial != 1 { format!(r#" firstSlideNum="{}""#, ap.rodape.numero_inicial) } else { String::new() };
    tipos.push_str("</Types>");
    let (cx, cy) = (emu(w), emu(h));
    let pres = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:presentation {NS} saveSubsetFonts="1"{embutir}{primeiro}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:notesMasterIdLst><p:notesMasterId r:id="rId3"/></p:notesMasterIdLst><p:sldIdLst>{lista_slides}</p:sldIdLst><p:sldSz cx="{cx}" cy="{cy}"/><p:notesSz cx="6858000" cy="9144000"/>{fontes}</p:presentation>"#
    );
    let mestre = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldMaster {NS}><p:cSld><p:bg><p:bgRef idx="1001"><a:schemeClr val="bg1"/></p:bgRef></p:bg><p:spTree>{GRUPO_VAZIO}</p:spTree></p:cSld>{MAPA_CORES}<p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle><a:lvl1pPr><a:defRPr sz="4400"/></a:lvl1pPr></p:titleStyle><p:bodyStyle><a:lvl1pPr><a:defRPr sz="2400"/></a:lvl1pPr></p:bodyStyle><p:otherStyle><a:lvl1pPr><a:defRPr sz="1800"/></a:lvl1pPr></p:otherStyle></p:txStyles></p:sldMaster>"#
    );
    let layout = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldLayout {NS} type="blank" preserve="1"><p:cSld name="Em branco"><p:spTree>{GRUPO_VAZIO}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#);
    let mestre_notas = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:notesMaster {NS}><p:cSld><p:spTree>{GRUPO_VAZIO}</p:spTree></p:cSld>{MAPA_CORES}</p:notesMaster>"#);
    let core = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{}</dc:title><dc:creator>{}</dc:creator></cp:coreProperties>"#,
        esc(&ap.titulo),
        esc(&ap.autor)
    );
    let mut fixas: Vec<(String, Vec<u8>)> = vec![
        ("[Content_Types].xml".into(), tipos.into_bytes()),
        ("_rels/.rels".into(), rels(&[("rId1".into(), "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument", "ppt/presentation.xml".into()), ("rId2".into(), "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties", "docProps/core.xml".into())]).into_bytes()),
        ("docProps/core.xml".into(), core.into_bytes()),
        ("ppt/presentation.xml".into(), pres.into_bytes()),
        ("ppt/_rels/presentation.xml.rels".into(), rels(&rels_pres).into_bytes()),
        ("ppt/slideMasters/slideMaster1.xml".into(), mestre.into_bytes()),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels".into(), rels(&[("rId1".into(), R_LAYOUT, "../slideLayouts/slideLayout1.xml".into()), ("rId2".into(), R_TEMA, "../theme/theme1.xml".into())]).into_bytes()),
        ("ppt/slideLayouts/slideLayout1.xml".into(), layout.into_bytes()),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(), rels(&[("rId1".into(), R_MESTRE, "../slideMasters/slideMaster1.xml".into())]).into_bytes()),
        ("ppt/theme/theme1.xml".into(), TEMA.as_bytes().to_vec()),
        ("ppt/theme/theme2.xml".into(), TEMA.as_bytes().to_vec()),
        ("ppt/notesMasters/notesMaster1.xml".into(), mestre_notas.into_bytes()),
        ("ppt/notesMasters/_rels/notesMaster1.xml.rels".into(), rels(&[("rId1".into(), R_TEMA, "../theme/theme2.xml".into())]).into_bytes()),
    ];
    fixas.append(&mut partes);
    fixas.extend(midia.into_iter().map(|(nome, b)| (format!("ppt/media/{nome}"), b)));
    fixas.extend(graficos.into_iter().map(|(k, xml)| (format!("ppt/charts/chart{k}.xml"), xml.into_bytes())));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opcoes = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (nome, conteudo) in fixas {
        zip.start_file(nome, opcoes).map_err(|e| e.to_string())?;
        zip.write_all(&conteudo).map_err(|e| e.to_string())?;
    }
    let bytes = zip.finish().map_err(|e| e.to_string())?.into_inner();
    Ok(Gravado { bytes, de_fora })
}

/// Grava o `.pptx` em `destino` (troca atômica: um erro no meio não estraga o arquivo que já existia).
pub fn salvar(ap: &Apresentacao, hoje: &str, destino: &std::path::Path) -> Result<Gravado, String> {
    let g = gravar(ap, hoje)?;
    crate::arquivo::gravar_atomico(destino, &g.bytes)?;
    Ok(g)
}
