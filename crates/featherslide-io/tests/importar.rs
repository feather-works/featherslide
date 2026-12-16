//! Ler `.pptx` e `.odp`: arquivos mínimos montados aqui, com o que os de verdade têm de
//! traiçoeiro — a caixa de título sem posição (herda do layout), a cor do tema passando pelo
//! mapa do mestre, o tamanho da letra vindo dos estilos do mestre, grupos, listas.

use std::io::{Cursor, Write};

use featherslide_core::modelo::{Papel, Proporcao, Tipo};
use featherslide_io::{odp, pptx};
use zip::write::SimpleFileOptions;

fn zip(partes: &[(&str, &str)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (nome, conteudo) in partes {
        z.start_file(*nome, SimpleFileOptions::default()).unwrap();
        z.write_all(conteudo.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;

fn rels(itens: &[(&str, &str)]) -> String {
    let r: String = itens.iter().map(|(id, alvo)| format!(r#"<Relationship Id="{id}" Type="x" Target="{alvo}"/>"#)).collect();
    format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{r}</Relationships>"#)
}

fn pptx_minimo() -> Vec<u8> {
    pptx_minimo_com("")
}

/// O mínimo, com `extra` no `p:spPr` do título do layout (depois do `a:xfrm`).
fn pptx_minimo_com(extra: &str) -> Vec<u8> {
    let pres = format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst><p:sldSz cx="9144000" cy="5143500"/></p:presentation>"#);
    let tema = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:themeElements><a:clrScheme name="x"><a:dk1><a:srgbClr val="111111"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:accent1><a:srgbClr val="FF0000"/></a:accent1></a:clrScheme><a:fontScheme name="f"><a:majorFont><a:latin typeface="Georgia"/></a:majorFont><a:minorFont><a:latin typeface="Verdana"/></a:minorFont></a:fontScheme></a:themeElements></a:theme>"#;
    let mestre = format!(r#"<p:sldMaster {NS}><p:cSld><p:bg><p:bgPr><a:solidFill><a:schemeClr val="accent1"/></a:solidFill></p:bgPr></p:bg><p:spTree/></p:cSld><p:clrMap bg1="lt1" tx1="dk1"/><p:txStyles><p:titleStyle><a:lvl1pPr algn="ctr"><a:defRPr sz="4400" b="1"><a:latin typeface="+mj-lt"/></a:defRPr></a:lvl1pPr></p:titleStyle><p:bodyStyle><a:lvl1pPr><a:buChar char="•"/><a:defRPr sz="2400"/></a:lvl1pPr></p:bodyStyle><p:otherStyle/></p:txStyles></p:sldMaster>"#);
    let layout = format!(r#"<p:sldLayout {NS} type="obj"><p:cSld><p:spTree><p:sp><p:nvSpPr><p:cNvPr id="2" name="t"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="228600"/><a:ext cx="8229600" cy="857250"/></a:xfrm>{extra}</p:spPr></p:sp></p:spTree></p:cSld></p:sldLayout>"#);
    let slide = format!(
        r#"<p:sld {NS}><p:cSld><p:spTree>
<p:sp><p:nvSpPr><p:cNvPr id="2" name="t"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:p><a:r><a:rPr lang="pt-BR"/><a:t>Título herdado</a:t></a:r></a:p></p:txBody></p:sp>
<p:sp><p:nvSpPr><p:cNvPr id="3" name="c"/><p:cNvSpPr/><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="1200000"/><a:ext cx="8229600" cy="3000000"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:p><a:r><a:t>primeiro</a:t></a:r></a:p><a:p><a:r><a:t>segundo</a:t></a:r></a:p></p:txBody></p:sp>
<p:sp><p:nvSpPr><p:cNvPr id="5" name="n"/><p:cNvSpPr/><p:nvPr><p:ph type="sldNum" idx="12"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="8000000" y="100000"/><a:ext cx="600000" cy="300000"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:p><a:fld type="slidenum"><a:t>‹nº›</a:t></a:fld></a:p></p:txBody></p:sp>
<p:grpSp><p:grpSpPr><a:xfrm><a:off x="1000000" y="1000000"/><a:ext cx="2000000" cy="1000000"/><a:chOff x="0" y="0"/><a:chExt cx="4000000" cy="2000000"/></a:xfrm></p:grpSpPr>
<p:sp><p:nvSpPr><p:cNvPr id="4" name="e"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="4000000" cy="2000000"/></a:xfrm><a:prstGeom prst="ellipse"/><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></p:spPr></p:sp>
</p:grpSp>
</p:spTree></p:cSld></p:sld>"#
    );
    zip(&[
        ("ppt/presentation.xml", &pres),
        ("ppt/_rels/presentation.xml.rels", &rels(&[("rId1", "slideMasters/slideMaster1.xml"), ("rId2", "slides/slide1.xml")])),
        ("ppt/slides/slide1.xml", &slide),
        ("ppt/slides/_rels/slide1.xml.rels", &rels(&[("rId1", "../slideLayouts/slideLayout1.xml")])),
        ("ppt/slideLayouts/slideLayout1.xml", &layout),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels", &rels(&[("rId1", "../slideMasters/slideMaster1.xml")])),
        ("ppt/slideMasters/slideMaster1.xml", &mestre),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels", &rels(&[("rId1", "../theme/theme1.xml")])),
        ("ppt/theme/theme1.xml", tema),
    ])
}

#[test]
fn pptx_herda_posicao_cor_fonte_e_lista() {
    let ap = pptx::ler(&pptx_minimo()).unwrap();
    assert_eq!(ap.proporcao, Proporcao::Larga);
    let s = &ap.slides[0];
    assert_eq!(s.fundo, "#ff0000", "fundo do mestre, cor do tema");
    assert_eq!(s.layout, "titulo_conteudo");
    let titulo = s.elementos.iter().find(|e| e.papel == Papel::Titulo).expect("título");
    assert_eq!(titulo.texto, "Título herdado");
    // 457200 EMU = 36 pt no slide de 720 pt; o FeatherSlide tem 960 pt: × 4/3. A margem interna
    // padrão (7,2 pt) também cresce × 4/3 e fica guardada na caixa.
    assert!((titulo.x - 48.0).abs() < 0.1, "x herdado do layout: {}", titulo.x);
    assert!((titulo.margens()[0] - 9.6).abs() < 0.01, "margem: {:?}", titulo.margem);
    assert!((titulo.estilo.tamanho - 44.0 * 4.0 / 3.0).abs() < 0.2, "tamanho do mestre: {}", titulo.estilo.tamanho);
    assert!(titulo.estilo.negrito);
    assert_eq!(titulo.estilo.fonte, "Georgia", "+mj-lt vira a fonte do tema");
    assert_eq!(titulo.estilo.cor, "#111111", "tx1 → dk1");
    let corpo = s.elementos.iter().find(|e| e.papel == Papel::Corpo).expect("corpo");
    assert_eq!(corpo.texto, "• primeiro\n• segundo", "marcador do bodyStyle do mestre");
    assert!(s.elementos.iter().any(|e| e.texto == "1"), "número do slide sem o marcador do corpo: {:?}", s.elementos.iter().map(|e| &e.texto).collect::<Vec<_>>());
    let elipse = s.elementos.iter().find(|e| e.tipo == Tipo::Elipse).expect("elipse do grupo");
    assert_eq!(elipse.preenchimento, "#00ff00");
    assert!((elipse.largura - 2_000_000.0 / 12_700.0 * 4.0 / 3.0).abs() < 0.5, "grupo escala os filhos: {}", elipse.largura);
}

#[test]
fn pptx_titulo_herda_a_forma_livre_do_layout_e_continua_com_texto() {
    let livre = r#"<a:custGeom><a:pathLst><a:path w="100" h="100"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="100" y="0"/></a:lnTo><a:lnTo><a:pt x="50" y="100"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom><a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>"#;
    let s = &pptx::ler(&pptx_minimo_com(livre)).unwrap().slides[0];
    let caminho = s.elementos.iter().find(|e| e.tipo == Tipo::Caminho).expect("o desenho do layout");
    assert_eq!((caminho.preenchimento.as_str(), caminho.texto.as_str()), ("#0000ff", ""));
    let titulo = s.elementos.iter().find(|e| e.papel == Papel::Titulo).expect("título");
    assert_eq!((titulo.tipo, titulo.texto.as_str(), titulo.preenchimento.as_str()), (Tipo::Texto, "Título herdado", ""));
}

#[test]
fn pptx_16_10_mantem_o_tamanho_e_nao_estica() {
    // Issue #1: 16:10 (720 × 450 pt) era encaixado em 16:9 e escalado diferente em x e y.
    let bytes = pptx_minimo();
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut partes = Vec::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut c = String::new();
        std::io::Read::read_to_string(&mut f, &mut c).unwrap();
        partes.push((f.name().to_string(), c.replace(r#"cy="5143500"/></p:presentation>"#, r#"cy="5715000"/></p:presentation>"#)));
    }
    let partes: Vec<(&str, &str)> = partes.iter().map(|(n, c)| (n.as_str(), c.as_str())).collect();
    let ap = pptx::ler(&zip(&partes)).unwrap();
    assert_eq!(ap.tamanho(), (720.0, 450.0));
    let elipse = ap.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Elipse).unwrap();
    assert!((elipse.largura / elipse.altura - 2.0).abs() < 1e-3, "proporção da forma: {} × {}", elipse.largura, elipse.altura);
    // 16:9 e 4:3 continuam no tamanho padrão.
    assert_eq!(pptx::ler(&pptx_minimo()).unwrap().dimensoes, [0.0; 2]);
}

#[test]
fn pptx_margem_interna_zero_poe_o_texto_na_borda() {
    // Issue #1: `lIns="0"` era ignorado e o texto andava 7,2 pt para dentro.
    let bytes = pptx_minimo();
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut partes = Vec::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut c = String::new();
        std::io::Read::read_to_string(&mut f, &mut c).unwrap();
        partes.push((f.name().to_string(), c.replace(r#"<p:txBody><a:bodyPr/><a:p><a:r><a:t>primeiro"#, r#"<p:txBody><a:bodyPr lIns="0" tIns="0"/><a:p><a:r><a:t>primeiro"#)));
    }
    let partes: Vec<(&str, &str)> = partes.iter().map(|(n, c)| (n.as_str(), c.as_str())).collect();
    let ap = pptx::ler(&zip(&partes)).unwrap();
    let corpo = ap.slides[0].elementos.iter().find(|e| e.papel == Papel::Corpo).unwrap();
    let k = 4.0 / 3.0;
    // A caixa fica onde estava; o texto começa na borda dela.
    assert!((corpo.x - 457_200.0 / 12_700.0 * k).abs() < 0.1, "x: {}", corpo.x);
    let [esq, cima, dir, _] = corpo.margens();
    assert_eq!((esq, cima), (0.0, 0.0));
    assert!((dir - 9.6).abs() < 0.01);
    let q = featherslide_core::quadro::quadro(&ap.slides[0], (960.0, 540.0), 1, &Default::default(), false);
    let linha = q.elementos.iter().find(|e| e.id == corpo.id).and_then(|e| e.linhas.first()).expect("linha do corpo");
    assert!((linha.x - corpo.x).abs() < 0.01, "o texto começa na borda: {} × {}", linha.x, corpo.x);
}

#[test]
fn pptx_grupo_girado_gira_os_filhos_em_volta_do_centro() {
    // Grupo de 2 quadrados lado a lado, girado 90°: no PowerPoint eles ficam um em cima do outro.
    let pres = format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>"#);
    let quadrado = |id: u32, x: u32| format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="q"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="{x}" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:prstGeom prst="ellipse"/><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></p:spPr></p:sp>"#);
    let slide = format!(
        r#"<p:sld {NS}><p:cSld><p:spTree><p:grpSp><p:grpSpPr><a:xfrm rot="5400000"><a:off x="0" y="0"/><a:ext cx="2540000" cy="1270000"/><a:chOff x="0" y="0"/><a:chExt cx="2540000" cy="1270000"/></a:xfrm></p:grpSpPr>{}{}</p:grpSp></p:spTree></p:cSld></p:sld>"#,
        quadrado(2, 0),
        quadrado(3, 1_270_000)
    );
    let bytes = zip(&[
        ("ppt/presentation.xml", &pres),
        ("ppt/_rels/presentation.xml.rels", &rels(&[("rId2", "slides/slide1.xml")])),
        ("ppt/slides/slide1.xml", &slide),
    ]);
    let ap = pptx::ler(&bytes).unwrap();
    let e: Vec<_> = ap.slides[0].elementos.iter().filter(|e| e.tipo == Tipo::Elipse).collect();
    assert_eq!(e.len(), 2);
    // 1 270 000 EMU = 100 pt. Centro do grupo (100, 50); os centros vão para (100, 0) e (100, 100).
    let centro = |i: usize| (e[i].x + e[i].largura / 2.0, e[i].y + e[i].altura / 2.0);
    let perto = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01;
    assert!(perto(centro(0), (100.0, 0.0)), "{:?}", centro(0));
    assert!(perto(centro(1), (100.0, 100.0)), "{:?}", centro(1));
    assert!((e[0].rotacao - 90.0).abs() < 0.01, "o giro do grupo passa aos filhos: {}", e[0].rotacao);
}

/// O que o Google Apresentações exporta: o desenho do tema mora no layout (setores, barras com
/// os cantos de cima redondos, branco quase transparente), a foto é recortada em elipse com
/// sombra, e a equação vem como `mc:AlternateContent` com a imagem no `mc:Fallback`.
fn pptx_com_fundo_desenhado() -> Vec<u8> {
    let pres = format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst><p:sldSz cx="9144000" cy="5143500"/></p:presentation>"#);
    let tema = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:themeElements><a:clrScheme name="x"><a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1></a:clrScheme></a:themeElements></a:theme>"#;
    let mestre = format!(r#"<p:sldMaster {NS}><p:cSld><p:spTree/></p:cSld><p:clrMap bg1="lt1" tx1="dk1"/></p:sldMaster>"#);
    let branco = r#"<a:solidFill><a:schemeClr val="lt1"><a:alpha val="9410"/></a:schemeClr></a:solidFill><a:ln><a:noFill/></a:ln>"#;
    let layout = format!(
        r#"<p:sldLayout {NS} type="title"><p:cSld><p:spTree>
<p:sp><p:nvSpPr><p:cNvPr id="2" name="t"/><p:cNvSpPr/><p:nvPr><p:ph type="ctrTitle"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="100" cy="100"/></a:xfrm></p:spPr></p:sp>
<p:sp><p:nvSpPr><p:cNvPr id="3" name="pizza"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="6000000" y="500000"/><a:ext cx="1000000" cy="1000000"/></a:xfrm><a:prstGeom prst="pie"><a:avLst><a:gd fmla="val 5400000" name="adj1"/><a:gd fmla="val 16200000" name="adj2"/></a:avLst></a:prstGeom>{branco}</p:spPr></p:sp>
<p:sp><p:nvSpPr><p:cNvPr id="4" name="barra"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="7000000" y="4000000"/><a:ext cx="300000" cy="1000000"/></a:xfrm><a:prstGeom prst="round2SameRect"><a:avLst><a:gd fmla="val 50000" name="adj1"/><a:gd fmla="val 0" name="adj2"/></a:avLst></a:prstGeom>{branco}</p:spPr></p:sp>
</p:spTree></p:cSld></p:sldLayout>"#
    );
    let slide = format!(
        r#"<p:sld {NS} xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><p:cSld><p:spTree>
<p:sp><p:nvSpPr><p:cNvPr id="2" name="t"/><p:cNvSpPr/><p:nvPr><p:ph type="ctrTitle"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="300000" y="2400000"/><a:ext cx="6000000" cy="1000000"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:p><a:r><a:t>Olá</a:t></a:r></a:p></p:txBody></p:sp>
<p:pic><p:nvPicPr><p:cNvPr id="5" name="foto"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId3"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x="5900000" y="870000"/><a:ext cx="1500000" cy="1500000"/></a:xfrm><a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom><a:effectLst><a:outerShdw blurRad="152400" rotWithShape="0"><a:srgbClr val="000000"><a:alpha val="80000"/></a:srgbClr></a:outerShdw></a:effectLst></p:spPr></p:pic>
<mc:AlternateContent><mc:Choice Requires="a14"><p:sp><p:nvSpPr><p:cNvPr id="6" name="eq"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="100" y="100"/><a:ext cx="100" cy="100"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:p><a:r><a:t>equação nova</a:t></a:r></a:p></p:txBody></p:sp></mc:Choice>
<mc:Fallback><p:sp><p:nvSpPr><p:cNvPr id="6" name="eq"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="100000" y="4000000"/><a:ext cx="2000000" cy="500000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:blipFill><a:blip r:embed="rId3"/><a:stretch><a:fillRect/></a:stretch></a:blipFill></p:spPr><p:txBody><a:bodyPr/><a:p><a:r><a:rPr><a:noFill/></a:rPr><a:t> </a:t></a:r></a:p></p:txBody></p:sp></mc:Fallback></mc:AlternateContent>
</p:spTree></p:cSld></p:sld>"#
    );
    zip(&[
        ("ppt/presentation.xml", &pres),
        ("ppt/_rels/presentation.xml.rels", &rels(&[("rId1", "slideMasters/slideMaster1.xml"), ("rId2", "slides/slide1.xml")])),
        ("ppt/slides/slide1.xml", &slide),
        ("ppt/slides/_rels/slide1.xml.rels", &rels(&[("rId1", "../slideLayouts/slideLayout1.xml"), ("rId3", "../media/image1.png")])),
        ("ppt/media/image1.png", "png de mentira"),
        ("ppt/slideLayouts/slideLayout1.xml", &layout),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels", &rels(&[("rId1", "../slideMasters/slideMaster1.xml")])),
        ("ppt/slideMasters/slideMaster1.xml", &mestre),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels", &rels(&[("rId1", "../theme/theme1.xml")])),
        ("ppt/theme/theme1.xml", tema),
    ])
}

#[test]
fn pptx_traz_o_desenho_do_layout_a_foto_redonda_e_a_equacao() {
    let ap = pptx::ler(&pptx_com_fundo_desenhado()).unwrap();
    let s = &ap.slides[0];
    let fundo: Vec<_> = s.elementos.iter().filter(|e| e.papel == Papel::Fundo).collect();
    assert_eq!(fundo.len(), 2, "as duas formas do layout, sem a caixa de título dele");
    assert!(s.elementos.iter().take(2).all(|e| e.papel == Papel::Fundo), "o fundo fica atrás do conteúdo");
    let setor = fundo.iter().find(|e| e.tipo == Tipo::Setor).expect("pie vira setor");
    assert_eq!(setor.ajustes, vec![90.0, 270.0]);
    assert_eq!(setor.preenchimento, "#ffffff18", "branco com 9,4 % de opacidade");
    let barra = fundo.iter().find(|e| e.tipo == Tipo::RetanguloArredondado).expect("round2SameRect");
    assert_eq!(barra.ajustes, vec![0.5, 0.0], "só os cantos de cima, meia largura");
    let foto = s.elementos.iter().find(|e| e.tipo == Tipo::Imagem && e.recorte == Tipo::Elipse).expect("foto recortada em elipse");
    assert_eq!(foto.sombra.cor, "#000000cc");
    assert!((foto.sombra.desfoque - 12.0 * 4.0 / 3.0).abs() < 0.1, "152400 EMU = 12 pt: {}", foto.sombra.desfoque);
    assert_eq!(s.elementos.iter().filter(|e| e.tipo == Tipo::Imagem).count(), 2, "a equação entra pela imagem do mc:Fallback");
    assert!(!s.elementos.iter().any(|e| e.texto.contains("equação nova")));
}

#[test]
fn pptx_e_odp_ruins_dao_erro_em_portugues() {
    assert!(pptx::ler(b"nada").unwrap_err().contains(".pptx"));
    assert!(odp::ler(b"nada").unwrap_err().contains(".odp"));
    assert!(pptx::ler(&zip(&[("x.txt", "oi")])).unwrap_err().contains("PowerPoint"));
}

fn odp_minimo() -> Vec<u8> {
    let ns = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0""#;
    let estilos = format!(
        r##"<office:document-styles {ns}><office:styles><style:style style:name="Padrao-titulo" style:family="presentation"><style:text-properties fo:font-size="40pt" fo:color="#222222"/></style:style></office:styles>
<office:automatic-styles><style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="28cm" fo:page-height="15.75cm"/></style:page-layout><style:style style:name="dp1" style:family="drawing-page"><style:drawing-page-properties draw:fill="solid" draw:fill-color="#fef7e0"/></style:style></office:automatic-styles>
<office:master-styles><style:master-page style:name="Padrao" draw:style-name="dp1"/></office:master-styles></office:document-styles>"##
    );
    let conteudo = format!(
        r##"<office:document-content {ns}><office:automatic-styles>
<style:style style:name="pr1" style:family="presentation" style:parent-style-name="Padrao-titulo"><style:paragraph-properties fo:text-align="center" fo:margin-left="1in" fo:text-indent="-0.5in" fo:margin-bottom="0.25in"/></style:style>
<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3366ff" draw:stroke="none" fo:padding-left="0cm" fo:padding-top="1in"/></style:style>
<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>
</office:automatic-styles><office:body><office:presentation>
<draw:page draw:name="p1" draw:master-page-name="Padrao">
<draw:frame presentation:class="title" presentation:style-name="pr1" svg:x="2cm" svg:y="1cm" svg:width="24cm" svg:height="3cm"><draw:text-box><text:p>Olá <text:span text:style-name="T1">ODP</text:span> mundo</text:p></draw:text-box></draw:frame>
<draw:frame presentation:class="outline" svg:x="2cm" svg:y="5cm" svg:width="24cm" svg:height="8cm"><draw:text-box><text:list><text:list-item><text:p>um</text:p></text:list-item><text:list-item><text:p>dois</text:p></text:list-item></text:list></draw:text-box></draw:frame>
<draw:custom-shape draw:style-name="gr1" svg:x="20cm" svg:y="10cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="ellipse"/></draw:custom-shape>
<draw:line svg:x1="1cm" svg:y1="14cm" svg:x2="27cm" svg:y2="14cm"/>
<presentation:notes><draw:frame presentation:class="notes" svg:x="0cm" svg:y="0cm" svg:width="10cm" svg:height="5cm"><draw:text-box><text:p>falar devagar</text:p></draw:text-box></draw:frame></presentation:notes>
</draw:page></office:presentation></office:body></office:document-content>"##
    );
    zip(&[("mimetype", "application/vnd.oasis.opendocument.presentation"), ("content.xml", &conteudo), ("styles.xml", &estilos)])
}

#[test]
fn odp_le_caixas_listas_formas_fundo_e_notas() {
    let ap = odp::ler(&odp_minimo()).unwrap();
    assert_eq!(ap.proporcao, Proporcao::Larga);
    let s = &ap.slides[0];
    assert_eq!(s.fundo, "#fef7e0", "fundo da página mestra");
    assert_eq!(s.notas, "falar devagar");
    let t = s.elementos.iter().find(|e| e.papel == Papel::Titulo).unwrap();
    assert_eq!(t.texto, "Olá ODP mundo");
    assert_eq!(t.estilo.cor, "#222222", "cor do estilo pai");
    assert_eq!(t.estilo.alinhamento, featherslide_core::modelo::Alinhamento::Centro);
    // Recuos do parágrafo, na escala do slide (28 cm → 960 pt).
    let f = 960.0 / (28.0 / 2.54 * 72.0);
    let p = t.estilo.paragrafo;
    assert!((p.recuo - 72.0 * f).abs() < 0.1 && (p.primeira_linha + 36.0 * f).abs() < 0.1 && (p.depois - 18.0 * f).abs() < 0.1, "{p:?}");
    assert!(!t.estilo.negrito, "o negrito de uma palavra não vale para a caixa");
    let corpo = s.elementos.iter().find(|e| e.papel == Papel::Corpo).unwrap();
    assert_eq!(corpo.texto, "• um\n• dois");
    let elipse = s.elementos.iter().find(|e| e.tipo == Tipo::Elipse).unwrap();
    assert_eq!(elipse.preenchimento, "#3366ff");
    assert!(elipse.contorno.is_empty());
    // A margem interna do estilo; os lados que ele não diz ficam com o padrão. O slide de 28 cm vira 960 pt.
    let m = elipse.margem.expect("margem do estilo");
    assert_eq!((m[0], m[2], m[3]), (0.0, featherslide_core::quadro::MARGEM_X, featherslide_core::quadro::MARGEM_Y));
    assert!((m[1] - 72.0 * 540.0 / (15.75 / 2.54 * 72.0)).abs() < 0.1, "{m:?}");
    let titulo = s.elementos.iter().find(|e| e.papel == Papel::Titulo).unwrap();
    assert_eq!(titulo.margem, None, "sem padding no estilo: margem padrão");
    assert!(s.elementos.iter().any(|e| e.tipo == Tipo::Linha));
}

/// Um `.odp` como o LibreOffice grava ao converter o nosso `.pptx`: a letra no `text:span`, a fonte por apelido
/// (`style:font-face`), a entrelinha em %, a tabela só com a cor e o negrito de cada célula e o rodapé em caixas
/// com o nome que gravamos.
#[test]
fn odp_do_libreoffice_volta_com_a_letra_a_tabela_e_o_rodape() {
    let ns = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#;
    let estilos = format!(r#"<office:document-styles {ns}><office:automatic-styles><style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="28cm" fo:page-height="15.75cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M" style:page-layout-name="PM1"/></office:master-styles></office:document-styles>"#);
    let celula = |cor: &str| format!(r#"<style:style style:name="ce{cor}" style:family="table-cell"><loext:graphic-properties draw:fill="solid" draw:fill-color="{cor}"/></style:style>"#);
    let conteudo = format!(
        r##"<office:document-content {ns}><office:font-face-decls><style:font-face style:name="Serifa1" svg:font-family="&apos;DejaVu Serif&apos;"/></office:font-face-decls><office:automatic-styles>
<style:style style:name="T4" style:family="text"><style:text-properties style:font-name="Serifa1" fo:font-size="24pt" fo:font-weight="bold" fo:font-style="italic" fo:color="#202124"/></style:style>
<style:style style:name="T7" style:family="text"><style:text-properties fo:font-size="14pt" fo:font-weight="bold" fo:color="#ffffff"/></style:style>
<style:style style:name="T9" style:family="text"><style:text-properties fo:font-size="14pt" fo:color="#202124"/></style:style>
<style:style style:name="P8" style:family="paragraph"><style:paragraph-properties fo:line-height="125%"/></style:style>
{}{}{}</office:automatic-styles><office:body><office:presentation>
<draw:page draw:name="capa" draw:master-page-name="M"><draw:frame presentation:class="title" svg:x="2cm" svg:y="1cm" svg:width="24cm" svg:height="3cm"><draw:text-box><text:p>Capa</text:p></draw:text-box></draw:frame></draw:page>
<draw:page draw:name="p2" draw:master-page-name="M">
<draw:frame presentation:class="outline" svg:x="2cm" svg:y="5cm" svg:width="24cm" svg:height="8cm"><draw:text-box><text:p text:style-name="P8"><text:span text:style-name="T4">• Primeiro</text:span></text:p><text:p text:style-name="P8"><text:span text:style-name="T4"><text:s text:c="4"/>• Sub um</text:span></text:p></draw:text-box></draw:frame>
<draw:frame svg:x="10cm" svg:y="7cm" svg:width="10cm" svg:height="5cm"><table:table>
<table:table-row table:default-cell-style-name="ce#1a73e8"><table:table-cell><text:p><text:span text:style-name="T7">Mês</text:span></text:p></table:table-cell><table:table-cell><text:p><text:span text:style-name="T7">Custo</text:span></text:p></table:table-cell></table:table-row>
<table:table-row table:default-cell-style-name="ce#ffffff"><table:table-cell><text:p><text:span text:style-name="T4">Jan</text:span></text:p></table:table-cell><table:table-cell><text:p><text:span text:style-name="T9">10</text:span></text:p></table:table-cell></table:table-row>
<table:table-row><table:table-cell table:style-name="ce#ffffff"><text:p><text:span text:style-name="T4">Fev</text:span></text:p></table:table-cell><table:table-cell table:style-name="ce#ddeafc"><text:p><text:span text:style-name="T9">20</text:span></text:p></table:table-cell></table:table-row>
<table:table-row table:default-cell-style-name="ce#1a73e8"><table:table-cell><text:p><text:span text:style-name="T7">Total</text:span></text:p></table:table-cell><table:table-cell><text:p><text:span text:style-name="T7">30</text:span></text:p></table:table-cell></table:table-row>
</table:table></draw:frame>
<draw:custom-shape draw:name="Rodapé data 4" svg:x="2cm" svg:y="14cm" svg:width="6cm" svg:height="1cm"><text:p><text:date>16/12/2026</text:date></text:p><draw:enhanced-geometry draw:type="ooxml-rect"/></draw:custom-shape>
<draw:custom-shape draw:name="Rodapé texto 5" svg:x="11cm" svg:y="14cm" svg:width="6cm" svg:height="1cm"><text:p>Rodapé do deck</text:p><draw:enhanced-geometry draw:type="ooxml-rect"/></draw:custom-shape>
<draw:custom-shape draw:name="Rodapé número 6" svg:x="20cm" svg:y="14cm" svg:width="6cm" svg:height="1cm"><text:p><text:span><text:page-number>&lt;número&gt;</text:page-number></text:span></text:p><draw:enhanced-geometry draw:type="ooxml-rect"/></draw:custom-shape>
</draw:page></office:presentation></office:body></office:document-content>"##,
        celula("#1a73e8"), celula("#ffffff"), celula("#ddeafc")
    );
    let ap = odp::ler(&zip(&[("mimetype", "application/vnd.oasis.opendocument.presentation"), ("content.xml", &conteudo), ("styles.xml", &estilos)])).unwrap();
    let f = 960.0 / (28.0 / 2.54 * 72.0);
    let corpo = ap.slides[1].elementos.iter().find(|e| e.papel == Papel::Corpo).unwrap();
    assert_eq!(corpo.texto, "• Primeiro\n    • Sub um");
    let e = &corpo.estilo;
    assert_eq!((e.fonte.as_str(), e.negrito, e.italico, e.cor.as_str()), ("DejaVu Serif", true, true, "#202124"), "a letra do span, a fonte pelo apelido");
    assert!((e.tamanho - 24.0 * f).abs() < 0.1 && (e.entrelinha - 1.5).abs() < 1e-4, "{e:?}");
    let t = ap.slides[1].elementos.iter().find(|e| e.tipo == Tipo::Tabela).unwrap();
    assert_eq!(t.preenchimento, "#1a73e8", "a cor do cabeçalho");
    assert_eq!(t.ajustes, vec![1.0, 1.0, 1.0], "faixas, 1ª coluna em negrito e totais pelo visual");
    assert!((t.estilo.tamanho - 14.0 * f).abs() < 0.1 && !t.estilo.negrito && t.estilo.cor == "#202124", "{:?}", t.estilo);
    // O rodapé volta a ser o do app (a capa sem ele: "não mostrar no título"), e as caixas não ficam no slide.
    // A data como campo que se atualiza (`text:date`) volta como a "de hoje" (sem data fixa).
    assert_eq!(ap.rodape, featherslide_core::modelo::Rodape { data: true, numero: true, texto: "Rodapé do deck".into(), sem_no_titulo: true, ..Default::default() });
    assert!(ap.slides.iter().flat_map(|s| &s.elementos).all(|e| !e.texto.contains("Rodapé") && !e.texto.contains("número")));
}

#[test]
fn pptx_rodape_caixa_vazia_e_tabela_sem_marcas_voltam_iguais() {
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    s.slide_novo("titulo_conteudo").unwrap();
    s.slide_novo("em_branco").unwrap();
    s.tabela_inserir(4, 3).unwrap();
    let tab = s.slide().elementos.iter().find(|e| e.tipo == Tipo::Tabela).unwrap().id;
    for l in 0..4 {
        for c in 0..3 {
            s.tabela_celula_definir(tab, l, c, &format!("{l}{c}")).unwrap();
        }
    }
    s.selecionar_por_id(tab);
    s.tabela_opcoes_definir([true, true, true]).unwrap();
    s.formatar(featherslide_core::Formatacao::Preenchimento("#1a73e8".into())).unwrap();
    let rodape = featherslide_core::modelo::Rodape { data: true, data_fixa: "16/12/2026".into(), numero: true, texto: "Empresa".into(), sem_no_titulo: true, numero_inicial: 0 };
    s.rodape_definir(rodape.clone()).unwrap();
    let bytes = pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes;
    let mut z = zip::ZipArchive::new(Cursor::new(bytes.clone())).unwrap();
    let mut slide = String::new();
    std::io::Read::read_to_string(&mut z.by_name("ppt/slides/slide2.xml").unwrap(), &mut slide).unwrap();
    assert!(slide.contains(r#"type="slidenum"><a:rPr"#), "o número vai como campo: renumera em outro programa");
    let lida = pptx::ler(&bytes).unwrap();
    assert_eq!(lida.rodape, rodape, "o rodapé volta a ser o do app");
    assert!(!slide.contains("datetime"), "a data fixa vai como texto");
    // A data "de hoje" vai como campo de data e volta sem data fixa (não congela no dia em que se gravou).
    let hoje = featherslide_core::modelo::Rodape { data_fixa: String::new(), ..rodape.clone() };
    let mut s2 = Sessao::default();
    s2.slide_novo("em_branco").unwrap();
    s2.rodape_definir(hoje.clone()).unwrap();
    let b2 = pptx::gravar::gravar(s2.apresentacao(), "16/12/2026").unwrap().bytes;
    let mut slide2 = String::new();
    std::io::Read::read_to_string(&mut zip::ZipArchive::new(Cursor::new(b2.clone())).unwrap().by_name("ppt/slides/slide2.xml").unwrap(), &mut slide2).unwrap();
    assert!(slide2.contains(r#"type="datetime1"><a:rPr"#) && slide2.contains("16/12/2026"), "campo de data, com a data de hoje à mostra");
    assert_eq!(pptx::ler(&b2).unwrap().rodape, hoje);
    assert!(lida.slides.iter().flat_map(|s| &s.elementos).all(|e| e.texto != "Empresa"), "sem caixas soltas repetindo o rodapé");
    // O subtítulo vazio da capa volta com a letra dele (a do fim do parágrafo), não com a do layout.
    let sub = |ap: &featherslide_core::modelo::Apresentacao| ap.slides[0].elementos.iter().find(|e| e.papel == Papel::Subtitulo).map(|e| (e.estilo.tamanho, e.estilo.cor.clone()));
    assert_eq!(sub(&lida), sub(s.apresentacao()));
    // A tabela sem as marcas do `a:tblPr` (o LibreOffice grava assim): as opções pelo visual das células.
    let mut partes: Vec<(String, Vec<u8>)> = Vec::new();
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut v = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut v).unwrap();
        if f.name() == "ppt/slides/slide3.xml" {
            let x = String::from_utf8(v).unwrap();
            let ini = x.find("<a:tblPr").unwrap();
            let fim = ini + x[ini..].find('>').unwrap();
            v = format!("{}<a:tblPr>{}", &x[..ini], if x[..fim].ends_with('/') { "</a:tblPr>".to_string() + &x[fim + 1..] } else { x[fim + 1..].to_string() }).into_bytes();
        }
        partes.push((f.name().to_string(), v));
    }
    let mut saida = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (n, v) in &partes {
        saida.start_file(n.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut saida, v).unwrap();
    }
    let lida = pptx::ler(&saida.finish().unwrap().into_inner()).unwrap();
    let t = lida.slides[2].elementos.iter().find(|e| e.tipo == Tipo::Tabela).unwrap();
    assert_eq!(&t.ajustes[..3], &[1.0, 1.0, 1.0], "faixas, 1ª coluna e totais pelo visual");
}

#[test]
fn pptx_le_fonte_embutida() {
    let pres = format!(
        r#"<p:presentation {NS}>
<p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst>
<p:sldSz cx="9144000" cy="5143500"/>
<p:embeddedFontLst>
  <p:embeddedFont>
    <p:font typeface="MinhaFonte"/>
    <p:regular r:id="rIdF1"/>
    <p:bold r:id="rIdF2"/>
  </p:embeddedFont>
</p:embeddedFontLst>
</p:presentation>"#
    );
    let rels_pres = rels(&[
        ("rId1", "slideMasters/slideMaster1.xml"),
        ("rId2", "slides/slide1.xml"),
        ("rIdF1", "fonts/fonte_reg.ttf"),
        ("rIdF2", "fonts/fonte_neg.ttf"),
    ]);
    let slide = format!(r#"<p:sld {NS}><p:cSld><p:spTree/></p:cSld></p:sld>"#);
    let mestre = format!(r#"<p:sldMaster {NS}><p:cSld><p:spTree/></p:cSld><p:clrMap bg1="lt1" tx1="dk1"/></p:sldMaster>"#);
    let layout = format!(r#"<p:sldLayout {NS} type="blank"><p:cSld><p:spTree/></p:cSld></p:sldLayout>"#);
    let tema = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:themeElements><a:clrScheme name="x"><a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1></a:clrScheme></a:themeElements></a:theme>"#;

    let ttf_reg = [0x00, 0x01, 0x00, 0x00, 10, 20, 30, 40];
    let ttf_neg = [0x00, 0x01, 0x00, 0x00, 50, 60, 70, 80];

    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut add = |nome: &str, bytes: &[u8]| {
        z.start_file(nome, SimpleFileOptions::default()).unwrap();
        z.write_all(bytes).unwrap();
    };
    add("ppt/presentation.xml", pres.as_bytes());
    add("ppt/_rels/presentation.xml.rels", rels_pres.as_bytes());
    add("ppt/slides/slide1.xml", slide.as_bytes());
    add("ppt/slides/_rels/slide1.xml.rels", rels(&[("rId1", "../slideLayouts/slideLayout1.xml")]).as_bytes());
    add("ppt/slideLayouts/slideLayout1.xml", layout.as_bytes());
    add("ppt/slideLayouts/_rels/slideLayout1.xml.rels", rels(&[("rId1", "../slideMasters/slideMaster1.xml")]).as_bytes());
    add("ppt/slideMasters/slideMaster1.xml", mestre.as_bytes());
    add("ppt/slideMasters/_rels/slideMaster1.xml.rels", rels(&[("rId1", "../theme/theme1.xml")]).as_bytes());
    add("ppt/theme/theme1.xml", tema.as_bytes());
    add("ppt/fonts/fonte_reg.ttf", &ttf_reg);
    add("ppt/fonts/fonte_neg.ttf", &ttf_neg);
    let bytes_pptx = z.finish().unwrap().into_inner();

    let ap = pptx::ler(&bytes_pptx).unwrap();
    assert_eq!(ap.fontes.len(), 1);
    let f = &ap.fontes[0];
    assert_eq!(f.nome, "MinhaFonte");
    assert_eq!(f.regular.as_deref(), Some(&ttf_reg[..]));
    assert_eq!(f.negrito.as_deref(), Some(&ttf_neg[..]));
    assert!(f.italico.is_none());
}

#[test]
fn pptx_le_foto_cortada_com_src_rect() {
    let img = image::RgbaImage::new(100, 100);
    let mut png_bytes = Cursor::new(Vec::new());
    img.write_to(&mut png_bytes, image::ImageFormat::Png).unwrap();
    let png_bytes = png_bytes.into_inner();

    let pres = format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst><p:sldSz cx="9144000" cy="5143500"/></p:presentation>"#);
    let tema = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:themeElements><a:clrScheme name="x"><a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1></a:clrScheme></a:themeElements></a:theme>"#;
    let mestre = format!(r#"<p:sldMaster {NS}><p:cSld><p:spTree/></p:cSld><p:clrMap bg1="lt1" tx1="dk1"/></p:sldMaster>"#);
    let layout = format!(r#"<p:sldLayout {NS} type="blank"><p:cSld><p:spTree/></p:cSld></p:sldLayout>"#);
    let slide = format!(
        r#"<p:sld {NS}><p:cSld><p:spTree>
<p:pic><p:nvPicPr><p:cNvPr id="5" name="foto_cortada"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr>
<p:blipFill><a:blip r:embed="rId3"/><a:srcRect l="25000" t="25000" r="25000" b="25000"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>
<p:spPr><a:xfrm><a:off x="100000" y="100000"/><a:ext cx="500000" cy="500000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr>
</p:pic>
</p:spTree></p:cSld></p:sld>"#
    );

    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut add = |nome: &str, bytes: &[u8]| {
        z.start_file(nome, SimpleFileOptions::default()).unwrap();
        z.write_all(bytes).unwrap();
    };
    add("ppt/presentation.xml", pres.as_bytes());
    add("ppt/_rels/presentation.xml.rels", rels(&[("rId1", "slideMasters/slideMaster1.xml"), ("rId2", "slides/slide1.xml")]).as_bytes());
    add("ppt/slides/slide1.xml", slide.as_bytes());
    add("ppt/slides/_rels/slide1.xml.rels", rels(&[("rId1", "../slideLayouts/slideLayout1.xml"), ("rId3", "../media/foto.png")]).as_bytes());
    add("ppt/slideLayouts/slideLayout1.xml", layout.as_bytes());
    add("ppt/slideLayouts/_rels/slideLayout1.xml.rels", rels(&[("rId1", "../slideMasters/slideMaster1.xml")]).as_bytes());
    add("ppt/slideMasters/slideMaster1.xml", mestre.as_bytes());
    add("ppt/slideMasters/_rels/slideMaster1.xml.rels", rels(&[("rId1", "../theme/theme1.xml")]).as_bytes());
    add("ppt/theme/theme1.xml", tema.as_bytes());
    add("ppt/media/foto.png", &png_bytes);
    let pptx_bytes = z.finish().unwrap().into_inner();

    let ap = pptx::ler(&pptx_bytes).unwrap();
    assert_eq!(ap.slides.len(), 1);
    let foto = ap.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Imagem).expect("foto presente");
    let (_, decodificado) = featherslide_io::base64::de_data_url(&foto.imagem).unwrap();
    let img_cortada = image::load_from_memory(&decodificado).unwrap();
    assert_eq!(img_cortada.width(), 50);
    assert_eq!(img_cortada.height(), 50);
}


#[test]
fn pptx_gravado_le_de_volta_igual() {
    use featherslide_core::sessao::Sessao;
    use featherslide_core::Formatacao;
    let mut s = Sessao::default();
    let id = s.apresentacao().slides[0].elementos[0].id;
    s.texto_definir(id, "Título & <acentuação>").unwrap();
    s.notas_definir("falar do orçamento\nsegunda linha").unwrap();
    s.slide_novo("em_branco").unwrap();
    s.elemento_inserir(Tipo::Elipse, Some([100.0, 50.0, 200.0, 100.0]), None).unwrap();
    s.formatar(Formatacao::Preenchimento("#34a853".into())).unwrap();
    const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
    s.elemento_inserir(Tipo::Imagem, Some([400.0, 300.0, 120.0, 90.0]), Some(PNG.into())).unwrap();
    let foto_de_fundo = featherslide_core::configuracao_slide::Fundo { tipo: "imagem".into(), imagem: PNG.to_string().into(), ..Default::default() };
    s.fundo_configurar("#ffffff", foto_de_fundo, false, false).unwrap();
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    assert_eq!(g.de_fora, 0);
    let lida = pptx::ler(&g.bytes).unwrap();
    assert_eq!(lida.slides.len(), 2);
    assert_eq!(lida.tamanho(), s.apresentacao().tamanho());
    assert!(lida.slides[0].elementos.iter().any(|e| e.texto == "Título & <acentuação>" && e.papel == Papel::Titulo), "{:?}", lida.slides[0].elementos.iter().map(|e| &e.texto).collect::<Vec<_>>());
    assert_eq!(lida.slides[0].notas, "falar do orçamento\nsegunda linha");
    let elipse = lida.slides[1].elementos.iter().find(|e| e.tipo == Tipo::Elipse).expect("elipse");
    assert_eq!((elipse.x, elipse.y, elipse.largura, elipse.altura), (100.0, 50.0, 200.0, 100.0));
    assert_eq!(elipse.preenchimento, "#34a853");
    assert!(lida.slides[1].elementos.iter().any(|e| e.tipo == Tipo::Imagem && (e.x - 400.0).abs() < 0.01));
    assert_eq!(lida.slides[1].fundo_config.tipo, "imagem", "a foto de fundo vai e volta");
    assert_eq!(lida.slides[0].fundo_config.tipo, "solido");
}

#[test]
fn pptx_gravado_leva_tabela_e_grafico_nativos() {
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    s.tabela_inserir(3, 2).unwrap();
    s.grafico_inserir("colunas").unwrap();
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    assert_eq!(g.de_fora, 0);
    let mut z = zip::ZipArchive::new(Cursor::new(g.bytes)).unwrap();
    let mut ler = |nome: &str| { let mut c = String::new(); std::io::Read::read_to_string(&mut z.by_name(nome).unwrap(), &mut c).unwrap(); c };
    let slide = ler("ppt/slides/slide1.xml");
    assert!(slide.contains("<a:tbl>") && slide.contains("<c:chart "), "{slide}");
    let grafico = ler("ppt/charts/chart1.xml");
    assert!(grafico.contains("<c:barChart>") && grafico.contains("<c:numLit>") && grafico.contains("<c:v>Série 1</c:v>"), "{grafico}");
    assert!(ler("[Content_Types].xml").contains("/ppt/charts/chart1.xml"));
    assert!(ler("ppt/slides/_rels/slide1.xml.rels").contains("../charts/chart1.xml"));
}

#[test]
fn pptx_grava_empilhado_dispersao_e_radar() {
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    for t in ["colunas_100", "area_empilhada", "dispersao", "radar"] {
        s.grafico_inserir(t).unwrap();
    }
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    let mut z = zip::ZipArchive::new(Cursor::new(g.bytes)).unwrap();
    let mut ler = |nome: &str| { let mut c = String::new(); std::io::Read::read_to_string(&mut z.by_name(nome).unwrap(), &mut c).unwrap(); c };
    let c1 = ler("ppt/charts/chart1.xml");
    assert!(c1.contains(r#"<c:grouping val="percentStacked"/>"#) && c1.contains(r#"<c:overlap val="100"/>"#) && c1.contains(r#"formatCode="0%""#), "{c1}");
    assert!(ler("ppt/charts/chart2.xml").contains(r#"<c:areaChart><c:grouping val="stacked"/>"#));
    let c3 = ler("ppt/charts/chart3.xml");
    assert!(c3.contains("<c:scatterChart>") && c3.contains("<c:xVal>") && c3.contains("<c:yVal>") && !c3.contains("<c:catAx>"), "{c3}");
    assert!(ler("ppt/charts/chart4.xml").contains(r#"<c:radarStyle val="filled"/>"#));
}

#[test]
fn pptx_graficos_voltam_com_tipo_titulo_e_valores() {
    use featherslide_core::{dados, sessao::Sessao};
    let tipos = ["colunas", "colunas_empilhadas", "colunas_100", "barras", "barras_empilhadas", "barras_100", "linhas", "area", "area_empilhada", "area_100", "dispersao", "radar", "pizza", "rosca"];
    let mut s = Sessao::default();
    for t in tipos {
        s.grafico_inserir(t).unwrap();
        // Nome de série próprio e categoria em branco também voltam (antes viravam "Série 1" e "Categoria 1").
        let id = s.slide().elementos.last().unwrap().id;
        let mut g = s.grafico_dados(id).unwrap();
        g.grade[0][1] = "Vendas".into();
        if t != "dispersao" {
            g.grade[1][0] = String::new();
        }
        s.grafico_definir(id, g).unwrap();
    }
    let antes: Vec<dados::Grafico> = s.slide().elementos.iter().filter(|e| e.tipo == Tipo::Grafico).map(dados::ler_grafico).collect();
    let ap = pptx::ler(&pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes).unwrap();
    let depois: Vec<dados::Grafico> = ap.slides[0].elementos.iter().filter(|e| e.tipo == Tipo::Grafico).map(dados::ler_grafico).collect();
    assert_eq!(depois.len(), tipos.len());
    for (a, d) in antes.iter().zip(&depois) {
        assert_eq!((&a.tipo, &a.titulo), (&d.tipo, &d.titulo));
        assert_eq!(a.grade.len(), d.grade.len(), "{}", a.tipo);
        for (la, ld) in a.grade.iter().zip(&d.grade) {
            for (va, vd) in la.iter().zip(ld) {
                assert!(va == vd || (va.trim().parse::<f32>().is_ok() && dados::numero(va) == dados::numero(vd)), "{}: {va} ≠ {vd}", a.tipo);
            }
        }
    }
}

#[test]
fn pptx_animacoes_vao_e_voltam() {
    use featherslide_core::modelo::{Animacao, InicioAnimacao, TipoAnimacao};
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    s.slide_novo("titulo_conteudo").unwrap();
    let (titulo, corpo) = (s.slide().elementos[0].id, s.slide().elementos[1].id);
    s.texto_definir(corpo, "• um\n• dois\n• três").unwrap();
    s.selecionar_por_id(titulo);
    s.animacao_definir(Animacao { tipo: TipoAnimacao::Esmaecer, duracao: 0.8, ..Animacao::default() }).unwrap();
    s.selecionar_por_id(corpo);
    s.animacao_definir(Animacao { tipo: TipoAnimacao::Aparecer, inicio: InicioAnimacao::AposAnterior, atraso: 0.5, por_paragrafo: true, ..Animacao::default() }).unwrap();
    let ap = pptx::ler(&pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes).unwrap();
    let els = &ap.slides[1].elementos;
    let t = &els.iter().find(|e| e.texto.is_empty() || e.papel == Papel::Titulo).unwrap().animacao;
    assert_eq!((t.tipo, t.inicio, t.duracao), (TipoAnimacao::Esmaecer, InicioAnimacao::AoClicar, 0.8));
    let c = &els.iter().find(|e| e.texto.contains("dois")).unwrap().animacao;
    assert_eq!((c.tipo, c.inicio, c.atraso, c.por_paragrafo), (TipoAnimacao::Aparecer, InicioAnimacao::AposAnterior, 0.5, true));
}

#[test]
fn pptx_voar_e_limpar_voltam_com_a_direcao() {
    use featherslide_core::modelo::{Animacao, Direcao, InicioAnimacao, TipoAnimacao};
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    s.slide_novo("titulo_conteudo").unwrap();
    let (titulo, corpo) = (s.slide().elementos[0].id, s.slide().elementos[1].id);
    s.texto_definir(titulo, "Título").unwrap();
    s.texto_definir(corpo, "• um").unwrap();
    s.selecionar_por_id(titulo);
    s.animacao_definir(Animacao { tipo: TipoAnimacao::Voar, direcao: Direcao::Baixo, duracao: 0.7, ..Animacao::default() }).unwrap();
    s.selecionar_por_id(corpo);
    s.animacao_definir(Animacao { tipo: TipoAnimacao::Apagar, direcao: Direcao::Cima, saida: true, inicio: InicioAnimacao::AposAnterior, ..Animacao::default() }).unwrap();
    let ap = pptx::ler(&pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes).unwrap();
    let els = &ap.slides[1].elementos;
    let t = &els.iter().find(|e| e.texto == "Título").unwrap().animacao;
    assert_eq!((t.tipo, t.direcao, t.saida, t.duracao), (TipoAnimacao::Voar, Direcao::Baixo, false, 0.7));
    let c = &els.iter().find(|e| e.texto.contains("um")).unwrap().animacao;
    assert_eq!((c.tipo, c.direcao, c.saida, c.inicio), (TipoAnimacao::Apagar, Direcao::Cima, true, InicioAnimacao::AposAnterior));
}

#[test]
fn pptx_forma_animada_do_mestre_nao_anima_em_cada_slide() {
    use featherslide_core::modelo::{Animacao, TipoAnimacao};
    let mut ap = featherslide_core::sessao::Sessao::default().apresentacao().clone();
    let mut mestre = ap.slides[0].clone();
    mestre.elementos = vec![featherslide_core::modelo::Elemento { id: 999, tipo: Tipo::Retangulo, largura: 50.0, altura: 50.0, preenchimento: "#ff0000".into(), animacao: Animacao { tipo: TipoAnimacao::Esmaecer, ..Animacao::default() }, ..Default::default() }];
    ap.mestre = Some(mestre);
    let lido = pptx::ler(&pptx::gravar::gravar(&ap, "").unwrap().bytes).unwrap();
    let els = &lido.slides[0].elementos;
    assert!(els.iter().any(|e| e.preenchimento == "#ff0000"), "a forma do mestre vai");
    assert!(els.iter().all(|e| e.animacao.tipo == TipoAnimacao::Nenhuma));
}

#[test]
fn pptx_recuos_espaco_e_entrelinha_voltam_iguais() {
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    let id = s.slide().elementos[1].id;
    s.selecionar_por_id(id);
    s.texto_definir(id, "Primeiro parágrafo\nSegundo").unwrap();
    let p = featherslide_core::modelo::Paragrafo { recuo: 36.0, recuo_direito: 6.0, primeira_linha: -18.0, antes: 6.0, depois: 12.0 };
    s.formatar(featherslide_core::Formatacao::Paragrafo(p)).unwrap();
    s.formatar(featherslide_core::Formatacao::Entrelinha(1.8)).unwrap();
    let lida = pptx::ler(&pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes).unwrap();
    let e = lida.slides[0].elementos.iter().find(|e| e.texto.starts_with("Primeiro")).expect("a caixa volta");
    let q = e.estilo.paragrafo;
    for (a, b) in [(q.recuo, 36.0), (q.recuo_direito, 6.0), (q.primeira_linha, -18.0), (q.antes, 6.0), (q.depois, 12.0)] {
        assert!((a - b).abs() < 0.05, "{q:?}");
    }
    assert!((e.estilo.entrelinha - 1.8).abs() < 1e-3, "a entrelinha não cresce na ida e volta: {}", e.estilo.entrelinha);
}

#[test]
fn pptx_tabela_volta_ao_abrir() {
    use featherslide_core::modelo::Tipo;
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    s.tabela_inserir(3, 2).unwrap();
    let original = s.apresentacao().slides[0].elementos.iter().find(|e| e.tipo == Tipo::Tabela).unwrap().clone();
    let mut grade = featherslide_core::dados::ler_tabela(&original);
    grade[0][0] = "Mês".into();
    grade[1][1] = "linha 1\nlinha 2".into();
    let mut ap = s.apresentacao().clone();
    let tabela = ap.slides[0].elementos.iter_mut().find(|e| e.tipo == Tipo::Tabela).unwrap();
    tabela.dados = featherslide_core::dados::gravar_tabela(&grade);
    let meio = tabela.x + tabela.largura * 0.7;
    featherslide_core::dados::mover_divisa(tabela, 0, meio, false);
    let baixo = tabela.y + tabela.altura * 0.5;
    featherslide_core::dados::mover_divisa(tabela, 0, baixo, true);
    let lida = pptx::ler(&pptx::gravar::gravar(&ap, "").unwrap().bytes).unwrap();
    let t = lida.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Tabela).expect("a tabela sumiu ao abrir");
    assert_eq!(featherslide_core::dados::ler_tabela(t), grade);
    assert!((t.largura - original.largura).abs() < 1.0 && (t.x - original.x).abs() < 1.0);
    let f = featherslide_core::dados::fracoes_colunas(t, 2);
    assert!((f[0] - 0.7).abs() < 0.001, "a largura das colunas volta: {f:?}");
    let l = featherslide_core::dados::fracoes_linhas(t);
    assert!((l[0] - 0.5).abs() < 0.001, "a altura das linhas volta: {l:?}");
    // Mesclagem 2×2 no canto: gridSpan/rowSpan na dona, hMerge/vMerge nas cobertas, e volta igual.
    let mut mesclada = grade.clone();
    assert!(featherslide_core::dados::mesclar(&mut mesclada, (1, 0), (2, 1)));
    let mut ap2 = ap.clone();
    ap2.slides[0].elementos.iter_mut().find(|e| e.tipo == Tipo::Tabela).unwrap().dados = featherslide_core::dados::gravar_tabela(&mesclada);
    let bytes = pptx::gravar::gravar(&ap2, "").unwrap().bytes;
    let lida = pptx::ler(&bytes).unwrap();
    let t = lida.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Tabela).unwrap();
    assert_eq!(featherslide_core::dados::ler_tabela(t), mesclada);
}

#[test]
fn pptx_hiperlink_e_ir_ao_slide_voltam_ao_abrir() {
    use featherslide_core::modelo::Tipo;
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    s.elemento_inserir(Tipo::Retangulo, Some([10.0, 10.0, 100.0, 50.0]), None).unwrap();
    s.elemento_inserir(Tipo::Elipse, Some([200.0, 10.0, 100.0, 50.0]), None).unwrap();
    let mut ap = s.apresentacao().clone();
    ap.slides.push(ap.slides[0].clone());
    let n = ap.slides[0].elementos.len();
    ap.slides[0].elementos[n - 2].link = "https://example.com/a?b=1&c=2".into();
    ap.slides[0].elementos[n - 1].destino = 2;
    // Link que o app não abriria (veio de um arquivo recebido) também não vai para o .pptx.
    ap.slides[1].elementos[n - 2].link = "javascript:alert(1)".into();
    let lida = pptx::ler(&pptx::gravar::gravar(&ap, "").unwrap().bytes).unwrap();
    let ret = lida.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Retangulo).unwrap();
    let eli = lida.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Elipse).unwrap();
    assert_eq!(ret.link, "https://example.com/a?b=1&c=2");
    assert_eq!((eli.destino, eli.link.as_str()), (2, ""));
    assert_eq!(lida.slides[1].elementos.iter().find(|e| e.tipo == Tipo::Retangulo).unwrap().link, "");
}

#[test]
fn odp_hiperlink_e_ir_ao_slide_viram_link_e_destino() {
    let ns = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:script="urn:oasis:names:tc:opendocument:xmlns:script:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0""#;
    let clique = |href: &str| format!(r#"<office:event-listeners><presentation:event-listener script:event-name="dom:click" presentation:action="show" xlink:href="{href}"/></office:event-listeners>"#);
    let conteudo = format!(
        r#"<office:document-content {ns}><office:body><office:presentation>
<draw:page draw:name="Capa"><draw:custom-shape svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="rectangle"/>{}</draw:custom-shape>
<draw:custom-shape svg:x="6cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="ellipse"/>{}</draw:custom-shape><draw:custom-shape svg:x="12cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="ooxml-roundRect"/></draw:custom-shape><draw:frame svg:x="1cm" svg:y="5cm" svg:width="8cm" svg:height="2cm"><table:table><table:table-column/><table:table-column/><table:table-row><table:table-cell><text:p>Mês</text:p></table:table-cell><table:table-cell table:number-columns-spanned="1"><text:p>Total</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell table:number-columns-repeated="2"><text:p>0</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell table:number-columns-spanned="2"><text:p>Soma</text:p></table:table-cell><table:covered-table-cell/></table:table-row></table:table><draw:image xlink:href="Pictures/TablePreview1.svm"/></draw:frame></draw:page>
<draw:page draw:name="Fim do tema"><draw:custom-shape svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="rectangle"/></draw:custom-shape></draw:page>
</office:presentation></office:body></office:document-content>"#,
        clique("https://example.com/"),
        clique("#Fim%20do%20tema"),
    );
    let ap = odp::ler(&zip(&[("mimetype", "application/vnd.oasis.opendocument.presentation"), ("content.xml", &conteudo)])).unwrap();
    let e = &ap.slides[0].elementos;
    assert_eq!((e[0].link.as_str(), e[0].destino), ("https://example.com/", 0));
    assert_eq!((e[1].link.as_str(), e[1].destino), ("", 2));
    assert_eq!(e[2].tipo, featherslide_core::modelo::Tipo::RetanguloArredondado, "ooxml-roundRect, do .pptx convertido pelo LibreOffice");
    let t = e.iter().find(|e| e.tipo == featherslide_core::modelo::Tipo::Tabela).expect("a tabela do .odp sumiu");
    assert_eq!(featherslide_core::dados::ler_tabela(t), vec![vec!["Mês".to_string(), "Total".into()], vec!["0".into(), "0".into()], vec!["Soma".into(), featherslide_core::dados::COBERTA_ESQ.into()]]);
    assert_eq!((ap.slides[1].elementos[0].link.as_str(), ap.slides[1].elementos[0].destino), ("", 0));
}

#[test]
fn odp_forma_girada_nao_some_e_volta_no_lugar() {
    let ns = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0""#;
    // 15° no sentido horário, como o LibreOffice grava: sem svg:x/svg:y, só o draw:transform.
    let conteudo = format!(
        r#"<office:document-content {ns}><office:body><office:presentation><draw:page draw:name="p1">
<draw:custom-shape svg:width="4cm" svg:height="2cm" draw:transform="rotate (-0.261799387799149) translate (3cm 1cm)"><draw:enhanced-geometry draw:type="rectangle"/></draw:custom-shape>
<draw:custom-shape svg:x="2.673033cm" svg:y="1.483564cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="rectangle"/></draw:custom-shape>
</draw:page></office:presentation></office:body></office:document-content>"#
    );
    let ap = odp::ler(&zip(&[("mimetype", "application/vnd.oasis.opendocument.presentation"), ("content.xml", &conteudo)])).unwrap();
    let e = &ap.slides[0].elementos;
    assert_eq!(e.len(), 2, "a forma girada sumiu");
    assert!((e[0].rotacao - 15.0).abs() < 0.01, "{}", e[0].rotacao);
    assert_eq!(e[1].rotacao, 0.0);
    assert!((e[0].x - e[1].x).abs() < 0.05 && (e[0].y - e[1].y).abs() < 0.05, "{:?} × {:?}", (e[0].x, e[0].y), (e[1].x, e[1].y));
}

#[test]
fn pptx_forma_livre_vira_caminho_e_degrade_vira_gradiente() {
    // Antes de 24/11/2026 toda `a:custGeom` virava um retângulo cheio por cima do slide.
    let cheia = r#"<p:sp><p:nvSpPr><p:cNvPr id="9" name="onda"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:custGeom><a:pathLst><a:path w="100" h="100"><a:moveTo><a:pt x="0" y="100"/></a:moveTo><a:cubicBezTo><a:pt x="0" y="0"/><a:pt x="100" y="0"/><a:pt x="100" y="100"/></a:cubicBezTo><a:close/></a:path></a:pathLst></a:custGeom><a:gradFill><a:gsLst><a:gs pos="0"><a:srgbClr val="0000FF"/></a:gs><a:gs pos="100000"><a:schemeClr val="accent1"/></a:gs></a:gsLst><a:lin ang="5400000"/></a:gradFill></p:spPr></p:sp>"#;
    let traco = r#"<p:sp><p:nvSpPr><p:cNvPr id="10" name="linha"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm flipH="1"><a:off x="0" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:custGeom><a:pathLst><a:path w="10" h="10" fill="none"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="10" y="5"/></a:lnTo></a:path></a:pathLst></a:custGeom><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill><a:ln w="12700"><a:solidFill><a:srgbClr val="000000"/></a:solidFill></a:ln></p:spPr></p:sp>"#;
    // Quarto de círculo com `a:arcTo` (de 180° a 270°): antes o arco sumia e o canto ficava reto.
    let arco = r#"<p:sp><p:nvSpPr><p:cNvPr id="11" name="arco"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1270000" cy="1270000"/></a:xfrm><a:custGeom><a:pathLst><a:path w="100" h="100"><a:moveTo><a:pt x="0" y="50"/></a:moveTo><a:arcTo wR="50" hR="50" stAng="10800000" swAng="5400000"/><a:lnTo><a:pt x="50" y="50"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></p:spPr></p:sp>"#;
    let mut z = zip::ZipArchive::new(Cursor::new(pptx_minimo())).unwrap();
    let mut partes = Vec::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut c = String::new();
        std::io::Read::read_to_string(&mut f, &mut c).unwrap();
        partes.push((f.name().to_string(), c.replace("</p:grpSp>\n</p:spTree>", &format!("</p:grpSp>{cheia}{traco}{arco}</p:spTree>"))));
    }
    let partes: Vec<(&str, &str)> = partes.iter().map(|(n, c)| (n.as_str(), c.as_str())).collect();
    let ap = pptx::ler(&zip(&partes)).unwrap();
    let livres: Vec<_> = ap.slides[0].elementos.iter().filter(|e| e.tipo == Tipo::Caminho).collect();
    assert_eq!(livres.len(), 3);
    let (onda, linha) = (livres[0], livres[1]);
    let k = 4.0 / 3.0 * (std::f64::consts::FRAC_PI_8).tan() * 0.5;
    let fim: Vec<&str> = livres[2].dados.lines().collect();
    assert_eq!(fim[2], "M 0 0.5");
    let c: Vec<f64> = fim[3].strip_prefix("C ").unwrap().split(' ').map(|v| v.parse().unwrap()).collect();
    let esperado = [0.0, 0.5 - k, 0.5 - k, 0.0, 0.5, 0.0];
    assert!(c.iter().zip(esperado).all(|(a, b)| (a - b).abs() < 1e-9), "{c:?}");
    assert_eq!(&fim[4..], ["L 0.5 0.5", "Z"]);
    assert_eq!(onda.dados, "SVG1\nnormal\nM 0 1\nC 0 0 1 0 1 1\nZ\n");
    let g = onda.gradiente.as_ref().expect("degradê");
    assert_eq!((g.angulo, g.pontos[0].cor.as_str(), g.pontos[1].cor.as_str()), (90.0, "#0000ff", "#ff0000"));
    assert_eq!(onda.preenchimento, "#0000ff");
    // Só traço: sem preenchimento; flipH espelha o caminho.
    assert_eq!(linha.preenchimento, "");
    assert_eq!(linha.dados, "SVG1\nnormal\nM 1 0\nL 0 0.5\n");
    // O desenho com degradê pinta a curva (o meio de baixo é cheio; o canto de cima, vazio).
    let q = featherslide_core::quadro::quadro(&ap.slides[0], (960.0, 540.0), 1, &Default::default(), false);
    let d = q.elementos.iter().find(|e| e.id == onda.id).unwrap();
    let (w, h, px) = featherslide_io::pdf::raster_forma(d).expect("raster da forma livre");
    let alfa = |x: u32, y: u32| px[((y * w + x) * 4 + 3) as usize];
    assert!(alfa(w / 2, h * 9 / 10) > 200);
    assert_eq!(alfa(2, 2), 0);
}

#[test]
fn pptx_le_entrelinha_e_caixa_alta() {
    // Antes de 24/11/2026 o título de entrelinha 90 % descia sobre o subtítulo e `cap="all"` saía em minúsculas.
    let mut z = zip::ZipArchive::new(Cursor::new(pptx_minimo())).unwrap();
    let mut partes = Vec::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut c = String::new();
        std::io::Read::read_to_string(&mut f, &mut c).unwrap();
        let c = c
            .replace(r#"<a:lvl1pPr algn="ctr">"#, r#"<a:lvl1pPr algn="ctr"><a:lnSpc><a:spcPct val="90000"/></a:lnSpc>"#)
            .replace(r#"<a:rPr lang="pt-BR"/><a:t>Título herdado"#, r#"<a:rPr lang="pt-BR" cap="all" spc="-150"/><a:t>Título herdado"#);
        partes.push((f.name().to_string(), c));
    }
    let partes: Vec<(&str, &str)> = partes.iter().map(|(n, c)| (n.as_str(), c.as_str())).collect();
    let ap = pptx::ler(&zip(&partes)).unwrap();
    let titulo = ap.slides[0].elementos.iter().find(|e| e.papel == Papel::Titulo).unwrap();
    assert_eq!(titulo.texto, "TÍTULO HERDADO");
    assert!((titulo.estilo.entrelinha - 1.08).abs() < 1e-4, "entrelinha {}", titulo.estilo.entrelinha);
    // `spc` -150 (centésimos de ponto) na escala do slide (1,33): desde 07/12 é lido — com a medida pela própria fonte
    // não abre mais buracos na palavra (antes ficava de fora por isso).
    assert!((titulo.espacamento_letras + 2.0).abs() < 0.01, "{}", titulo.espacamento_letras);
}

#[test]
fn pptx_gravado_leva_o_texto_encolhido_para_caber() {
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    let id = s.apresentacao().slides[0].elementos[0].id;
    let longo = "Um título comprido demais que não cabe na caixa do layout de jeito nenhum ".repeat(3);
    s.texto_definir(id, &longo).unwrap();
    let antes = s.apresentacao().slides[0].elementos[0].clone();
    let f = featherslide_core::quadro::escala_do_texto(&antes);
    assert!(f < 1.0, "o título encolhe no slide ({f})");
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    let lida = pptx::ler(&g.bytes).unwrap();
    let titulo = lida.slides[0].elementos.iter().find(|e| e.texto == longo).expect("título");
    assert!((titulo.estilo.tamanho - antes.estilo.tamanho * f).abs() < 0.2, "{} vs {}", titulo.estilo.tamanho, antes.estilo.tamanho * f);
}

#[test]
fn pptx_foto_com_cantos_arredondados_nao_sai_deslocada() {
    let pres = format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst><p:sldSz cx="9144000" cy="5143500"/></p:presentation>"#);
    let slide = format!(
        r#"<p:sld {NS}><p:cSld><p:spTree><p:pic><p:nvPicPr><p:cNvPr id="6" name="f"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId9"/><a:stretch/></p:blipFill><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="4064000" cy="2540000"/></a:xfrm><a:prstGeom prst="roundRect"><a:avLst><a:gd name="adj" fmla="val 5000"/></a:avLst></a:prstGeom></p:spPr></p:pic></p:spTree></p:cSld></p:sld>"#
    );
    let arq = zip(&[
        ("ppt/presentation.xml", &pres),
        ("ppt/_rels/presentation.xml.rels", &rels(&[("rId2", "slides/slide1.xml")])),
        ("ppt/slides/slide1.xml", &slide),
        ("ppt/slides/_rels/slide1.xml.rels", &rels(&[("rId9", "../media/f.png")])),
        ("ppt/media/f.png", "png"),
    ]);
    let ap = pptx::ler(&arq).unwrap();
    let foto = ap.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Imagem).expect("a foto");
    assert_eq!(foto.recorte, Tipo::RetanguloArredondado);
    // [deslocar x, deslocar y, zoom, raio]: o adj da forma é o raio, não um deslocamento.
    assert_eq!(foto.ajustes, vec![0.0, 0.0, 1.0, 0.05]);
}

#[test]
fn pptx_gravado_leva_o_fluxograma_com_setas() {
    // Em pé, deitado (as dobras começam em pé: o conector vai girado) e comprido (continua numa coluna ao lado).
    fluxograma_ida_e_volta("Início\nPago?\n  Não: Cobrar -> Pago?\nFim", false, [50.0, 50.0, 800.0, 440.0]);
    fluxograma_ida_e_volta("Início\nPago?\n  Não: Cobrar -> Pago?\nFim", true, [50.0, 50.0, 800.0, 440.0]);
    fluxograma_ida_e_volta("A\nB\nC\nD\nE\nF\nG\nH\nI\nJ", false, [50.0, 50.0, 800.0, 300.0]);
}

fn fluxograma_ida_e_volta(texto: &str, deitado: bool, area: [f32; 4]) {
    use featherslide_core::sessao::Sessao;
    let mut s = Sessao::default();
    s.slide_novo("em_branco").unwrap();
    s.fluxograma_previa(texto, deitado, None, None, area).unwrap();
    s.confirmar_previa();
    let caminhos: Vec<_> = s.apresentacao().slides[1].elementos.iter().filter(|e| e.tipo == Tipo::Caminho).cloned().collect();
    assert!(caminhos.len() >= 4);
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    assert_eq!(g.de_fora, 0, "os conectores não ficam de fora");
    let mut z = zip::ZipArchive::new(Cursor::new(g.bytes.clone())).unwrap();
    let mut slide = String::new();
    std::io::Read::read_to_string(&mut z.by_name("ppt/slides/slide2.xml").unwrap(), &mut slide).unwrap();
    assert_eq!(slide.matches("<a:tailEnd type=\"triangle\"/>").count(), caminhos.len(), "cada seta leva a ponta");
    // As setas de retas (reta, com uma ou duas dobras) vão como conector do PowerPoint, preso às formas pelos
    // lados certos: acompanha a forma arrastada.
    let conectores = slide.matches("<p:cxnSp>").count();
    assert_eq!(conectores, caminhos.len(), "{texto} deitado={deitado}");
    if texto.contains("Pago?") {
        assert!(slide.contains("bentConnector2") && slide.contains("bentConnector3"), "o Não e o laço de volta");
    }
    assert_eq!(slide.matches("<a:stCxn id=").count(), conectores);
    assert_eq!(slide.matches("<a:endCxn id=").count(), conectores);
    assert!(slide.contains(if deitado { r#"idx="3"/><a:endCxn"# } else { r#"idx="2"/><a:endCxn"# }), "sai do lado certo de um passo");
    assert!(!slide.contains('⟦'));
    for cxn in slide.split("Cxn id=\"").skip(1) {
        let id = &cxn[..cxn.find('"').unwrap()];
        assert!(slide.contains(&format!(r#"<p:cNvPr id="{id}" name="Forma"#)), "liga a uma forma que existe: {id}");
    }
    // Reabre: caminhos que passam pelos mesmos pontos (já com o giro do elemento), com a ponta.
    let lida = pptx::ler(&g.bytes).unwrap();
    let pontos = |e: &featherslide_core::modelo::Elemento| -> Vec<[f32; 2]> {
        let (c, (sen, cos)) = ([e.x + e.largura / 2.0, e.y + e.altura / 2.0], e.rotacao.to_radians().sin_cos());
        featherslide_core::vetores::decodificar(e).unwrap().1.iter().filter_map(|sg| match sg {
            featherslide_core::vetores::Segmento::M(p) | featherslide_core::vetores::Segmento::L(p) => {
                let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
                Some([c[0] + dx * cos - dy * sen, c[1] + dx * sen + dy * cos])
            }
            _ => None,
        }).collect()
    };
    // Todas voltam como caminho com a ponta (a reta com seta também: como linha, a ponta sumia).
    let livres: Vec<_> = lida.slides[1].elementos.iter().filter(|e| e.tipo == Tipo::Caminho).collect();
    assert_eq!(livres.len(), caminhos.len());
    assert_eq!(lida.slides[1].elementos.iter().filter(|e| e.tipo == Tipo::Linha).count(), 0);
    assert!(livres.iter().all(|e| e.dados.lines().any(|l| l == "#SETA")), "a ponta volta ao reabrir");
    // As retas entre passos alinhados voltam presas aos passos (`#CON`): arrastar o passo leva a seta.
    let presas: Vec<_> = livres.iter().filter(|e| e.dados.contains("#CON ")).collect();
    // Todas, as dobradas também; no fluxograma deitado o conector vai girado e volta preso do mesmo jeito.
    assert_eq!(presas.len(), livres.len(), "{texto} deitado={deitado}");
    let mut sessao = featherslide_core::sessao::Sessao::nova(lida.clone());
    sessao.slide_ir(1).unwrap();
    let alvo: u64 = presas[0].dados.lines().find(|l| l.starts_with("#CON ")).unwrap().split(' ').nth(2).unwrap().parse().unwrap();
    let antes = pontos(presas[0]);
    sessao.selecionar_por_id(alvo);
    sessao.selecao_mover(0.0, 30.0).unwrap();
    let depois = sessao.slide().elementos.iter().find(|e| e.id == presas[0].id).map(|e| pontos(e)).unwrap();
    assert!(depois[1][1] - antes[1][1] > 10.0, "a ponta seguiu o passo: {antes:?} → {depois:?}");
    for a in &caminhos {
        let pa = pontos(a);
        let perto = |p: &[f32; 2], q: &[f32; 2]| (p[0] - q[0]).abs() < 0.5 && (p[1] - q[1]).abs() < 0.5;
        assert!(livres.iter().any(|b| pontos(b).len() == pa.len() && pontos(b).iter().zip(&pa).all(|(p, q)| perto(p, q))), "{pa:?} em {:?}", livres.iter().map(|b| pontos(b)).collect::<Vec<_>>());
    }
}

/// Comentários dos slides vão ao `.pptx` (formato `p:cm`) e voltam ao abrir; o formato do
/// PowerPoint 365 (`p188:cm`, com resposta e "resolvido") também é lido.
#[test]
fn pptx_leva_e_traz_os_comentarios() {
    use featherslide_core::modelo::Comentario;
    let mut ap = featherslide_core::sessao::Sessao::default().apresentacao().clone();
    let c = |autor: &str, texto: &str, data: &str| Comentario { autor: autor.into(), texto: texto.into(), data: data.into(), resolvido: false };
    ap.slides[0].comentarios = vec![c("Ana Souza", "Trocar a foto <logo> & cor", "2026-12-04"), c("Bruno", "Ok", "2026-12-01T09:30:00"), c("Ana Souza", "Linha 1", "")];
    let g = pptx::gravar::gravar(&ap, "").unwrap();
    let lida = pptx::ler(&g.bytes).unwrap();
    let mut esperado = ap.slides[0].comentarios.clone();
    esperado[0].data = "2026-12-04T00:00:00".into();
    assert_eq!(lida.slides[0].comentarios, esperado);

    // O formato moderno: troca o comentário antigo por um `modernComment` com resposta.
    let mut z = zip::ZipArchive::new(Cursor::new(g.bytes)).unwrap();
    let mut saida = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let op = zip::write::SimpleFileOptions::default();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let nome = f.name().to_string();
        let mut b = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut b).unwrap();
        let (nome, b) = match nome.as_str() {
            "ppt/comments/comment1.xml" => ("ppt/comments/modernComment_100_1.xml".to_string(), r#"<p188:cmLst xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p188="http://schemas.microsoft.com/office/powerpoint/2018/8/main"><p188:cm id="{1}" authorId="{A}" created="2026-11-30T08:00:00.123" status="resolved"><p188:replyLst><p188:reply id="{2}" authorId="{B}"><p188:txBody><a:bodyPr/><a:p><a:r><a:t>Feito</a:t></a:r></a:p></p188:txBody></p188:reply></p188:replyLst><p188:txBody><a:bodyPr/><a:p><a:r><a:t>Rever </a:t></a:r><a:r><a:t>o título</a:t></a:r></a:p><a:p><a:r><a:t>e a data</a:t></a:r></a:p></p188:txBody></p188:cm></p188:cmLst>"#.as_bytes().to_vec()),
            "ppt/slides/_rels/slide1.xml.rels" => (nome, String::from_utf8(b).unwrap().replace("comments/comment1.xml", "comments/modernComment_100_1.xml").into_bytes()),
            _ => (nome, b),
        };
        saida.start_file(nome, op).unwrap();
        std::io::Write::write_all(&mut saida, &b).unwrap();
    }
    saida.start_file("ppt/authors.xml", op).unwrap();
    std::io::Write::write_all(&mut saida, br#"<p188:authorLst xmlns:p188="http://schemas.microsoft.com/office/powerpoint/2018/8/main"><p188:author id="{A}" name="Carla"/><p188:author id="{B}" name="Davi"/></p188:authorLst>"#).unwrap();
    let bytes = saida.finish().unwrap().into_inner();
    let lida = pptx::ler(&bytes).unwrap();
    let r = |autor: &str, texto: &str, data: &str| Comentario { autor: autor.into(), texto: texto.into(), data: data.into(), resolvido: true };
    assert_eq!(lida.slides[0].comentarios, vec![r("Carla", "Rever o título\ne a data", "2026-11-30T08:00:00"), r("Davi", "Feito", "")]);
}

/// Comentários do Impress (`officeooo:annotation`, como o LibreOffice grava) viram comentários do slide.
#[test]
fn odp_le_os_comentarios() {
    let conteudo = r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:x="http://openoffice.org/2009/office"><office:body><office:presentation>
<draw:page draw:name="Capa"><x:annotation><dc:creator>Ana Souza</dc:creator><meta:creator-initials>AS</meta:creator-initials><dc:date>2026-12-01T10:00:00</dc:date><text:p>Trocar a foto</text:p><text:p>e o título</text:p></x:annotation><x:annotation><dc:creator>Bruno</dc:creator><text:p/></x:annotation></draw:page>
</office:presentation></office:body></office:document-content>"#;
    let ap = odp::ler(&zip(&[("mimetype", "application/vnd.oasis.opendocument.presentation"), ("content.xml", conteudo)])).unwrap();
    let c = &ap.slides[0].comentarios;
    assert_eq!(c.len(), 1, "o vazio não entra: {c:?}");
    assert_eq!((c[0].autor.as_str(), c[0].texto.as_str(), c[0].data.as_str()), ("Ana Souza", "Trocar a foto\ne o título", "2026-12-01T10:00:00"));
}

/// Forma espelhada vai ao `.pptx` como `flipH`/`flipV` e volta espelhada (antes só a linha voltava).
#[test]
fn pptx_leva_e_traz_a_forma_espelhada() {
    let mut s = featherslide_core::sessao::Sessao::default();
    s.slide_novo("em_branco").unwrap();
    s.elemento_inserir(Tipo::Seta, Some([100.0, 100.0, 300.0, 150.0]), None).unwrap();
    s.selecao_espelhar(true).unwrap();
    s.selecao_espelhar(false).unwrap();
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    let lida = pptx::ler(&g.bytes).unwrap();
    let e = lida.slides[1].elementos.iter().find(|e| e.tipo == Tipo::Seta).expect("a seta volta");
    assert!((e.x - 400.0).abs() < 0.1 && (e.largura + 300.0).abs() < 0.1, "{} {}", e.x, e.largura);
    assert!((e.y - 250.0).abs() < 0.1 && (e.altura + 150.0).abs() < 0.1, "{} {}", e.y, e.altura);
}

/// O diagrama cuja letra encolhe vai ao `.pptx` com a mesma fração em todas as formas (como na tela).
#[test]
fn pptx_leva_a_letra_igual_do_diagrama() {
    use featherslide_core::diagramas::Categoria;
    let mut s = featherslide_core::sessao::Sessao::default();
    s.slide_novo("em_branco").unwrap();
    s.diagrama_inserir(Categoria::Processos).unwrap();
    s.selecionar_tudo();
    s.diagrama_acrescentar("Um item com um texto bem mais comprido que os outros").unwrap();
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    let mut z = zip::ZipArchive::new(Cursor::new(g.bytes)).unwrap();
    let mut slide = String::new();
    std::io::Read::read_to_string(&mut z.by_name("ppt/slides/slide2.xml").unwrap(), &mut slide).unwrap();
    let fracoes: Vec<&str> = slide.split("fontScale=\"").skip(1).map(|r| r.split('"').next().unwrap()).collect();
    assert!(fracoes.len() >= 5, "todas as formas encolhem: {fracoes:?}");
    assert!(fracoes.windows(2).all(|w| w[0] == w[1]), "a mesma fração: {fracoes:?}");
}

/// Forma espelhada do Impress (`draw:mirror-*`) e a seta para a esquerda abrem viradas.
#[test]
fn odp_le_formas_espelhadas() {
    let conteudo = r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"><office:body><office:presentation>
<draw:page draw:name="Capa"><draw:custom-shape svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="left-arrow"/></draw:custom-shape><draw:custom-shape svg:x="6cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="right-arrow" draw:mirror-horizontal="true" draw:mirror-vertical="true"/></draw:custom-shape><draw:custom-shape svg:x="12cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="right-arrow"/></draw:custom-shape></draw:page>
</office:presentation></office:body></office:document-content>"#;
    let ap = odp::ler(&zip(&[("mimetype", "application/vnd.oasis.opendocument.presentation"), ("content.xml", conteudo)])).unwrap();
    let e = &ap.slides[0].elementos;
    assert!(e[0].largura < 0.0 && e[0].altura > 0.0, "a seta para a esquerda aponta para a esquerda");
    assert!(e[1].largura < 0.0 && e[1].altura < 0.0, "espelhada nos dois sentidos");
    assert!(e[2].largura > 0.0, "a comum fica como está");
    let visivel = featherslide_core::escala::visivel([e[0].x, e[0].y, e[0].largura, e[0].altura]);
    assert!((visivel[2] - e[2].largura).abs() < 0.01 && visivel[0] < e[2].x, "mesmo tamanho, à esquerda: {visivel:?}");
}

/// Como o LibreOffice grava um fluxograma: setas presas (reta e dobrada) voltam presas às formas pela rota do
/// fluxograma; o losango volta losango; o texto solto volta caixa de texto; o efeito apontado para cada
/// parágrafo da caixa volta "por parágrafo".
#[test]
fn odp_setas_presas_losango_e_animacao_por_paragrafo() {
    use featherslide_core::modelo::TipoAnimacao;
    let conteudo = r#"<office:document-content xmlns:office="o" xmlns:draw="d" xmlns:svg="v" xmlns:text="t" xmlns:anim="a" xmlns:smil="s" xmlns:presentation="p" xmlns:xml="x"><office:body><office:presentation>
<draw:page draw:name="Fluxo">
<draw:custom-shape draw:id="A" svg:x="2cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="ooxml-rect"/></draw:custom-shape>
<draw:custom-shape draw:id="B" svg:x="10cm" svg:y="6cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="ooxml-diamond"/></draw:custom-shape>
<draw:custom-shape draw:id="C" svg:x="2cm" svg:y="5cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry draw:type="ooxml-rect"/></draw:custom-shape>
<draw:connector draw:type="line" svg:x1="4cm" svg:y1="3cm" svg:x2="4cm" svg:y2="5cm" draw:start-shape="A" draw:end-shape="C" svg:d="M4000 3000v2000"/>
<draw:connector svg:x1="6cm" svg:y1="2cm" svg:x2="12cm" svg:y2="6cm" draw:start-shape="A" draw:end-shape="B" svg:d="M6000 2000h6000v4000"/>
<draw:connector svg:x1="2cm" svg:y1="2cm" svg:x2="10cm" svg:y2="7cm" draw:start-shape="A" draw:end-shape="B" svg:d="M2000 2000h-1000v5000h9000"/>
<draw:custom-shape svg:x="16cm" svg:y="1cm" svg:width="8cm" svg:height="4cm"><text:p xml:id="p1">um</text:p><text:p xml:id="p2">dois</text:p><draw:enhanced-geometry draw:type="ooxml-rect"/></draw:custom-shape>
<anim:par presentation:node-type="timing-root"><anim:seq presentation:node-type="main-sequence"><anim:par smil:begin="next"><anim:par smil:begin="0s">
<anim:par smil:begin="0s" presentation:node-type="on-click" presentation:preset-class="entrance" presentation:preset-id="ooo-entrance-fly-in" presentation:preset-sub-type="from-bottom"><anim:animate smil:dur="0.8s" smil:targetElement="p1" anim:sub-item="text"/></anim:par>
<anim:par smil:begin="0s" presentation:node-type="after-previous" presentation:preset-class="entrance" presentation:preset-id="ooo-entrance-fly-in" presentation:preset-sub-type="from-bottom"><anim:animate smil:dur="0.8s" smil:targetElement="p2" anim:sub-item="text"/></anim:par>
</anim:par></anim:par></anim:seq></anim:par>
</draw:page></office:presentation></office:body></office:document-content>"#;
    let ap = odp::ler(&zip(&[("mimetype", "application/vnd.oasis.opendocument.presentation"), ("content.xml", conteudo)])).unwrap();
    let e = &ap.slides[0].elementos;
    let tipos: Vec<Tipo> = e.iter().map(|e| e.tipo).collect();
    assert_eq!(tipos, vec![Tipo::Retangulo, Tipo::Losango, Tipo::Retangulo, Tipo::Caminho, Tipo::Caminho, Tipo::Caminho, Tipo::Texto]);
    let con = |i: usize| e[i].dados.lines().find(|l| l.starts_with("#CON ")).map(str::to_string);
    let (a, b, c) = (e[0].id, e[1].id, e[2].id);
    assert_eq!(con(3), Some(format!("#CON {a} {c} reto")), "a reta, presa");
    assert_eq!(con(4), Some(format!("#CON {a} {b} fluxo")), "a dobrada que a nossa rota refaz, presa");
    assert_eq!(con(5), None, "a dobrada por outro caminho fica solta, no desenho do arquivo");
    assert_eq!(featherslide_core::vetores::decodificar(&e[5]).unwrap().1.len(), 4, "os quatro pontos do arquivo");
    let t = &e[6].animacao;
    assert!(t.tipo == TipoAnimacao::Voar && t.por_paragrafo && (t.duracao - 0.8).abs() < 1e-6, "{t:?}");
}

/// As fontes embutidas do documento vão ao `.pptx` exportado (`.fntdata` EOT) e voltam ao abrir.
#[test]
fn pptx_gravado_leva_as_fontes_embutidas() {
    use featherslide_core::modelo::FonteEmbutida;
    let mut ap = featherslide_core::sessao::Sessao::default().apresentacao().clone();
    let ttf = |n: &str| std::fs::read(format!("{}/../../assets/fontes/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    ap.fontes = vec![FonteEmbutida { nome: "Liberation Sans".into(), regular: Some(ttf("LiberationSans-Regular.ttf").into()), negrito: Some(ttf("LiberationSans-Bold.ttf").into()), italico: None, negrito_italico: None }];
    let g = pptx::gravar::gravar(&ap, "").unwrap();
    let lida = pptx::ler(&g.bytes).unwrap();
    assert_eq!(lida.fontes, ap.fontes);
    let mut z = zip::ZipArchive::new(Cursor::new(g.bytes)).unwrap();
    let mut pres = String::new();
    std::io::Read::read_to_string(&mut z.by_name("ppt/presentation.xml").unwrap(), &mut pres).unwrap();
    assert!(pres.contains(r#"embedTrueTypeFonts="1""#) && pres.contains(r#"<p:font typeface="Liberation Sans"/><p:regular r:id="#));
    // Sem fontes, nada muda no arquivo.
    ap.fontes.clear();
    let g = pptx::gravar::gravar(&ap, "").unwrap();
    assert!(zip::ZipArchive::new(Cursor::new(g.bytes)).unwrap().file_names().all(|n| !n.starts_with("ppt/fonts/")));
}

/// Seta reta do PowerPoint (`straightConnector1` com ponta) abre com a ponta — como linha, ela sumia; ponta só no
/// começo (`headEnd`) fica no começo; linha sem ponta continua linha.
#[test]
fn pptx_seta_reta_abre_com_a_ponta() {
    let cxn = |id: u32, flip: &str, pontas: &str| format!(r#"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id="{id}" name="c"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr><a:xfrm{flip}><a:off x="0" y="0"/><a:ext cx="1270000" cy="635000"/></a:xfrm><a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom><a:ln w="12700"><a:solidFill><a:srgbClr val="000000"/></a:solidFill>{pontas}</a:ln></p:spPr></p:cxnSp>"#);
    let formas = cxn(20, "", r#"<a:tailEnd type="triangle"/>"#) + &cxn(21, r#" flipH="1""#, r#"<a:headEnd type="arrow"/>"#) + &cxn(22, "", "");
    let mut z = zip::ZipArchive::new(Cursor::new(pptx_minimo())).unwrap();
    let mut partes = Vec::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut c = String::new();
        std::io::Read::read_to_string(&mut f, &mut c).unwrap();
        partes.push((f.name().to_string(), c.replace("</p:grpSp>\n</p:spTree>", &format!("</p:grpSp>{formas}</p:spTree>"))));
    }
    let partes: Vec<(&str, &str)> = partes.iter().map(|(n, c)| (n.as_str(), c.as_str())).collect();
    let ap = pptx::ler(&zip(&partes)).unwrap();
    let els = &ap.slides[0].elementos;
    let setas: Vec<_> = els.iter().filter(|e| e.tipo == Tipo::Caminho).collect();
    assert_eq!(setas.len(), 2);
    assert!(setas.iter().all(|e| e.dados.contains("#SETA")));
    // Da esquerda em cima à direita embaixo, a ponta no fim.
    assert!(setas[0].dados.contains("M 0 0\nL 1 1\n"), "{}", setas[0].dados);
    // Virada (`flipH`) e com a ponta no começo: vai do começo do traço (direita em cima) ao fim, ao contrário.
    assert!(setas[1].dados.contains("M 0 1\nL 1 0\n"), "{}", setas[1].dados);
    assert_eq!(els.iter().filter(|e| e.tipo == Tipo::Linha).count(), 1);
}

/// O espaçamento entre letras (`spc`) vai ao `.pptx` e volta ao abrir (o rótulo "T É C N I C O" saía colado).
#[test]
fn pptx_leva_e_traz_o_espacamento_entre_letras() {
    let mut s = featherslide_core::sessao::Sessao::default();
    s.elemento_inserir(Tipo::Texto, None, None).unwrap();
    let e = s.slide_mut().elementos.last_mut().unwrap();
    (e.texto, e.espacamento_letras) = ("TÉCNICO".into(), 3.0);
    let g = pptx::gravar::gravar(s.apresentacao(), "").unwrap();
    let lida = pptx::ler(&g.bytes).unwrap();
    let e = lida.slides[0].elementos.iter().find(|e| e.texto == "TÉCNICO").unwrap();
    assert!((e.espacamento_letras - 3.0).abs() < 0.05, "{}", e.espacamento_letras);
    assert!(lida.slides[0].elementos.iter().filter(|e| e.texto != "TÉCNICO").all(|e| e.espacamento_letras == 0.0));
}

/// As cores das séries (e das fatias da pizza) vão ao `.pptx` e voltam ao abrir; sem cor, a paleta de sempre.
#[test]
fn pptx_leva_e_traz_as_cores_do_grafico() {
    use featherslide_core::dados::{gravar_grafico, grafico_exemplo, ler_grafico};
    for (tipo, cores) in [("colunas", vec!["#00843d".to_string(), "#ffc82f".to_string()]), ("pizza", vec!["#00843d".into(), String::new(), "#ffc82f".into()])] {
        let mut s = featherslide_core::sessao::Sessao::default();
        let mut g = grafico_exemplo(tipo);
        g.cores = cores.clone();
        s.slide_mut().elementos.push(featherslide_core::modelo::Elemento { id: 900, tipo: Tipo::Grafico, largura: 400.0, altura: 300.0, dados: gravar_grafico(&g), ..Default::default() });
        let lido = pptx::ler(&pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes).unwrap();
        let e = lido.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Grafico).unwrap();
        let volta = ler_grafico(e);
        // O que não tinha cor vai com a da paleta: volta preenchido, as escolhidas ficam iguais.
        for (i, c) in cores.iter().enumerate().filter(|(_, c)| !c.is_empty()) {
            assert_eq!(&volta.cores[i], c, "{tipo} {:?}", volta.cores);
        }
        // E o desenho usa a cor do arquivo.
        let prims = featherslide_core::dados::primitivas_grafico(e);
        assert!(format!("{prims:?}").contains("#00843d"), "{tipo}");
    }
    // Gráfico antigo (sem o 3º campo): sem cores, e grava igual a antes.
    let g = grafico_exemplo("colunas");
    assert!(g.cores.is_empty() && !gravar_grafico(&g).contains(';'));
}

/// As opções de estilo da tabela (`a:tblPr`: faixas, 1ª coluna, totais) e a letra das células voltam ao abrir.
/// Antes, tabela sem `bandRow` abria com linhas alternadas e a letra das células caía na padrão.
#[test]
fn pptx_tabela_volta_com_as_opcoes_e_a_fonte() {
    use featherslide_core::dados::{gravar_tabela, opcoes_tabela};
    let mut s = featherslide_core::sessao::Sessao::default();
    let mut e = featherslide_core::modelo::Elemento { id: 900, tipo: Tipo::Tabela, largura: 400.0, altura: 120.0, ajustes: vec![0.0, 1.0, 0.0], dados: gravar_tabela(&vec![vec!["A".into(), "B".into()], vec!["1".into(), "2".into()]]), ..Default::default() };
    e.estilo.fonte = "Barlow".into();
    s.slide_mut().elementos.push(e);
    let lido = pptx::ler(&pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes).unwrap();
    let t = lido.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Tabela).unwrap();
    assert_eq!(opcoes_tabela(t), [false, true, false]);
    assert_eq!(t.estilo.fonte, "Barlow");
}

/// Um `.pptx` de um slide com `formas` soltas no `p:spTree` e `padrao` como `p:defaultTextStyle` da apresentação;
/// tema com Georgia no corpo e o `otherStyle` do mestre apontando para ela.
fn pptx_com_formas_soltas(padrao: &str, formas: &str) -> Vec<u8> {
    let pres = format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst><p:sldSz cx="9144000" cy="6858000"/>{padrao}</p:presentation>"#);
    let tema = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:themeElements><a:clrScheme name="x"><a:dk1><a:srgbClr val="111111"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1></a:clrScheme><a:fontScheme name="f"><a:majorFont><a:latin typeface="Trebuchet MS"/></a:majorFont><a:minorFont><a:latin typeface="Georgia"/></a:minorFont></a:fontScheme></a:themeElements></a:theme>"#;
    let mestre = format!(r#"<p:sldMaster {NS}><p:cSld><p:spTree/></p:cSld><p:clrMap bg1="lt1" tx1="dk1"/><p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle><a:lvl1pPr><a:defRPr sz="1800"><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl1pPr></p:otherStyle></p:txStyles></p:sldMaster>"#);
    let layout = format!(r#"<p:sldLayout {NS}><p:cSld><p:spTree/></p:cSld></p:sldLayout>"#);
    let slide = format!(r#"<p:sld {NS}><p:cSld><p:spTree>{formas}</p:spTree></p:cSld></p:sld>"#);
    zip(&[
        ("ppt/presentation.xml", &pres),
        ("ppt/_rels/presentation.xml.rels", &rels(&[("rId1", "slideMasters/slideMaster1.xml"), ("rId2", "slides/slide1.xml")])),
        ("ppt/slides/slide1.xml", &slide),
        ("ppt/slides/_rels/slide1.xml.rels", &rels(&[("rId1", "../slideLayouts/slideLayout1.xml")])),
        ("ppt/slideLayouts/slideLayout1.xml", &layout),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels", &rels(&[("rId1", "../slideMasters/slideMaster1.xml")])),
        ("ppt/slideMasters/slideMaster1.xml", &mestre),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels", &rels(&[("rId1", "../theme/theme1.xml")])),
        ("ppt/theme/theme1.xml", tema),
    ])
}

fn caixa_solta(id: u32, y: u32, paragrafo: &str) -> String {
    format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="c{id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="600000" y="{y}"/><a:ext cx="8000000" cy="1000000"/></a:xfrm><a:prstGeom prst="rect"/></p:spPr><p:txBody><a:bodyPr/><a:p>{paragrafo}</a:p></p:txBody></p:sp>"#)
}

/// A caixa de texto solta (sem `p:ph`) segue o `p:defaultTextStyle` da apresentação, como no LibreOffice: no
/// "aula" ele diz Arial e o `otherStyle` do mestre aponta a fonte do tema (Georgia), que saía no lugar.
#[test]
fn pptx_caixa_solta_usa_o_estilo_padrao_da_apresentacao() {
    let padrao = r#"<p:defaultTextStyle><a:lvl1pPr><a:defRPr sz="1400"><a:latin typeface="Arial"/></a:defRPr></a:lvl1pPr></p:defaultTextStyle>"#;
    let ap = pptx::ler(&pptx_com_formas_soltas(padrao, &caixa_solta(3, 2_000_000, r#"<a:r><a:rPr lang="pt-BR"/><a:t>Caixa solta</a:t></a:r>"#))).unwrap();
    let e = ap.slides[0].elementos.iter().find(|e| e.texto == "Caixa solta").unwrap();
    assert_eq!(e.estilo.fonte, "Arial");
}

/// Um campo sozinho (`a:fld`, o número do slide desenhado no layout) leva o tamanho dele, não o padrão.
#[test]
fn pptx_campo_sozinho_leva_o_proprio_tamanho() {
    let ap = pptx::ler(&pptx_com_formas_soltas("", &caixa_solta(3, 2_000_000, r#"<a:fld id="{1}" type="slidenum"><a:rPr lang="pt-BR" sz="900"/><a:t>1</a:t></a:fld>"#))).unwrap();
    let e = ap.slides[0].elementos.iter().find(|e| e.texto == "1").unwrap();
    assert!((e.estilo.tamanho - 9.0).abs() < 0.2, "{}", e.estilo.tamanho);
}

/// A quebra de linha dentro do parágrafo (`a:br`) continua o parágrafo: abre como `QUEBRA_DE_LINHA`, a linha de
/// baixo não ganha o espaço entre parágrafos (o "aula" saía com as linhas espalhadas) e volta ao `.pptx` como `a:br`.
#[test]
fn pptx_quebra_de_linha_continua_o_paragrafo() {
    use featherslide_core::quadro::{self, Dicas, QUEBRA_DE_LINHA};
    let par = r#"<a:pPr><a:spcAft><a:spcPts val="2000"/></a:spcAft></a:pPr><a:r><a:rPr lang="pt-BR"/><a:t>linha um</a:t></a:r><a:br><a:rPr lang="pt-BR"/></a:br><a:r><a:rPr lang="pt-BR"/><a:t>linha dois</a:t></a:r>"#;
    let ap = pptx::ler(&pptx_com_formas_soltas("", &caixa_solta(3, 2_000_000, par))).unwrap();
    let e = ap.slides[0].elementos.iter().find(|e| e.texto.starts_with("linha um")).unwrap();
    assert_eq!(e.texto, format!("linha um{QUEBRA_DE_LINHA}linha dois"));
    let q = quadro::quadro(&ap.slides[0], (960.0, 720.0), 1, &Dicas::default(), true);
    let d = q.elementos.iter().find(|d| d.id == e.id).unwrap();
    assert_eq!(d.linhas.len(), 2);
    // Uma entrelinha só entre elas, sem os 20 pt de depois do parágrafo.
    assert!(d.linhas[1].y - d.linhas[0].y < d.tamanho * 1.5, "{} {}", d.linhas[0].y, d.linhas[1].y);
    assert_eq!(d.linhas[0].paragrafo, d.linhas[1].paragrafo);
    let de_volta = pptx::ler(&pptx::gravar::gravar(&ap, "").unwrap().bytes).unwrap();
    assert!(de_volta.slides[0].elementos.iter().any(|x| x.texto == e.texto));
}

/// Colunas de uma série só com uma cor por barra (`c:dPt`, o gráfico do "petro") abrem, desenham e voltam assim.
#[test]
fn pptx_colunas_com_cor_por_barra() {
    use featherslide_core::dados::{gravar_grafico, ler_grafico, primitivas_grafico, Grafico, Primitiva};
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let cores = vec!["#00843d".to_string(), "#ffc82f".into(), "#123456".into()];
    let g = Grafico { tipo: "colunas".into(), titulo: String::new(), grade: vec![s(&["", "Valor"]), s(&["A", "1"]), s(&["B", "2"]), s(&["C", "3"])], cores: cores.clone() };
    let mut sessao = featherslide_core::sessao::Sessao::default();
    sessao.slide_mut().elementos.push(featherslide_core::modelo::Elemento { id: 900, tipo: Tipo::Grafico, largura: 400.0, altura: 300.0, dados: gravar_grafico(&g), ..Default::default() });
    let lido = pptx::ler(&pptx::gravar::gravar(sessao.apresentacao(), "").unwrap().bytes).unwrap();
    let e = lido.slides[0].elementos.iter().find(|e| e.tipo == Tipo::Grafico).unwrap();
    assert_eq!(ler_grafico(e).cores, cores);
    // Cada barra na sua cor.
    for c in &cores {
        assert!(primitivas_grafico(e).iter().any(|p| matches!(p, Primitiva::Ret { preenchimento, .. } if preenchimento == c)), "{c}");
    }
    // O SVG exportado (motor comum) também pinta cada barra na sua cor.
    let svg = featherslide_io::grafico_compartilhado::converter_elemento(e).unwrap().exportar_svg().unwrap();
    for c in &cores {
        assert!(svg.contains(c.as_str()), "{c} fora do SVG");
    }
}

/// Anotação com quebra de linha (`a:br`) abre com `\n`: as anotações são texto simples e o gravador separa só por
/// `\n` (o caractere de quebra iria para dentro do texto no PowerPoint).
#[test]
fn pptx_anotacao_com_quebra_de_linha_abre_com_enter() {
    use std::io::Read;
    let mut s = featherslide_core::sessao::Sessao::default();
    s.notas_definir("um\ndois").unwrap();
    let bytes = pptx::gravar::gravar(s.apresentacao(), "").unwrap().bytes;
    // Troca a separação dos dois parágrafos da anotação por um `a:br` no mesmo parágrafo.
    let mut a = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut trocou = false;
    for i in 0..a.len() {
        let mut f = a.by_index(i).unwrap();
        let nome = f.name().to_string();
        let mut v = Vec::new();
        f.read_to_end(&mut v).unwrap();
        if nome.starts_with("ppt/notesSlides/") && nome.ends_with(".xml") {
            let t = String::from_utf8(v).unwrap();
            let novo = t.replacen("um</a:t></a:r></a:p><a:p><a:r>", "um</a:t></a:r><a:br/><a:r>", 1);
            trocou = novo != t;
            v = novo.into_bytes();
        }
        z.start_file(nome, SimpleFileOptions::default()).unwrap();
        z.write_all(&v).unwrap();
    }
    assert!(trocou, "o formato da anotação gravada mudou");
    let ap = pptx::ler(&z.finish().unwrap().into_inner()).unwrap();
    assert_eq!(ap.slides[0].notas, "um\ndois");
}
