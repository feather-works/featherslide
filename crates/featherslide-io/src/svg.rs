//! Importação SVG vetorial local. Recursos sem equivalente editável são recusados explicitamente.
use featherslide_core::modelo::{Elemento, Tipo};
use usvg::{tiny_skia_path::PathSegment, Node, Paint};

#[derive(Clone, Debug)]
pub struct Desenho {
    pub tamanho: [f32; 2],
    pub elementos: Vec<Elemento>,
}

/// Desativa qualquer resolução de arquivos externos. Nunca busca recursos na rede.
pub fn importar(bytes: &[u8]) -> Result<Desenho, String> {
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("SVG excede 8 MB.".into());
    }
    validar_xml(bytes)?;
    let opcoes = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            resolve_data: Box::new(|_, _, _| None),
        },
        ..Default::default()
    };
    let arvore = usvg::Tree::from_data(bytes, &opcoes).map_err(|e| format!("SVG inválido: {e}"))?;
    let tamanho = [arvore.size().width(), arvore.size().height()];
    let mut elementos = Vec::new();
    ler_grupo(arvore.root(), &mut elementos)?;
    if elementos.is_empty() {
        return Err("SVG sem caminhos vetoriais visíveis.".into());
    }
    Ok(Desenho { tamanho, elementos })
}

fn validar_xml(bytes: &[u8]) -> Result<(), String> {
    use quick_xml::{events::Event, Reader};
    let mut leitor = Reader::from_reader(bytes);
    let mut numero = 0;
    loop {
        match leitor
            .read_event()
            .map_err(|e| format!("XML inválido: {e}"))?
        {
            Event::Start(e) | Event::Empty(e) => {
                numero += 1;
                if numero > 20_000 {
                    return Err("SVG tem elementos demais.".into());
                }
                let nome = e.local_name();
                if !matches!(
                    nome.as_ref(),
                    "svg"
                        | "g"
                        | "path"
                        | "rect"
                        | "circle"
                        | "ellipse"
                        | "polygon"
                        | "polyline"
                        | "line"
                        | "defs"
                        | "use"
                        | "symbol"
                        | "title"
                        | "desc"
                        | "style"
                        | "metadata"
                ) {
                    return Err(format!(
                        "Recurso SVG ainda sem conversão editável: {}.",
                        nome.as_ref()
                    ));
                }
            }
            Event::DocType(_) => return Err("SVG com DTD não é aceito.".into()),
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(())
}

fn ler_grupo(grupo: &usvg::Group, elementos: &mut Vec<Elemento>) -> Result<(), String> {
    if grupo.clip_path().is_some()
        || grupo.mask().is_some()
        || !grupo.filters().is_empty()
        || grupo.opacity().get() != 1.0
    {
        return Err(
            "Máscaras, recortes, filtros e opacidade de grupo ainda não são convertíveis.".into(),
        );
    }
    for no in grupo.children() {
        match no {
            Node::Group(g) => ler_grupo(g, elementos)?,
            Node::Path(p) if p.is_visible() => {
                if elementos.len() >= 10_000 {
                    return Err("SVG excede 10.000 caminhos.".into());
                }
                elementos.push(ler_caminho(p)?);
            }
            Node::Path(_) => {}
            _ => {
                return Err(
                    "SVG contém uma imagem ou texto que precisa ser convertido em caminhos.".into(),
                )
            }
        }
    }
    Ok(())
}

fn cor(paint: &Paint, opacidade: f32) -> Result<String, String> {
    let Paint::Color(c) = paint else {
        return Err("Gradientes e padrões ainda não têm edição vetorial.".into());
    };
    Ok(format!(
        "#{:02x}{:02x}{:02x}{:02x}",
        c.red,
        c.green,
        c.blue,
        (opacidade * 255.0).round() as u8
    ))
}

fn ler_caminho(p: &usvg::Path) -> Result<Elemento, String> {
    let caminho = p
        .data()
        .clone()
        .transform(p.abs_transform())
        .ok_or("Transformação SVG inválida.")?;
    let caixa = caminho.bounds();
    let (w, h) = (caixa.width().max(0.001), caixa.height().max(0.001));
    let ponto = |p: usvg::tiny_skia_path::Point| {
        format!("{} {}", (p.x - caixa.x()) / w, (p.y - caixa.y()) / h)
    };
    let par = p
        .fill()
        .is_some_and(|f| f.rule() == usvg::FillRule::EvenOdd);
    let mut dados = format!("SVG1\n{}\n", if par { "par" } else { "normal" });
    for s in caminho.segments() {
        let linha = match s {
            PathSegment::MoveTo(p) => format!("M {}", ponto(p)),
            PathSegment::LineTo(p) => format!("L {}", ponto(p)),
            PathSegment::QuadTo(a, b) => format!("Q {} {}", ponto(a), ponto(b)),
            PathSegment::CubicTo(a, b, c) => format!("C {} {} {}", ponto(a), ponto(b), ponto(c)),
            PathSegment::Close => "Z".into(),
        };
        dados.push_str(&linha);
        dados.push('\n');
    }
    let preenchimento = p
        .fill()
        .map(|f| cor(f.paint(), f.opacity().get()))
        .transpose()?
        .unwrap_or_default();
    let mut contorno = String::new();
    let mut espessura = 0.0;
    if let Some(s) = p.stroke() {
        if s.dasharray().is_some()
            || s.linecap() != usvg::LineCap::Butt
            || s.linejoin() != usvg::LineJoin::Miter
        {
            return Err(
                "Traços tracejados e pontas/junções especiais ainda não são convertíveis.".into(),
            );
        }
        contorno = cor(s.paint(), s.opacity().get())?;
        let t = p.abs_transform();
        let sx = t.sx.hypot(t.ky);
        let sy = t.kx.hypot(t.sy);
        if (sx - sy).abs() > 0.0001 {
            return Err("Contorno com escala não uniforme ainda não é convertível.".into());
        }
        espessura = s.width().get() * sx;
    }
    Ok(Elemento {
        tipo: Tipo::Caminho,
        x: caixa.x(),
        y: caixa.y(),
        largura: w,
        altura: h,
        dados,
        preenchimento,
        contorno,
        espessura,
        ..Default::default()
    })
}
