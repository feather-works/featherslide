//! Arquivos estragados ou maliciosos: abrem com erro ou com o pedaço ruim descartado, sem
//! derrubar o app nem pedir memória sem fim (auditoria de 30/11/2026).

use std::io::{Cursor, Read, Write};

use featherslide_io::{fsdz, odp, pptx};

fn zipar(partes: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (n, b) in partes {
        z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn pptx_com(sldsz: &str, arvore: &str, fontes: &str, extra_rels: &str, extra: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    let pres = format!(r#"<p:presentation xmlns:p="p" xmlns:r="r"><p:sldIdLst><p:sldId id="256" r:id="rId1"/></p:sldIdLst>{sldsz}{fontes}</p:presentation>"#);
    let rels = format!(r#"<Relationships><Relationship Id="rId1" Target="slides/slide1.xml"/>{extra_rels}</Relationships>"#);
    let slide = format!(r#"<p:sld xmlns:p="p" xmlns:a="a"><p:cSld><p:spTree>{arvore}</p:spTree></p:cSld></p:sld>"#);
    let mut v = vec![("ppt/presentation.xml", pres.into_bytes()), ("ppt/_rels/presentation.xml.rels", rels.into_bytes()), ("ppt/slides/slide1.xml", slide.into_bytes())];
    v.extend(extra);
    zipar(&v)
}

#[test]
fn fsdz_com_bytes_trocados_da_erro_sem_derrubar() {
    let caixa = r#"<p:sp><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm></p:spPr><p:txBody><a:p><a:r><a:t>Olá</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let original = fsdz::gravar(&pptx::ler(&pptx_com("", caixa, "", "", vec![])).unwrap()).unwrap();
    let mut z = zip::ZipArchive::new(Cursor::new(&original)).unwrap();
    let mut partes = Vec::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut b = Vec::new();
        f.read_to_end(&mut b).unwrap();
        partes.push((f.name().to_string(), b));
    }
    let k = partes.iter().position(|(n, _)| n == "data/slides.arrow").unwrap();
    // Cada byte trocado, um por vez; antes, o rodapé pedia 77 GB e o processo abortava.
    for i in 0..partes[k].1.len() {
        for v in [0x12, 0xff] {
            let mut p = partes.clone();
            p[k].1[i] = v;
            let refs: Vec<(&str, Vec<u8>)> = p.iter().map(|(n, b)| (n.as_str(), b.clone())).collect();
            let _ = fsdz::ler(&zipar(&refs));
        }
    }
}

#[test]
fn degrade_fora_de_ordem_salva_e_reabre() {
    let sp = r#"<p:sp><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:prstGeom prst="rect"/><a:gradFill><a:gsLst><a:gs pos="100000"><a:srgbClr val="FF0000"/></a:gs><a:gs pos="0"><a:srgbClr val="0000FF"/></a:gs></a:gsLst><a:lin ang="NaN"/></a:gradFill></p:spPr></p:sp>"#;
    let ap = pptx::ler(&pptx_com("", sp, "", "", vec![])).unwrap();
    let g = ap.slides[0].elementos[0].gradiente.as_ref().expect("degradê");
    assert_eq!((g.pontos[0].cor.as_str(), g.angulo), ("#0000ff", 0.0));
    fsdz::ler(&fsdz::gravar(&ap).unwrap()).expect("o .fsdz salvo abre");
}

#[test]
fn fontes_com_o_mesmo_nome_limpo_salvam() {
    let fontes = r#"<p:embeddedFontLst><p:embeddedFont><p:font typeface="Open Sans"/><p:regular r:id="rId8"/></p:embeddedFont><p:embeddedFont><p:font typeface="OpenSans"/><p:regular r:id="rId9"/></p:embeddedFont></p:embeddedFontLst>"#;
    let rels = r#"<Relationship Id="rId8" Target="fonts/a.fntdata"/><Relationship Id="rId9" Target="fonts/b.fntdata"/>"#;
    let ttf = vec![0u8, 1, 0, 0, 9, 9, 9, 9];
    let ap = pptx::ler(&pptx_com("", "", fontes, rels, vec![("ppt/fonts/a.fntdata", ttf.clone()), ("ppt/fonts/b.fntdata", ttf)])).unwrap();
    assert_eq!(ap.fontes.len(), 2);
    let volta = fsdz::ler(&fsdz::gravar(&ap).expect("grava")).unwrap();
    assert_eq!(volta.fontes.len(), 2);
}

#[test]
fn slide_de_tamanho_zero_usa_o_padrao() {
    let sp = r#"<p:sp><p:spPr><a:xfrm><a:off x="100" y="100"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></p:spPr></p:sp>"#;
    let ap = pptx::ler(&pptx_com(r#"<p:sldSz cx="0" cy="6858000"/>"#, sp, "", "", vec![])).unwrap();
    let e = &ap.slides[0].elementos[0];
    assert!(e.x.is_finite() && e.largura.is_finite(), "{} {}", e.x, e.largura);
}

#[test]
fn arco_de_angulo_infinito_nao_trava() {
    let sp = r#"<p:sp><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:custGeom><a:pathLst><a:path w="100" h="100"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:arcTo wR="10" hR="10" stAng="0" swAng="inf"/><a:arcTo wR="10" hR="10" stAng="0" swAng="2160000000000"/><a:close/></a:path></a:pathLst></a:custGeom><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></p:spPr></p:sp>"#;
    let ap = pptx::ler(&pptx_com("", sp, "", "", vec![])).unwrap();
    // O infinito fica de fora; o enorme vira uma volta (4 curvas).
    assert_eq!(ap.slides[0].elementos[0].dados.matches("C ").count(), 4);
}

#[test]
fn tabela_do_odp_com_repeticoes_tem_teto() {
    let celula = r#"<table:table-cell table:number-columns-repeated="64"><text:p>xxxxxxxxxxxxxxxx</text:p></table:table-cell>"#;
    let linha = format!(r#"<table:table-row table:number-rows-repeated="64">{}</table:table-row>"#, celula.repeat(100));
    let content = format!(r#"<office:document-content><office:body><office:presentation><draw:page draw:name="p1"><draw:frame svg:x="1cm" svg:y="1cm" svg:width="5cm" svg:height="5cm"><table:table>{}</table:table></draw:frame></draw:page></office:presentation></office:body></office:document-content>"#, linha.repeat(30));
    let ap = odp::ler(&zipar(&[("content.xml", content.into_bytes())])).unwrap();
    // 1000 linhas × 64 colunas × 17 bytes ≈ 1 MB, não os 200 MB de antes.
    assert!(ap.slides[0].elementos[0].dados.len() < 1_200_000);
}
