//! Ler `.pptx` (PowerPoint, e o que o Google Apresentações exporta). Rust puro: o ZIP, o
//! XML em árvore (`crate::xml`) e as regras de herança do PowerPoint — a forma sem posição
//! pega a da caixa equivalente no layout (e esta no mestre), o fundo idem, as cores do tema
//! passam pelo mapa do mestre.
//!
//! O que entra: caixas de texto e de layout (título, subtítulo, corpo), formas (retângulo,
//! arredondado, elipse, setor, triângulo, seta), linhas e conectores, imagens (também a forma
//! preenchida com imagem, e a foto recortada em elipse), sombra, transparência, grupos
//! (achatados), fundo sólido, as formas do layout e do mestre (entram no slide como fundo,
//! [`Papel::Fundo`]), slide oculto, as anotações e tabelas (só os textos, a cor do cabeçalho e a
//! letra). O que fica de fora, por ora: fundo com imagem ou gradiente, recorte da imagem (`a:srcRect`),
//! estilo diferente por trecho (vale o predominante), animações e transições.

mod animacao;
mod cores;
pub mod gravar;
mod fontes;
mod texto;
mod transicao;

use std::collections::HashMap;
use std::rc::Rc;

use featherslide_core::modelo::{Apresentacao, Comentario, Elemento, Papel, Proporcao, Slide, Sombra, Tipo};

use crate::base64;
use crate::pacote::Pacote;
use crate::xml::No;
use cores::Tema;
use texto::Heranca;
use featherslide_core::quadro::{MARGEM_X, MARGEM_Y};

/// EMU por ponto (o `.pptx` mede em EMU: 914 400 por polegada).
const EMU_POR_PT: f64 = 12_700.0;

/// De EMU do slide (ou de dentro de um grupo) para pontos do slide do FeatherSlide: primeiro a
/// escala sem giro (`ax`… a `by`), depois o giro e o espelho dos grupos (`giro`, em pontos do slide).
/// shortcut: o giro é aplicado depois da escala acumulada, exato quando a escala é igual nos dois
/// eixos (o slide é); grupo girado dentro de grupo esticado de forma desigual sai aproximado.
#[derive(Clone, Copy)]
struct Transformacao {
    ax: f64,
    bx: f64,
    ay: f64,
    by: f64,
    /// (x, y) → (g0·x + g1·y + g4, g2·x + g3·y + g5): só giros e espelhos, sem escala.
    giro: [f64; 6],
}

/// `a` depois de `b` (as duas como em [`Transformacao::giro`]).
fn compor(a: [f64; 6], b: [f64; 6]) -> [f64; 6] {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[0] * b[4] + a[1] * b[5] + a[4],
        a[2] * b[4] + a[3] * b[5] + a[5],
    ]
}

impl Transformacao {
    fn nova(sx: f64, sy: f64) -> Self {
        Self { ax: sx, bx: 0.0, ay: sy, by: 0.0, giro: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] }
    }

    /// A transformação de dentro de um grupo (`a:xfrm` com `a:chOff`/`a:chExt`, `rot`, `flipH`/`flipV`).
    fn do_grupo(self, xfrm: &No) -> Self {
        let par = |nome: &str, a: &str, b: &str| xfrm.filho(nome).map_or((0.0, 0.0), |n| (n.num(a).unwrap_or(0.0), n.num(b).unwrap_or(0.0)));
        let (ox, oy) = par("a:off", "x", "y");
        let (ex, ey) = par("a:ext", "cx", "cy");
        let (cox, coy) = par("a:chOff", "x", "y");
        let (cex, cey) = par("a:chExt", "cx", "cy");
        let kx = if cex > 0.0 { ex / cex } else { 1.0 };
        let ky = if cey > 0.0 { ey / cey } else { 1.0 };
        // O grupo espelha e depois gira em volta do próprio centro (em pontos do slide, antes dos giros de fora).
        let (cx, cy) = (self.ax * (ox + ex / 2.0) + self.bx, self.ay * (oy + ey / 2.0) + self.by);
        let graus = xfrm.num("rot").unwrap_or(0.0) / 60_000.0;
        let (sen, cos) = graus.to_radians().sin_cos();
        let fh = if xfrm.attr("flipH") == Some("1") { -1.0 } else { 1.0 };
        let fv = if xfrm.attr("flipV") == Some("1") { -1.0 } else { 1.0 };
        let (m0, m1, m2, m3) = (cos * fh, -sen * fv, sen * fh, cos * fv);
        let local = [m0, m1, m2, m3, cx - (m0 * cx + m1 * cy), cy - (m2 * cx + m3 * cy)];
        Self { ax: self.ax * kx, bx: self.ax * (ox - cox * kx) + self.bx, ay: self.ay * ky, by: self.ay * (oy - coy * ky) + self.by, giro: compor(self.giro, local) }
    }

    /// Os grupos de fora espelham (número ímpar de espelhos)?
    fn espelhada(self) -> bool {
        self.giro[0] * self.giro[3] - self.giro[1] * self.giro[2] < 0.0
    }

    /// O giro da forma no slide, em graus: o dela (`rot`) mais o dos grupos de fora.
    fn rotacao(self, xfrm: &No) -> f32 {
        let propria = xfrm.num("rot").unwrap_or(0.0) / 60_000.0;
        let grupos = self.giro[2].atan2(self.giro[0]).to_degrees();
        let total = if self.espelhada() { grupos - propria } else { grupos + propria };
        total.rem_euclid(360.0) as f32
    }

    /// O retângulo (x, y, largura, altura) em pontos, de um `a:xfrm`; o centro segue o giro dos grupos.
    fn retangulo(self, xfrm: &No) -> Option<[f32; 4]> {
        let off = xfrm.filho("a:off")?;
        let ext = xfrm.filho("a:ext")?;
        let (x, y) = (off.num("x")?, off.num("y")?);
        let (w, h) = (ext.num("cx").unwrap_or(0.0), ext.num("cy").unwrap_or(0.0));
        let (w, h) = (self.ax * w, self.ay * h);
        let (cx, cy) = (self.ax * x + self.bx + w / 2.0, self.ay * y + self.by + h / 2.0);
        let g = self.giro;
        let (cx, cy) = (g[0] * cx + g[1] * cy + g[4], g[2] * cx + g[3] * cy + g[5]);
        Some([(cx - w / 2.0) as f32, (cy - h / 2.0) as f32, w as f32, h as f32])
    }
}

/// O layout e o mestre de um slide, já lidos, com o tema.
struct Contexto {
    layout: Option<Rc<No>>,
    mestre: Option<Rc<No>>,
    tema: Rc<Tema>,
    /// As ligações do slide (para as imagens).
    ligacoes: HashMap<String, String>,
    /// Os hiperlinks do slide (ligações para fora do pacote).
    externas: HashMap<String, String>,
    /// Os caminhos do layout e do mestre (as ligações deles, para as imagens do fundo).
    layout_c: Option<String>,
    mestre_c: Option<String>,
    /// O número do slide (1, 2…), para o campo `slidenum`.
    numero: usize,
}

/// De onde vêm as formas que se está lendo: o slide, ou o layout/mestre (o fundo).
#[derive(Clone, Copy)]
struct Origem<'r> {
    ligacoes: &'r HashMap<String, String>,
    fundo: bool,
}

struct Leitor<'a> {
    pac: Pacote<'a>,
    t: Transformacao,
    /// Pontos do `.pptx` → pontos do slide (o tamanho das letras e das linhas).
    escala: f32,
    proximo: u64,
    temas: HashMap<String, Rc<Tema>>,
    /// Os caminhos dos slides, na ordem: o gatilho "ir ao slide" vira o número dele.
    slides: Vec<String>,
    /// O número do 1º slide (`firstSlideNum`, 1 se não diz): o campo do número conta a partir dele.
    primeiro_numero: usize,
    /// O `id` de cada forma do slide que se lê (`p:cNvPr`) → os elementos que ela virou (para as animações).
    spids: HashMap<String, Vec<u64>>,
    /// O `p:defaultTextStyle` da apresentação: o estilo da caixa de texto que não é do layout (como no LibreOffice).
    padrao_texto: Option<Rc<No>>,
    /// As caixas do rodapé que gravamos, de cada slide lido: (parte, texto), para refazer o rodapé do app.
    rodape: Vec<Vec<(usize, String)>>,
}

/// Lê um `.pptx`. Arquivo malformado dá erro em português, nunca pânico.
pub fn ler(bytes: &[u8]) -> Result<Apresentacao, String> {
    let mut pac = Pacote::abrir(bytes, ".pptx")?;
    if !pac.tem("ppt/presentation.xml") {
        return Err("Este arquivo não é uma apresentação do PowerPoint (falta ppt/presentation.xml).".into());
    }
    let pres = pac.xml("ppt/presentation.xml")?;
    let tam = pres.filho("p:sldSz");
    // Tamanho zero, negativo ou NaN deixaria toda forma em posição NaN: vale o padrão.
    let valido = |v: Option<f64>| v.filter(|v| v.is_finite() && *v > 0.0);
    let (cx, cy) = (valido(tam.and_then(|t| t.num("cx"))).unwrap_or(12_192_000.0), valido(tam.and_then(|t| t.num("cy"))).unwrap_or(6_858_000.0));
    let (proporcao, dimensoes) = Proporcao::de_tamanho(cx / EMU_POR_PT, cy / EMU_POR_PT);
    let (w, h) = if dimensoes[0] > 0.0 { (dimensoes[0], dimensoes[1]) } else { proporcao.tamanho() };
    let sx = f64::from(w) / cx;
    let sy = f64::from(h) / cy;
    let rels = pac.ligacoes("ppt/presentation.xml");
    let caminhos: Vec<String> = pres.filho("p:sldIdLst").map(|l| l.filhos("p:sldId").filter_map(|s| s.attr("r:id")).filter_map(|id| rels.get(id).cloned()).collect()).unwrap_or_default();
    let fontes = fontes::ler_fontes(&pres, &mut pac, &rels);
    let (titulo, autor, metadados) = crate::metadados_externos::pptx(&mut pac);
    let mut leitor = Leitor { pac, t: Transformacao::nova(sx, sy), escala: (sx.min(sy) * EMU_POR_PT) as f32, proximo: 1, temas: HashMap::new(), slides: caminhos.clone(), primeiro_numero: pres.num("firstSlideNum").filter(|n| n.is_finite()).map_or(1, |n| n.clamp(0.0, 9999.0) as usize), spids: HashMap::new(), padrao_texto: pres.filho("p:defaultTextStyle").cloned().map(Rc::new), rodape: Vec::new() };
    let mut slides = Vec::new();
    for c in caminhos {
        slides.push(leitor.slide(&c)?);
    }
    Ok(Apresentacao { mestre: None, titulo, autor, proporcao, dimensoes, slides, proximo_id: leitor.proximo, fontes, tema: String::new(), modelo: String::new(), metadados, rodape: rodape_das_caixas(&leitor.rodape) })
}

/// A primeira ligação cujo caminho contém `pasta` (o layout de um slide, o mestre de um layout…).
fn ligada(rels: &HashMap<String, String>, pasta: &str) -> Option<String> {
    let mut v: Vec<&String> = rels.values().filter(|c| c.contains(pasta)).collect();
    v.sort();
    v.first().map(|c| (*c).clone())
}

/// Todo o texto dentro do nó, na ordem do arquivo.
fn texto_corrido(n: &No) -> String {
    n.filhos.iter().map(|f| if f.nome == crate::xml::TEXTO { f.texto.clone() } else { texto_corrido(f) }).collect()
}

/// O texto de um `txBody` simples (comentário): um parágrafo `a:p` por linha.
fn paragrafos(corpo: &No) -> String {
    corpo.filhos("a:p").map(texto_corrido).collect::<Vec<_>>().join("\n").trim().to_string()
}

/// O tipo e o índice de uma caixa de layout (`p:ph`), se a forma é uma.
fn ph_de(forma: &No) -> Option<(String, Option<String>)> {
    let nv = forma.filhos.iter().find(|f| f.nome.starts_with("p:nv"))?;
    let ph = nv.caminho(&["p:nvPr", "p:ph"])?;
    Some((ph.attr("type").unwrap_or("body").to_string(), ph.attr("idx").map(String::from)))
}

/// Título e título centralizado contam como o mesmo tipo na hora de casar com o layout.
fn mesmo_tipo(a: &str, b: &str) -> bool {
    fn norm(t: &str) -> &str {
        match t {
            "ctrTitle" => "title",
            "obj" => "body",
            _ => t,
        }
    }
    norm(a) == norm(b)
}

/// A caixa equivalente (`p:sp`) numa árvore de layout ou mestre: pelo índice, senão pelo tipo.
fn caixa_equivalente<'b>(arvore: &'b No, tipo: &str, idx: Option<&str>) -> Option<&'b No> {
    let mut formas = Vec::new();
    arvore.todos("p:sp", &mut formas);
    let com_ph: Vec<(&No, (String, Option<String>))> = formas.into_iter().filter_map(|f| ph_de(f).map(|p| (f, p))).collect();
    idx.and_then(|i| com_ph.iter().find(|(_, (_, j))| j.as_deref() == Some(i)))
        .or_else(|| com_ph.iter().find(|(_, (t, _))| mesmo_tipo(t, tipo)))
        .map(|(f, _)| *f)
}

/// O fundo: o do slide, senão o do layout, senão o do mestre.
fn fundo(arvores: &[Option<&No>], tema: &Tema) -> String {
    for a in arvores.iter().flatten() {
        let Some(bg) = a.caminho(&["p:cSld", "p:bg"]) else { continue };
        if let Some(c) = bg.filho("p:bgPr").and_then(|p| tema.preenchimento(p)).filter(|c| !c.is_empty()) {
            return c;
        }
        if let Some(c) = bg.filho("p:bgRef").and_then(|r| tema.cor(r)) {
            return c;
        }
    }
    String::new()
}

/// O nome do layout do FeatherSlide que mais se parece com o tipo do layout do PowerPoint.
fn nome_do_layout(layout: Option<&No>) -> &'static str {
    match layout.and_then(|l| l.attr("type")) {
        Some("title") => "titulo",
        Some("obj" | "tx") => "titulo_conteudo",
        Some("secHead") => "secao",
        Some("twoObj" | "twoTxTwoObj") => "dois_conteudos",
        Some("titleOnly") => "somente_titulo",
        _ => "em_branco",
    }
}

/// O tipo do FeatherSlide para uma geometria pronta do PowerPoint.
pub(crate) fn tipo_da_forma(prst: &str, preenchida: bool) -> Tipo {
    match prst {
        "line" | "straightConnector1" | "bentConnector2" | "bentConnector3" | "bentConnector4" | "curvedConnector3" => Tipo::Linha,
        "ellipse" | "circle" => Tipo::Elipse,
        "pie" => Tipo::Setor,
        "roundRect" | "round2SameRect" | "snipRoundRect" => Tipo::RetanguloArredondado,
        "triangle" => Tipo::Triangulo,
        "rightArrow" | "notchedRightArrow" | "stripedRightArrow" => Tipo::Seta,
        // As outras que gravamos (losango, estrelas, polígonos…) voltam como o tipo que as gravou.
        _ if preenchida => Tipo::TODOS.into_iter().find(|t| prst != "rect" && gravar::geometria(*t) == Some(prst)).unwrap_or(Tipo::Retangulo),
        _ => Tipo::Texto,
    }
}

/// A forma livre (`a:custGeom`) em SVG1 (coordenadas de 0 a 1 na caixa) e se alguma parte é
/// preenchida (`fill="none"` é só traço). Cada `a:path` tem o próprio `w`×`h` (sem eles, o tamanho
/// da forma em EMU). `None` se não sobra nenhum trecho desenhável.
fn caminho_livre(cust: &No, xfrm: &No, flip_h: bool, flip_v: bool) -> Option<(String, bool)> {
    let ext = xfrm.filho("a:ext");
    let mut svg = String::from("SVG1\nnormal\n");
    let mut cheio = false;
    let mut algum = false;
    for p in cust.filho("a:pathLst")?.filhos("a:path") {
        let w = p.num("w").filter(|w| *w > 0.0).or_else(|| ext.and_then(|e| e.num("cx"))).filter(|w| *w > 0.0);
        let h = p.num("h").filter(|h| *h > 0.0).or_else(|| ext.and_then(|e| e.num("cy"))).filter(|h| *h > 0.0);
        let (Some(w), Some(h)) = (w, h) else { continue };
        // Coordenadas do caminho (EMU do `a:path`) → texto SVG1 de 0 a 1, já espelhado.
        let fmt = |x: f64, y: f64| -> String {
            let (x, y) = (x / w, y / h);
            format!("{} {}", if flip_h { 1.0 - x } else { x }, if flip_v { 1.0 - y } else { y })
        };
        let mut aberto = false;
        let (mut inicio, mut pena) = ((0.0, 0.0), (0.0, 0.0));
        for c in &p.filhos {
            if c.nome == "a:arcTo" {
                // Ângulos em 60 000 avos de grau; o arco começa na pena. Raio com fórmula fica de fora.
                let (Some(wr), Some(hr), Some(st), Some(sw)) = (c.num("wR"), c.num("hR"), c.num("stAng"), c.num("swAng")) else { continue };
                if !aberto || ![wr, hr, st, sw].iter().all(|v| v.is_finite()) {
                    continue;
                }
                // Mais de uma volta só repete o desenho (e um `swAng` enorme travaria o laço).
                let sw = sw.clamp(-21_600_000.0, 21_600_000.0);
                let (st, sw) = ((st / 60_000.0).to_radians(), (sw / 60_000.0).to_radians());
                let centro = (pena.0 - wr * st.cos(), pena.1 - hr * st.sin());
                let partes = (sw.abs() / std::f64::consts::FRAC_PI_2).ceil().max(1.0);
                let passo = sw / partes;
                let k = 4.0 / 3.0 * (passo / 4.0).tan();
                let mut a = st;
                for _ in 0..partes as usize {
                    let b = a + passo;
                    let (p1, p2) = (
                        (pena.0 - k * wr * a.sin(), pena.1 + k * hr * a.cos()),
                        (centro.0 + wr * b.cos() + k * wr * b.sin(), centro.1 + hr * b.sin() - k * hr * b.cos()),
                    );
                    pena = (centro.0 + wr * b.cos(), centro.1 + hr * b.sin());
                    svg.push_str(&format!("C {} {} {}\n", fmt(p1.0, p1.1), fmt(p2.0, p2.1), fmt(pena.0, pena.1)));
                    a = b;
                }
                continue;
            }
            // Ponto com fórmula (nome de guia) não tem número: o comando fica de fora.
            let Some(pts) = c.filhos("a:pt").map(|n| Some((n.num("x")?, n.num("y")?))).collect::<Option<Vec<_>>>() else { continue };
            let linha = match (c.nome.as_str(), pts.as_slice()) {
                ("a:moveTo", [a]) => {
                    inicio = *a;
                    format!("M {}", fmt(a.0, a.1))
                }
                ("a:lnTo", [a]) if aberto => format!("L {}", fmt(a.0, a.1)),
                ("a:quadBezTo", [a, b]) if aberto => format!("Q {} {}", fmt(a.0, a.1), fmt(b.0, b.1)),
                ("a:cubicBezTo", [a, b, d]) if aberto => format!("C {} {} {}", fmt(a.0, a.1), fmt(b.0, b.1), fmt(d.0, d.1)),
                ("a:close", []) if aberto => {
                    pena = inicio;
                    "Z".into()
                }
                _ => continue,
            };
            if let Some(ultimo) = pts.last() {
                pena = *ultimo;
            }
            aberto = true;
            svg.push_str(&linha);
            svg.push('\n');
        }
        if aberto {
            algum = true;
            cheio |= p.attr("fill") != Some("none");
        }
    }
    algum.then_some((svg, cheio))
}

/// Conector com dobra do PowerPoint (`bentConnector2`/`3`/`4`) como caminho SVG1 de 0 a 1, já espelhado:
/// antes virava uma linha reta na diagonal da caixa. O giro (`rot`) fica com o elemento, como numa forma.
/// `ponta`: o traço tem seta (`tailEnd`/`headEnd`): a reta também vira caminho, para a seta aparecer;
/// `ao_contrario`: só no começo (`headEnd`), o caminho vai do fim ao começo (a `#SETA` fica no fim dele).
fn conector_dobrado(prst: &str, geom: Option<&No>, flip_h: bool, flip_v: bool, ponta: bool, ao_contrario: bool) -> Option<(String, bool)> {
    let mut pontos = match prst {
        "line" | "straightConnector1" if ponta => vec![(0.0, 0.0), (1.0, 1.0)],
        "bentConnector2" => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
        "bentConnector3" => {
            // A dobra pode ficar fora da caixa (laço que volta); um valor absurdo não leva o traço ao infinito.
            let a = (ajuste(geom, "adj1", 50_000.0) / 100_000.0).clamp(-20.0, 20.0);
            vec![(0.0, 0.0), (a, 0.0), (a, 1.0), (1.0, 1.0)]
        }
        "bentConnector4" => {
            let (a, b) = ((ajuste(geom, "adj1", 50_000.0) / 100_000.0).clamp(-20.0, 20.0), (ajuste(geom, "adj2", 50_000.0) / 100_000.0).clamp(-20.0, 20.0));
            vec![(0.0, 0.0), (a, 0.0), (a, b), (1.0, b), (1.0, 1.0)]
        }
        _ => return None,
    };
    if ao_contrario {
        pontos.reverse();
    }
    let mut svg = String::from("SVG1\nnormal\n");
    for (i, (x, y)) in pontos.into_iter().enumerate() {
        svg += &format!("{} {} {}\n", if i == 0 { "M" } else { "L" }, if flip_h { 1.0 - x } else { x }, if flip_v { 1.0 - y } else { y });
    }
    Some((svg, false))
}

/// Seta do arquivo (reta ou dobrada, girada ou não) ligada a duas formas (`a:stCxn`/`a:endCxn`) vira conector
/// nosso (`#CON`): arrastar a forma leva a seta junto. Só quando a nossa rota refaz os mesmos pontos
/// (`prender_se_refaz`); as outras ficam soltas como estão.
fn prender_conectores(arvore: &No, spids: &HashMap<String, Vec<u64>>, slide: &mut Slide) {
    let mut cxns = Vec::new();
    arvore.todos("p:cxnSp", &mut cxns);
    for c in cxns {
        let Some(nv) = c.filho("p:nvCxnSpPr") else { continue };
        let id_de = |n: Option<&No>| n.and_then(|n| n.attr("id")).and_then(|id| spids.get(id)).and_then(|v| v.first().copied());
        let ligacao = nv.filho("p:cNvCxnSpPr");
        let (Some(eu), Some(a), Some(b)) = (id_de(nv.filho("p:cNvPr")), id_de(ligacao.and_then(|l| l.filho("a:stCxn"))), id_de(ligacao.and_then(|l| l.filho("a:endCxn")))) else { continue };
        let Some(i) = slide.elementos.iter().position(|e| e.id == eu && e.tipo == Tipo::Caminho && !e.dados.contains("#CON ")) else { continue };
        let Some(antes) = pontos_retos(&slide.elementos[i]) else { continue };
        prender_se_refaz(slide, i, a, b, &antes, false);
    }
}

/// O nome das caixas do rodapé que gravamos (data, texto, número, na ordem de `rodape::PRIMEIRO_ID`): na
/// leitura (`.pptx` e `.odp`) elas voltam a ser o rodapé do app, em vez de caixas soltas com o número fixo.
pub(crate) const NOMES_DO_RODAPE: [&str; 3] = ["Rodapé data", "Rodapé texto", "Rodapé número"];

/// A parte do rodapé (índice em `NOMES_DO_RODAPE`) de uma caixa pelo nome ("Rodapé número 7").
pub(crate) fn parte_do_rodape(nome: &str) -> Option<usize> {
    NOMES_DO_RODAPE.iter().position(|n| nome.strip_prefix(n).is_some_and(|r| r.is_empty() || r.starts_with(' ')))
}

/// O rodapé do app pelas caixas "Rodapé …" de cada slide (`por_slide[i]`: (parte, texto)): as do 1º slide que
/// tem; o número dele menos a posição dá o número inicial.
/// A data sem texto (era campo no arquivo) volta como a "de hoje".
/// shortcut: vale o texto do 1º slide com rodapé
/// (editado diferente em outro slide, fica o do 1º) e só a capa sem rodapé vira "não mostrar no título";
/// guardar mais se pedirem.
pub(crate) fn rodape_das_caixas(por_slide: &[Vec<(usize, String)>]) -> featherslide_core::modelo::Rodape {
    let mut r = featherslide_core::modelo::Rodape::default();
    let Some(k) = por_slide.iter().position(|v| !v.is_empty()) else { return r };
    for (parte, texto) in &por_slide[k] {
        match parte {
            0 => (r.data, r.data_fixa) = (true, texto.clone()),
            1 => r.texto = texto.clone(),
            _ => {
                r.numero = true;
                r.numero_inicial = texto.trim().parse::<u32>().map_or(1, |n| n.saturating_sub(k as u32).min(featherslide_core::rodape::NUMERO_INICIAL_MAXIMO));
            }
        }
    }
    r.sem_no_titulo = k > 0;
    r
}

/// Faixas, 1ª coluna e totais (como em `ajustes`) pelo visual das células, para a tabela que veio sem as marcas:
/// o LibreOffice grava só a cor e o negrito de cada célula. `fundo`/`negrito` da célula (linha, coluna).
pub(crate) fn opcoes_pelo_visual(fundo: impl Fn(usize, usize) -> Option<String>, negrito: impl Fn(usize, usize) -> bool, linhas: usize, colunas: usize) -> [f32; 3] {
    if linhas < 2 || colunas == 0 {
        return [0.0; 3];
    }
    // A última coluna: a 1ª pode ter cor de destaque ou estar mesclada.
    let u = colunas - 1;
    let cabecalho = fundo(0, u);
    let totais = linhas > 2 && cabecalho.is_some() && fundo(linhas - 1, u) == cabecalho;
    let ultima_de_dados = if totais { linhas - 2 } else { linhas - 1 };
    let faixas = ultima_de_dados >= 2 && fundo(2, u).is_some() && fundo(2, u) != fundo(1, u);
    let primeira_coluna = colunas > 1 && negrito(1, 0) && !negrito(1, u);
    [faixas, primeira_coluna, totais].map(|v| f32::from(u8::from(v)))
}

/// Os pontos de um caminho feito só de retas (`M` e `L`), já com o giro do elemento (onde aparecem no slide);
/// `None` se tiver curva ou outro subcaminho.
pub(crate) fn pontos_retos(e: &Elemento) -> Option<Vec<[f32; 2]>> {
    use featherslide_core::vetores::{decodificar, Segmento};
    let (_, segmentos) = decodificar(e).ok()?;
    let (c, (sen, cos)) = ([e.x + e.largura / 2.0, e.y + e.altura / 2.0], e.rotacao.to_radians().sin_cos());
    let girado = |p: &[f32; 2]| [c[0] + (p[0] - c[0]) * cos - (p[1] - c[1]) * sen, c[1] + (p[0] - c[0]) * sen + (p[1] - c[1]) * cos];
    let mut pontos = Vec::new();
    for (k, s) in segmentos.iter().enumerate() {
        match (k, s) {
            (0, Segmento::M(p)) | (1.., Segmento::L(p)) => pontos.push(girado(p)),
            _ => return None,
        }
    }
    (pontos.len() >= 2).then_some(pontos)
}

/// Prende `slide.elementos[i]` (desenhado pelos pontos `antes`) às formas `a` e `b`: vira `#CON` com a primeira
/// das nossas rotas — a reta e a do fluxograma (em pé, deitado) — que refaz os mesmos pontos (até 1 pt); se
/// nenhuma refaz, fica solto como está (senão o desenho do arquivo mudaria na primeira edição). `seta` põe a
/// ponta. Vale para o `.pptx` e o `.odp`.
pub(crate) fn prender_se_refaz(slide: &mut Slide, i: usize, a: u64, b: u64, antes: &[[f32; 2]], seta: bool) -> bool {
    let base = &slide.elementos[i];
    let mut extras: String = base.dados.lines().filter(|l| l.starts_with('#') && !l.starts_with("#CON ")).map(|l| format!("{l}\n")).collect();
    if seta && !extras.lines().any(|l| l == "#SETA") {
        extras.push_str("#SETA\n");
    }
    // A reta primeiro: no fluxograma deitado, a rota "fluxo" (em pé) também refaz a seta reta, mas não segue o
    // passo arrastado. As do fluxograma ficam para as dobradas.
    for estilo in ["reto", "fluxo", "fluxo_deitado"] {
        let base = &slide.elementos[i];
        let candidato = Elemento { tipo: Tipo::Caminho, largura: 1.0, altura: 1.0, rotacao: 0.0, dados: format!("SVG1\nnormal\nM 0 0\nL 1 1\n#CON {a} {b} {estilo}\n{extras}"), ..base.clone() };
        if let Some(nova) = conector_que_refaz(slide, candidato, a, b, antes) {
            slide.elementos[i] = nova;
            return true;
        }
    }
    false
}

/// O `candidato` (um caminho com `#CON a b`) depois da nossa rota, se ela refaz os pontos `antes` (até 1 pt);
/// `None` se a rota mudaria o desenho do arquivo.
fn conector_que_refaz(slide: &mut Slide, candidato: Elemento, a: u64, b: u64, antes: &[[f32; 2]]) -> Option<Elemento> {
    let formas: Vec<Elemento> = slide.elementos.iter().filter(|e| e.id == a || e.id == b).cloned().collect();
    if a == b || formas.len() != 2 {
        return None;
    }
    // A prova roda no próprio slide, só com as duas formas e o candidato: copiar o slide inteiro (com as
    // fotos) a cada conector pesava. A lista de verdade volta logo depois, sem saída no meio.
    let todos = std::mem::replace(&mut slide.elementos, formas);
    slide.elementos.push(candidato);
    featherslide_core::outras_galerias::atualizar_conectores(slide);
    let nova = slide.elementos.pop();
    slide.elementos = todos;
    let nova = nova?;
    let perto = |p: &[f32; 2], q: &[f32; 2]| (p[0] - q[0]).abs() < 1.0 && (p[1] - q[1]).abs() < 1.0;
    let depois = pontos_retos(&nova)?;
    (depois.len() == antes.len() && depois.iter().zip(antes).all(|(p, q)| perto(p, q))).then_some(nova)
}

/// O valor de um ajuste da geometria (`<a:gd name="adj1" fmla="val 50000"/>`).
fn ajuste(geom: Option<&No>, nome: &str, padrao: f64) -> f64 {
    geom.and_then(|g| g.filho("a:avLst"))
        .and_then(|av| av.filhos("a:gd").find(|gd| gd.attr("name") == Some(nome)))
        .and_then(|gd| gd.attr("fmla"))
        .and_then(|f| f.strip_prefix("val "))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(padrao)
}

/// Os ajustes do FeatherSlide (`Elemento::ajustes`) para uma geometria pronta do PowerPoint.
fn ajustes_da_forma(prst: &str, geom: Option<&No>, xfrm: &No) -> Vec<f32> {
    let fracao = |nome: &str, padrao: f64| (ajuste(geom, nome, padrao) / 100_000.0) as f32;
    match prst {
        // Ângulos em 60 000 avos de grau, horário a partir das 3 horas (como o canvas).
        "pie" => vec![(ajuste(geom, "adj1", 0.0) / 60_000.0) as f32, (ajuste(geom, "adj2", 16_200_000.0) / 60_000.0) as f32],
        "roundRect" => vec![fracao("adj", 16_667.0); 2],
        "round2SameRect" => {
            let (cima, baixo) = (fracao("adj1", 16_667.0), fracao("adj2", 0.0));
            if xfrm.attr("flipV") == Some("1") {
                vec![baixo, cima]
            } else {
                vec![cima, baixo]
            }
        }
        _ => Vec::new(),
    }
}

/// O tipo e os ajustes de uma forma que recorta imagem (a foto redonda é `ellipse`).
fn recorte_da_imagem(prst: &str) -> Tipo {
    match prst {
        "ellipse" | "circle" => Tipo::Elipse,
        "roundRect" | "round2SameRect" | "round1Rect" | "round2DiagRect" | "flowChartAlternateProcess" => Tipo::RetanguloArredondado,
        "triangle" | "isoscelesTriangle" | "rtTriangle" => Tipo::Triangulo,
        "pie" => Tipo::Setor,
        "rightArrow" | "leftArrow" | "upArrow" | "downArrow" => Tipo::Seta,
        _ => Tipo::Retangulo,
    }
}

/// Aplica o corte de `a:srcRect` (porcentagens l, t, r, b em 1/1000 de %) aos bytes da imagem.
fn cortar_imagem_src_rect(bytes: &[u8], src_rect: &No) -> Option<(Vec<u8>, &'static str)> {
    let l = src_rect.num("l").unwrap_or(0.0).max(0.0) / 100_000.0;
    let t = src_rect.num("t").unwrap_or(0.0).max(0.0) / 100_000.0;
    let r = src_rect.num("r").unwrap_or(0.0).max(0.0) / 100_000.0;
    let b = src_rect.num("b").unwrap_or(0.0).max(0.0) / 100_000.0;
    if l <= 0.0005 && t <= 0.0005 && r <= 0.0005 && b <= 0.0005 {
        return None;
    }
    let img = image::load_from_memory(bytes).ok()?;
    let iw = img.width() as f64;
    let ih = img.height() as f64;
    let x0 = ((l * iw).round() as u32).min(img.width().saturating_sub(1));
    let y0 = ((t * ih).round() as u32).min(img.height().saturating_sub(1));
    let x1 = (((1.0 - r) * iw).round() as u32).clamp(x0 + 1, img.width());
    let y1 = (((1.0 - b) * ih).round() as u32).clamp(y0 + 1, img.height());
    let w = (x1 - x0).max(1);
    let h = (y1 - y0).max(1);
    let cropped = img.crop_imm(x0, y0, w, h);
    let mut buf = std::io::Cursor::new(Vec::new());
    cropped.write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some((buf.into_inner(), "image/png"))
}

impl Leitor<'_> {
    /// A sombra externa (`a:effectLst/a:outerShdw`) de um `p:spPr`.
    fn sombra(&self, sp_pr: Option<&No>, tema: &Tema) -> Sombra {
        let Some(s) = sp_pr.and_then(|p| p.caminho(&["a:effectLst", "a:outerShdw"])) else { return Sombra::default() };
        let pt = |emu: f64| (emu / EMU_POR_PT) as f32 * self.escala;
        let dist = pt(s.num("dist").unwrap_or(0.0));
        let dir = (s.num("dir").unwrap_or(0.0) / 60_000.0).to_radians() as f32;
        Sombra { cor: tema.cor(s).unwrap_or_else(|| "#00000080".into()), desfoque: pt(s.num("blurRad").unwrap_or(0.0)), dx: dist * dir.cos(), dy: dist * dir.sin() }
    }

    fn novo_id(&mut self) -> u64 {
        self.proximo += 1;
        self.proximo - 1
    }

    /// O tema de um mestre (lido uma vez por mestre).
    fn tema(&mut self, mestre: &str, arvore: Option<&No>) -> Rc<Tema> {
        if let Some(t) = self.temas.get(mestre) {
            return t.clone();
        }
        let rels = self.pac.ligacoes(mestre);
        let tema = ligada(&rels, "theme/").and_then(|c| self.pac.xml(&c).ok());
        let t = Rc::new(Tema::novo(tema.as_deref(), arvore.and_then(|m| m.filho("p:clrMap"))));
        self.temas.insert(mestre.to_string(), t.clone());
        t
    }

    fn contexto(&mut self, caminho: &str) -> Contexto {
        let ligacoes = self.pac.ligacoes(caminho);
        let layout_c = ligada(&ligacoes, "slideLayouts/");
        let layout = layout_c.as_deref().and_then(|c| self.pac.xml(c).ok());
        let mestre_c = layout_c.as_ref().map(|c| self.pac.ligacoes(c)).and_then(|r| ligada(&r, "slideMasters/"));
        let mestre = mestre_c.as_deref().and_then(|c| self.pac.xml(c).ok());
        let tema = self.tema(mestre_c.as_deref().unwrap_or(""), mestre.as_deref());
        let externas = self.pac.externas(caminho);
        let numero = self.slides.iter().position(|s| s == caminho).map_or(0, |n| n + self.primeiro_numero);
        Contexto { layout, mestre, tema, ligacoes, externas, layout_c, mestre_c, numero }
    }

    fn slide(&mut self, caminho: &str) -> Result<Slide, String> {
        let arvore = self.pac.xml(caminho)?;
        let ctx = self.contexto(caminho);
        let mut elementos = Vec::new();
        let t = self.t;
        // As formas do mestre e do layout ficam atrás das do slide (`showMasterSp="0"` esconde).
        let mostra = |a: Option<&No>| a.map_or(true, |n| n.attr("showMasterSp") != Some("0"));
        if mostra(Some(&arvore)) {
            let mestre = if mostra(ctx.layout.as_deref()) { ctx.mestre.clone().zip(ctx.mestre_c.clone()) } else { None };
            for (fundo, c) in [mestre, ctx.layout.clone().zip(ctx.layout_c.clone())].into_iter().flatten() {
                let ligacoes = self.pac.ligacoes(&c);
                if let Some(raiz) = fundo.caminho(&["p:cSld", "p:spTree"]) {
                    self.formas(raiz, t, &ctx, Origem { ligacoes: &ligacoes, fundo: true }, &mut elementos)?;
                }
            }
        }
        self.spids.clear();
        if let Some(raiz) = arvore.caminho(&["p:cSld", "p:spTree"]) {
            self.formas(raiz, t, &ctx, Origem { ligacoes: &ctx.ligacoes, fundo: false }, &mut elementos)?;
        }
        animacao::ler(&arvore, &self.spids, &mut elementos);
        // As caixas "Rodapé …" que gravamos saem do slide e voltam a ser o rodapé do app.
        let mut caixas = Vec::new();
        for sp in arvore.caminho(&["p:cSld", "p:spTree"]).into_iter().flat_map(|r| r.filhos("p:sp")) {
            let Some(c) = sp.caminho(&["p:nvSpPr", "p:cNvPr"]) else { continue };
            let (Some(parte), Some(ids)) = (parte_do_rodape(c.attr("name").unwrap_or("")), c.attr("id").and_then(|id| self.spids.get(id))) else { continue };
            if let Some(i) = elementos.iter().position(|e| ids.contains(&e.id)) {
                let texto = elementos.remove(i).texto;
                // A data como campo (`a:fld type="datetime…"`) é a "de hoje": volta sem data fixa.
                let mut campos = Vec::new();
                sp.todos("a:fld", &mut campos);
                let hoje = parte == 0 && campos.iter().any(|f| f.attr("type").is_some_and(|t| t.starts_with("datetime")));
                caixas.push((parte, if hoje { String::new() } else { texto }));
            }
        }
        self.rodape.push(caixas);
        let notas = self.notas(&ctx.ligacoes);
        let comentarios = self.comentarios(&ctx.ligacoes);
        let mut slide = Slide {
            id: self.novo_id(),
            layout: nome_do_layout(ctx.layout.as_deref()).into(),
            fundo: fundo(&[Some(&arvore), ctx.layout.as_deref(), ctx.mestre.as_deref()], &ctx.tema),
            fundo_config: self.fundo_com_imagem(&arvore, caminho, &ctx),
            ocultar_mestre: false,
            elementos,
            notas,
            oculto: arvore.attr("show") == Some("0"),
            transicao: transicao::ler(&arvore),
            secao: String::new(),
            comentarios,
        };
        prender_conectores(&arvore, &self.spids, &mut slide);
        Ok(slide)
    }

    /// As formas de uma árvore de formas (o slide ou um grupo), em ordem de pintura.
    fn formas(&mut self, raiz: &No, t: Transformacao, ctx: &Contexto, o: Origem, saida: &mut Vec<Elemento>) -> Result<(), String> {
        for f in &raiz.filhos {
            // No fundo, as caixas de layout (título, corpo…) são moldes, não conteúdo.
            if o.fundo && ph_de(f).is_some() {
                continue;
            }
            // `hidden="1"` no `p:cNvPr`: guias e notas do modelo que o PowerPoint não mostra.
            if f.filhos.iter().filter(|n| n.nome.starts_with("p:nv")).filter_map(|n| n.filho("p:cNvPr")).any(|c| matches!(c.attr("hidden"), Some("1" | "true"))) {
                continue;
            }
            let antes = saida.len();
            match f.nome.as_str() {
                "p:sp" if f.caminho(&["p:spPr", "a:blipFill", "a:blip"]).is_some() => saida.extend(self.imagem(f, t, ctx, o)?),
                "p:sp" | "p:cxnSp" => saida.extend(self.forma(f, t, ctx, o).into_iter().flatten()),
                "p:pic" => saida.extend(self.imagem(f, t, ctx, o)?),
                "p:graphicFrame" if !o.fundo => {
                    let el = match self.tabela(f, t, ctx) {
                        Some(e) => Some(e),
                        None => self.grafico(f, t, ctx, o),
                    };
                    saida.extend(el);
                }
                "p:grpSp" => {
                    let interna = f.caminho(&["p:grpSpPr", "a:xfrm"]).map_or(t, |x| t.do_grupo(x));
                    self.formas(f, interna, ctx, o, saida)?;
                }
                "mc:AlternateContent" => {
                    // A escolha (`mc:Choice`) costuma pedir um recurso novo (equação, ink);
                    // o `mc:Fallback` é o que todo leitor entende — muitas vezes uma imagem.
                    if let Some(escolha) = f.filho("mc:Fallback").or_else(|| f.filho("mc:Choice")) {
                        self.formas(escolha, t, ctx, o, saida)?;
                    }
                }
                _ => {}
            }
            if !o.fundo && saida.len() > antes {
                if let Some(spid) = f.filhos.iter().filter(|n| n.nome.starts_with("p:nv")).find_map(|n| n.filho("p:cNvPr")).and_then(|c| c.attr("id")) {
                    self.spids.entry(spid.to_string()).or_default().extend(saida[antes..].iter().map(|e| e.id));
                }
            }
            if !o.fundo && f.nome != "p:grpSp" && f.nome != "mc:AlternateContent" {
                let (link, destino) = self.clique(f, ctx);
                for e in &mut saida[antes..] {
                    e.link.clone_from(&link);
                    e.destino = destino;
                }
            }
        }
        Ok(())
    }

    /// O `a:hlinkClick` da forma: o endereço do hiperlink, ou o número do slide a que o clique leva.
    fn clique(&self, f: &No, ctx: &Contexto) -> (String, u32) {
        let Some(h) = f.filhos.iter().filter(|n| n.nome.starts_with("p:nv")).find_map(|n| n.caminho(&["p:cNvPr", "a:hlinkClick"])) else { return (String::new(), 0) };
        let Some(id) = h.attr("r:id").filter(|i| !i.is_empty()) else { return (String::new(), 0) };
        if h.attr("action").is_some_and(|a| a.starts_with("ppaction://hlinksldjump")) {
            let n = ctx.ligacoes.get(id).and_then(|c| self.slides.iter().position(|s| s == c));
            return (String::new(), n.map_or(0, |n| n as u32 + 1));
        }
        (ctx.externas.get(id).cloned().unwrap_or_default(), 0)
    }

    /// Uma forma (caixa de texto, forma pronta, linha), com a herança do layout e do mestre.
    /// Forma livre com texto vira duas: o caminho e, por cima, a caixa de texto (o caminho não desenha texto).
    fn forma(&mut self, f: &No, t: Transformacao, ctx: &Contexto, o: Origem) -> Option<Vec<Elemento>> {
        let ph = ph_de(f);
        let (tipo_ph, idx) = ph.clone().map_or((None, None), |(a, b)| (Some(a), b));
        let no_layout = tipo_ph.as_deref().and_then(|tp| ctx.layout.as_deref().and_then(|l| caixa_equivalente(l, tp, idx.as_deref())));
        let no_mestre = tipo_ph.as_deref().and_then(|tp| ctx.mestre.as_deref().and_then(|m| caixa_equivalente(m, tp, None)));
        let xfrm = [Some(f), no_layout, no_mestre].into_iter().flatten().find_map(|n| n.caminho(&["p:spPr", "a:xfrm"]).filter(|x| x.filho("a:off").is_some()))?;
        let [mut x, mut y, mut w, mut h] = t.retangulo(xfrm)?;
        let tema = &ctx.tema;
        // Espaço reservado com `p:spPr` vazio herda do layout/mestre a cor, o contorno, a geometria e a sombra
        // (a "caixa de vidro" do layout sumia no slide), cada um do primeiro da cadeia que o define.
        let cadeia: Vec<&No> = [Some(f), no_layout, no_mestre].into_iter().flatten().filter_map(|n| n.filho("p:spPr")).collect();
        let com = |filhos: &[&str]| cadeia.iter().copied().find(|s| filhos.iter().any(|c| s.filho(c).is_some()));
        let sp_cor = com(&["a:solidFill", "a:gradFill", "a:noFill", "a:blipFill", "a:pattFill", "a:grpFill"]);
        let sp_geom = com(&["a:prstGeom", "a:custGeom"]);
        let gradiente = sp_cor.and_then(|s| tema.gradiente(s));
        // A cor sólida fica com a primeira do degradê (miniatura, PDF e quem não pinta degradê).
        let preenchimento = sp_cor.and_then(|s| tema.preenchimento(s)).or_else(|| gradiente.as_ref().map(|g| g.pontos[0].cor.clone())).or_else(|| f.caminho(&["p:style", "a:fillRef"]).filter(|r| r.attr("idx") != Some("0")).and_then(|r| tema.cor(r))).unwrap_or_default();
        let ln = com(&["a:ln"]).and_then(|s| s.filho("a:ln"));
        let contorno = ln.and_then(|l| tema.preenchimento(l)).or_else(|| f.caminho(&["p:style", "a:lnRef"]).filter(|r| r.attr("idx") != Some("0")).and_then(|r| tema.cor(r))).unwrap_or_default();
        let espessura = ln.and_then(|l| l.num("w")).map_or(1.0, |e| (e / EMU_POR_PT) as f32 * self.escala).max(0.25);
        let geom = sp_geom.and_then(|s| s.filho("a:prstGeom"));
        let prst = geom.and_then(|g| g.attr("prst")).unwrap_or("rect");
        // Forma livre (`a:custGeom`): o caminho vetorial dela, não um retângulo cheio.
        let (flip_h, flip_v) = ((xfrm.attr("flipH") == Some("1")) != t.espelhada(), xfrm.attr("flipV") == Some("1"));
        let ponta = |n: &str| ln.and_then(|l| l.filho(n)).and_then(|t| t.attr("type")).is_some_and(|t| t != "none");
        let (cauda, cabeca) = (ponta("a:tailEnd"), ponta("a:headEnd"));
        let do_arquivo = sp_geom.and_then(|s| s.filho("a:custGeom")).and_then(|c| caminho_livre(c, xfrm, flip_h, flip_v));
        // A forma livre não se inverte: a seta só no começo dela fica de fora (como antes).
        let seta = cauda || (cabeca && do_arquivo.is_none());
        let livre = do_arquivo.or_else(|| conector_dobrado(prst, geom, flip_h, flip_v, cauda || cabeca, cabeca && !cauda));
        let preenchimento = if livre.as_ref().is_some_and(|l| !l.1) { String::new() } else { preenchimento };
        let tipo = if livre.is_some() { Tipo::Caminho } else { tipo_da_forma(prst, !preenchimento.is_empty() || !contorno.is_empty()) };
        // Forma espelhada (`flipH`/`flipV`): largura/altura negativa, como o Organizar → Espelhar. A caixa
        // de texto e a forma livre (já virada em `caminho_livre`) ficam como estão.
        if !matches!(tipo, Tipo::Texto | Tipo::Caminho) {
            if (xfrm.attr("flipH") == Some("1")) != t.espelhada() {
                (x, w) = (x + w, -w);
            }
            if xfrm.attr("flipV") == Some("1") {
                (y, h) = (y + h, -h);
            }
        }
        let corpo = f.filho("p:txBody");
        let padrao_texto = self.padrao_texto.clone();
        let estilo_mestre = ctx.mestre.as_deref().and_then(|m| m.filho("p:txStyles")).and_then(|ts| match tipo_ph.as_deref() {
            // Caixa de texto solta: o estilo padrão da apresentação (Arial no "aula"), senão o "outro" do mestre.
            None if padrao_texto.is_some() => padrao_texto.as_deref(),
            Some("title" | "ctrTitle") => ts.filho("p:titleStyle"),
            // Data, rodapé, número e cabeçalho seguem o "outro" estilo (sem os marcadores do corpo).
            Some("dt" | "ftr" | "sldNum" | "hdr") | None => ts.filho("p:otherStyle"),
            Some(_) => ts.filho("p:bodyStyle"),
        });
        let heranca = Heranca { proprio: corpo, layout: no_layout.and_then(|n| n.filho("p:txBody")), mestre: no_mestre.and_then(|n| n.filho("p:txBody")), estilo_mestre, numero: ctx.numero };
        let texto = corpo.map(|c| texto::texto(c, &heranca)).unwrap_or_default();
        let papel = match tipo_ph.as_deref() {
            _ if o.fundo => Papel::Fundo,
            Some("title" | "ctrTitle") => Papel::Titulo,
            Some("subTitle") => Papel::Subtitulo,
            Some("body" | "obj") => Papel::Corpo,
            Some(_) if texto.is_empty() => return None,
            _ => Papel::Livre,
        };
        if tipo == Tipo::Texto && texto.is_empty() && !papel.do_layout() {
            return None;
        }
        // A margem interna do arquivo (`lIns`… em EMU; o padrão é 0,1" × 0,05"), na escala do slide.
        let margem_de = |nome: &str, padrao: f64| (heranca.corpos().iter().find_map(|b| b.num(nome)).unwrap_or(padrao) / EMU_POR_PT) as f32 * self.escala;
        let margem = [margem_de("lIns", 91_440.0), margem_de("tIns", 45_720.0), margem_de("rIns", 91_440.0), margem_de("bIns", 45_720.0)];
        let padrao = [MARGEM_X, MARGEM_Y, MARGEM_X, MARGEM_Y];
        let margem = margem.iter().zip(padrao).any(|(m, p)| (m - p).abs() > 0.01).then_some(margem);
        let el = Elemento {
            id: self.novo_id(),
            tipo,
            papel,
            x,
            y,
            largura: w,
            altura: h,
            rotacao: t.rotacao(xfrm),
            preenchimento,
            gradiente,
            contorno,
            espessura,
            texto,
            margem,
            // A ponta no fim do traço (`a:tailEnd`) vira a seta que o caminho desenha (`#SETA`).
            // Só no começo (`headEnd`): o caminho já veio ao contrário.
            dados: livre.map(|l| if seta { l.0 + "#SETA\n" } else { l.0 }).unwrap_or_default(),
            estilo: texto::estilo(corpo, &heranca, tema, self.escala),
            espacamento_letras: texto::espacamento_letras(corpo, &heranca, self.escala),
            // O PowerPoint já encolheu (ou não) a letra das caixas do layout; o nosso encolhimento ficaria por cima.
            sem_encolher: papel.do_layout(),
            ajustes: ajustes_da_forma(prst, geom, xfrm),
            sombra: self.sombra(com(&["a:effectLst"]), tema),
            ..Elemento::default()
        };
        if el.tipo != Tipo::Caminho || el.texto.is_empty() {
            return Some(vec![el]);
        }
        let caixa = Elemento { id: self.novo_id(), tipo: Tipo::Texto, preenchimento: String::new(), gradiente: None, contorno: String::new(), dados: String::new(), sombra: Default::default(), ..el.clone() };
        let papel = if o.fundo { Papel::Fundo } else { Papel::Livre };
        Some(vec![Elemento { texto: String::new(), papel, ..el }, caixa])
    }

    /// Uma tabela (`p:graphicFrame` com `a:tbl`): os textos das células (célula mesclada fica vazia), a cor
    /// do cabeçalho e a letra da primeira célula com texto. Antes de 20/11/2026 a tabela sumia ao abrir.
    fn tabela(&mut self, f: &No, t: Transformacao, ctx: &Contexto) -> Option<Elemento> {
        let tbl = f.caminho(&["a:graphic", "a:graphicData", "a:tbl"])?;
        let [x, y, w, h] = t.retangulo(f.filho("p:xfrm")?)?;
        let texto_da_celula = |tc: &No| -> String {
            let Some(corpo) = tc.filho("a:txBody") else { return String::new() };
            corpo.filhos("a:p").map(|p| {
                let mut linha = String::new();
                for r in &p.filhos {
                    match r.nome.as_str() {
                        "a:r" | "a:fld" => linha.push_str(r.filho("a:t").map_or("", |t| t.texto.as_str())),
                        "a:br" => linha.push('\n'),
                        _ => {}
                    }
                }
                linha
            }).collect::<Vec<_>>().join("\n")
        };
        let grade: Vec<Vec<String>> = tbl.filhos("a:tr").map(|tr| tr.filhos("a:tc").map(|tc| {
            let liga = |a: &str| matches!(tc.attr(a), Some("1" | "true"));
            if liga("hMerge") {
                featherslide_core::dados::COBERTA_ESQ.to_string()
            } else if liga("vMerge") {
                featherslide_core::dados::COBERTA_CIMA.to_string()
            } else {
                texto_da_celula(tc)
            }
        }).collect()).collect();
        if grade.is_empty() {
            return None;
        }
        let primeira = tbl.filho("a:tr").and_then(|tr| tr.filho("a:tc"));
        let preenchimento = primeira.and_then(|tc| tc.filho("a:tcPr")).and_then(|p| ctx.tema.preenchimento(p)).unwrap_or_default();
        let sz = tbl.filhos("a:tr").flat_map(|tr| tr.filhos("a:tc")).find_map(|tc| {
            let mut runs = Vec::new();
            tc.todos("a:rPr", &mut runs);
            runs.into_iter().find_map(|r| r.num("sz"))
        });
        let mut estilo = Elemento::default().estilo;
        if let Some(sz) = sz {
            estilo.tamanho = (sz / 100.0) as f32 * self.escala;
        }
        // A letra das células (a primeira com nome; "+mn-lt" e afins são do tema e ficam na nossa).
        let mut latinas = Vec::new();
        tbl.todos("a:latin", &mut latinas);
        if let Some(fonte) = latinas.into_iter().filter_map(|l| l.attr("typeface")).find(|f| !f.is_empty() && !f.starts_with('+')) {
            estilo.fonte = fonte.into();
        }
        // Faixas, 1ª coluna e totais (`a:tblPr`): sem `bandRow` a tabela não tem linhas alternadas.
        let tbl_pr = tbl.filho("a:tblPr");
        let opcao = |a: &str| f32::from(u8::from(tbl_pr.is_some_and(|p| matches!(p.attr(a), Some("1" | "true")))));
        let opcoes = if tbl_pr.is_some_and(|p| !p.attrs.is_empty()) {
            [opcao("bandRow"), opcao("firstCol"), opcao("lastRow")]
        } else {
            // `a:tblPr` sem marcas (o LibreOffice grava assim): as opções pelo visual das células.
            let celulas: Vec<Vec<&No>> = tbl.filhos("a:tr").map(|tr| tr.filhos("a:tc").collect()).collect();
            let celula = |r: usize, c: usize| celulas.get(r).and_then(|l| l.get(c)).copied();
            opcoes_pelo_visual(
                |r, c| celula(r, c).and_then(|tc| tc.filho("a:tcPr")).and_then(|p| ctx.tema.preenchimento(p)),
                |r, c| celula(r, c).is_some_and(|tc| { let mut v = Vec::new(); tc.todos("a:rPr", &mut v); v.first().is_some_and(|r| matches!(r.attr("b"), Some("1" | "true"))) }),
                grade.len(),
                grade.iter().map(Vec::len).max().unwrap_or(0),
            )
        };
        // As larguras das colunas (`a:gridCol`) e as alturas das linhas (`a:tr h`), depois das opções de
        // estilo padrão; todas iguais, ficam de fora.
        let larguras: Vec<f32> = tbl.filho("a:tblGrid").map_or(Vec::new(), |g| g.filhos("a:gridCol").filter_map(|c| c.num("w")).map(|w| w as f32).collect());
        let alturas: Vec<f32> = tbl.filhos("a:tr").filter_map(|tr| tr.num("h")).map(|h| h as f32).collect();
        let colunas = grade.iter().map(Vec::len).max().unwrap_or(0);
        let validas = |v: &[f32], k: usize| v.len() == k && v.iter().all(|w| *w > 0.0);
        let desiguais = |v: &[f32]| v.iter().any(|w| (w - v[0]).abs() > 1.0);
        let larguras = if validas(&larguras, colunas) { larguras } else { vec![1.0; colunas] };
        let alturas = if validas(&alturas, grade.len()) && desiguais(&alturas) { alturas } else { Vec::new() };
        let ajustes = if desiguais(&larguras) || !alturas.is_empty() {
            opcoes.into_iter().chain(larguras).chain(alturas).collect()
        } else if opcoes != [1.0, 0.0, 0.0] {
            opcoes.to_vec()
        } else {
            Vec::new()
        };
        Some(Elemento {
            id: self.novo_id(),
            tipo: Tipo::Tabela,
            ajustes,
            papel: Papel::Livre,
            x,
            y,
            largura: w,
            altura: h,
            preenchimento,
            dados: featherslide_core::dados::gravar_tabela(&grade),
            estilo,
            ..Elemento::default()
        })
    }

    /// Um gráfico (`p:graphicFrame` com `c:chart`): o tipo, o título e os valores guardados no próprio
    /// `chartN.xml` (o cache de `c:numRef`/`c:strRef` ou os `c:numLit`/`c:strLit`). A planilha embutida não
    /// é lida; cores das séries, eixos e rótulos ficam os nossos.
    fn grafico(&mut self, f: &No, t: Transformacao, ctx: &Contexto, o: Origem) -> Option<Elemento> {
        use featherslide_core::dados::{gravar_grafico, Grafico, COLUNAS_MAX, LINHAS_MAX};
        let rid = f.caminho(&["a:graphic", "a:graphicData", "c:chart"])?.attr("r:id")?;
        let alvo = o.ligacoes.get(rid)?.clone();
        let [x, y, w, h] = t.retangulo(f.filho("p:xfrm")?)?;
        let raiz = self.pac.xml(&alvo).ok()?;
        let grafico = raiz.filho("c:chart")?;
        let area = grafico.filho("c:plotArea")?;
        const TIPOS: [&str; 10] = ["c:barChart", "c:bar3DChart", "c:lineChart", "c:line3DChart", "c:pieChart", "c:pie3DChart", "c:doughnutChart", "c:areaChart", "c:scatterChart", "c:radarChart"];
        let corpo = area.filhos.iter().find(|n| TIPOS.contains(&n.nome.as_str()))?;
        let val = |n: &No, a: &str| n.filho(a).and_then(|v| v.attr("val")).map(str::to_string);
        let sufixo = |area_: bool| match val(corpo, "c:grouping").as_deref() {
            Some("stacked") => if area_ { "_empilhada" } else { "_empilhadas" },
            Some("percentStacked") => "_100",
            _ => "",
        };
        let tipo = match corpo.nome.as_str() {
            "c:barChart" | "c:bar3DChart" => format!("{}{}", if val(corpo, "c:barDir").as_deref() == Some("bar") { "barras" } else { "colunas" }, sufixo(false)),
            "c:lineChart" | "c:line3DChart" => "linhas".into(),
            "c:pieChart" | "c:pie3DChart" => "pizza".into(),
            "c:doughnutChart" => "rosca".into(),
            "c:areaChart" => format!("area{}", sufixo(true)),
            "c:scatterChart" => "dispersao".into(),
            _ => "radar".into(),
        };
        let pontos = pontos_da_serie;
        let series: Vec<&No> = corpo.filhos("c:ser").take(COLUNAS_MAX - 1).collect();
        if series.is_empty() {
            return None;
        }
        let dispersao = tipo == "dispersao";
        let (tag_cat, tag_val) = if dispersao { ("c:xVal", "c:yVal") } else { ("c:cat", "c:val") };
        let cats = pontos(series[0].filho(tag_cat));
        let valores: Vec<Vec<String>> = series.iter().map(|s| pontos(s.filho(tag_val))).collect();
        let linhas = valores.iter().map(Vec::len).chain([cats.len()]).max().unwrap_or(0).min(LINHAS_MAX - 1);
        // Na dispersão o canto é o nome da coluna x (não vai no .pptx; o padrão da galeria é "x").
        let mut grade = vec![std::iter::once(if dispersao { "x".to_string() } else { String::new() }).chain(series.iter().enumerate().map(|(i, s)| {
            s.filho("c:tx").map(|t| pontos(Some(t)).into_iter().next().or_else(|| t.filho("c:v").map(|v| v.texto.clone())).unwrap_or_else(|| texto_rico(t))).filter(|t| !t.is_empty()).unwrap_or_else(|| format!("Série {}", i + 1))
        })).collect::<Vec<_>>()];
        for c in 0..linhas {
            let mut l = vec![cats.get(c).cloned().unwrap_or_else(|| if dispersao { (c + 1).to_string() } else { format!("Categoria {}", c + 1) })];
            l.extend(valores.iter().map(|v| v.get(c).cloned().unwrap_or_default()));
            grade.push(l);
        }
        // Pizza e rosca desenham uma série só: as outras ficam de fora.
        if tipo == "pizza" || tipo == "rosca" {
            for l in &mut grade {
                l.truncate(2);
            }
        }
        // As cores do arquivo: de cada série (`c:spPr`; na linha, a do traço) ou, na pizza e na rosca, de cada fatia (`c:dPt`).
        let cor = |sp: Option<&No>, linha: bool| -> String {
            let traco = || sp.and_then(|p| p.filho("a:ln")).and_then(|l| ctx.tema.preenchimento(l));
            // Degradê (a área do "petro"): a primeira cor, como nas formas.
            let cheia = || sp.and_then(|p| ctx.tema.preenchimento(p).or_else(|| ctx.tema.gradiente(p).and_then(|g| g.pontos.first().map(|p| p.cor.clone()))));
            // Sem a transparência (`#rrggbbaa`): o gráfico pinta a cor cheia.
            (if linha { traco().or_else(cheia) } else { cheia().or_else(traco) }).map(|c| c.chars().take(7).collect()).unwrap_or_default()
        };
        let cores: Vec<String> = if tipo == "pizza" || tipo == "rosca" {
            let mut v = vec![String::new(); linhas];
            for d in series[0].filhos("c:dPt") {
                if let Some(i) = d.filho("c:idx").and_then(|i| i.num("val")).map(|i| i as usize).filter(|i| *i < linhas) {
                    v[i] = cor(d.filho("c:spPr"), false);
                }
            }
            v
        } else {
            let linha = matches!(tipo.as_str(), "linhas" | "radar" | "dispersao");
            let mut v: Vec<String> = series.iter().map(|s| cor(s.filho("c:spPr"), linha)).collect();
            // Colunas/barras de uma série com cor por barra (`c:dPt`, o "petro"): uma cor por categoria, a da série no resto.
            let barras = matches!(featherslide_core::dados::modo_do_tipo(&tipo).0, "colunas" | "barras");
            if barras && series.len() == 1 && linhas > 1 && series[0].filho("c:dPt").is_some() {
                let da_serie = v[0].clone();
                v = vec![da_serie; linhas];
                for d in series[0].filhos("c:dPt") {
                    if let Some(i) = d.filho("c:idx").and_then(|i| i.num("val")).map(|i| i as usize).filter(|i| *i < linhas) {
                        let c = cor(d.filho("c:spPr"), false);
                        if !c.is_empty() {
                            v[i] = c;
                        }
                    }
                }
            }
            v
        };
        let titulo = grafico.caminho(&["c:title", "c:tx", "c:rich"]).map(texto_rico).unwrap_or_default();
        let preenchimento = raiz.filho("c:spPr").and_then(|p| ctx.tema.preenchimento(p)).unwrap_or_default();
        Some(Elemento {
            id: self.novo_id(),
            tipo: Tipo::Grafico,
            papel: Papel::Livre,
            x,
            y,
            largura: w,
            altura: h,
            preenchimento,
            dados: gravar_grafico(&Grafico { tipo, titulo, grade, cores }),
            ..Elemento::default()
        })
    }

    /// O fundo com foto (`p:bg/p:bgPr/a:blipFill`) do primeiro da cadeia slide → layout → mestre que tem fundo.
    fn fundo_com_imagem(&mut self, arvore: &No, caminho: &str, ctx: &Contexto) -> featherslide_core::configuracao_slide::Fundo {
        let cadeia = [(Some(arvore), Some(caminho)), (ctx.layout.as_deref(), ctx.layout_c.as_deref()), (ctx.mestre.as_deref(), ctx.mestre_c.as_deref())];
        let Some((bg, c)) = cadeia.into_iter().find_map(|(a, c)| Some((a?.caminho(&["p:cSld", "p:bg"])?, c?))) else { return Default::default() };
        let Some(id) = bg.caminho(&["p:bgPr", "a:blipFill", "a:blip"]).and_then(|b| b.attr("r:embed")) else { return Default::default() };
        let Some(alvo) = self.pac.ligacoes(c).get(id).cloned().filter(|a| self.pac.tem(a)) else { return Default::default() };
        let Ok(bytes) = self.pac.parte(&alvo) else { return Default::default() };
        let tipo = if alvo.to_ascii_lowercase().ends_with(".png") { "image/png" } else { "image/jpeg" };
        featherslide_core::configuracao_slide::Fundo { tipo: "imagem".into(), imagem: base64::para_data_url(tipo, &bytes).into(), ..Default::default() }
    }

    /// Uma imagem (`p:pic`, ou `p:sp` preenchida com imagem): os bytes vêm da ligação e vão
    /// para a apresentação como `data:`. A geometria da forma recorta a imagem.
    fn imagem(&mut self, f: &No, t: Transformacao, ctx: &Contexto, o: Origem) -> Result<Option<Elemento>, String> {
        let sp_pr = f.filho("p:spPr");
        let Some(xfrm) = sp_pr.and_then(|s| s.filho("a:xfrm")) else { return Ok(None) };
        let Some([x, y, w, h]) = t.retangulo(xfrm) else { return Ok(None) };
        let blip_fill = f.filho("p:blipFill").or_else(|| f.caminho(&["p:spPr", "a:blipFill"]));
        let blip = blip_fill.and_then(|bf| bf.filho("a:blip"));
        let Some(alvo) = blip.and_then(|b| b.attr("r:embed")).and_then(|id| o.ligacoes.get(id)) else { return Ok(None) };
        if !self.pac.tem(alvo) {
            return Ok(None);
        }
        let mut bytes = self.pac.parte(alvo)?;
        let mut tipo = match alvo.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("svg") => "image/svg+xml",
            Some("bmp") => "image/bmp",
            Some("webp") => "image/webp",
            _ => "image/png",
        };
        if let Some(src_rect) = blip_fill.and_then(|bf| bf.filho("a:srcRect")) {
            if let Some((cortados, novo_tipo)) = cortar_imagem_src_rect(&bytes, src_rect) {
                bytes = cortados;
                tipo = novo_tipo;
            }
        }
        let geom = sp_pr.and_then(|s| s.filho("a:prstGeom"));
        let prst = geom.and_then(|g| g.attr("prst")).unwrap_or("rect");
        Ok(Some(Elemento {
            id: self.novo_id(),
            tipo: Tipo::Imagem,
            papel: if o.fundo { Papel::Fundo } else { Papel::Livre },
            x,
            y,
            largura: w,
            altura: h,
            rotacao: t.rotacao(xfrm),
            imagem: base64::para_data_url(tipo, &bytes).into(),
            recorte: recorte_da_imagem(prst),
            // Na imagem os ajustes são [deslocar x, deslocar y, zoom, raio do canto…]: o ajuste da forma vai no raio.
            ajustes: match recorte_da_imagem(prst) {
                Tipo::RetanguloArredondado => vec![0.0, 0.0, 1.0, ajustes_da_forma("roundRect", geom, xfrm)[0]],
                _ => Vec::new(),
            },
            sombra: self.sombra(sp_pr, &ctx.tema),
            // `a:alphaModFix amt="27000"`: a foto a 27 % (fundo esmaecido atrás do texto).
            opacidade: blip.and_then(|b| b.filho("a:alphaModFix")).and_then(|a| a.num("amt")).map_or(1.0, |v| (v / 100_000.0).clamp(0.0, 1.0) as f32),
            ..Elemento::default()
        }))
    }

    /// Os comentários do slide: o formato antigo (`p:cm`, autores em `commentAuthors.xml`) e o do
    /// PowerPoint 365 (`p188:cm` com respostas e "resolvido", autores em `authors.xml`).
    fn comentarios(&mut self, ligacoes: &HashMap<String, String>) -> Vec<Comentario> {
        let mut partes: Vec<&String> = ligacoes.values().filter(|c| c.contains("comments/")).collect();
        partes.sort();
        let mut autores: HashMap<String, String> = HashMap::new();
        for (arquivo, no) in [("ppt/commentAuthors.xml", "p:cmAuthor"), ("ppt/authors.xml", "p188:author")] {
            if let Ok(a) = self.pac.xml(arquivo) {
                autores.extend(a.filhos(no).filter_map(|n| Some((n.attr("id")?.to_string(), n.attr("name").unwrap_or("").to_string()))));
            }
        }
        // Data e hora, sem os milésimos e o fuso ("2026-12-01T10:00:00.000" → "2026-12-01T10:00:00").
        let data = |n: &No, attr: &str| n.attr(attr).map(|d| d.chars().take(19).collect()).unwrap_or_default();
        let autor = |n: &No| n.attr("authorId").and_then(|id| autores.get(id)).cloned().unwrap_or_default();
        let mut saida = Vec::new();
        for parte in partes {
            let Ok(arvore) = self.pac.xml(parte) else { continue };
            for cm in arvore.filhos.iter() {
                match cm.nome.as_str() {
                    "p:cm" => saida.push(Comentario { autor: autor(cm), texto: cm.filho("p:text").map(texto_corrido).unwrap_or_default(), data: data(cm, "dt"), resolvido: false }),
                    "p188:cm" => {
                        let resolvido = cm.attr("status") == Some("resolved");
                        let texto = |n: &No| n.filho("p188:txBody").map(paragrafos).unwrap_or_default();
                        saida.push(Comentario { autor: autor(cm), texto: texto(cm), data: data(cm, "created"), resolvido });
                        for r in cm.filho("p188:replyLst").into_iter().flat_map(|l| l.filhos("p188:reply")) {
                            saida.push(Comentario { autor: autor(r), texto: texto(r), data: data(r, "created"), resolvido });
                        }
                    }
                    _ => {}
                }
            }
        }
        saida.retain(|c| !c.texto.trim().is_empty());
        // Teto como o das outras listas lidas de fora (o .fsdz guarda tudo numa coluna de texto).
        saida.truncate(1000);
        saida
    }

    /// As anotações do apresentador (a caixa de corpo da página de anotações).
    fn notas(&mut self, ligacoes: &HashMap<String, String>) -> String {
        let Some(c) = ligada(ligacoes, "notesSlides/") else { return String::new() };
        let Ok(arvore) = self.pac.xml(&c) else { return String::new() };
        let mut formas = Vec::new();
        arvore.todos("p:sp", &mut formas);
        let corpo = formas.into_iter().find(|f| ph_de(f).is_some_and(|(t, _)| t == "body"));
        let heranca = Heranca { proprio: None, layout: None, mestre: None, estilo_mestre: None, numero: 0 };
        // As anotações são texto simples (o gravador separa só por `\n`): a quebra de linha vira parágrafo.
        corpo.and_then(|f| f.filho("p:txBody")).map(|tx| texto::texto(tx, &heranca).replace(featherslide_core::quadro::QUEBRA_DE_LINHA, "\n")).unwrap_or_default()
    }
}

/// Os pontos de uma série do gráfico (`c:pt idx`), cada um na posição do índice.
fn pontos_da_serie(n: Option<&No>) -> Vec<String> {
    let mut pts = Vec::new();
    if let Some(n) = n {
        n.todos("c:pt", &mut pts);
    }
    let mut v = Vec::new();
    for p in pts {
        let i = p.num("idx").map_or(v.len(), |i| i as usize);
        if i >= featherslide_core::dados::LINHAS_MAX {
            continue;
        }
        if v.len() <= i {
            v.resize(i + 1, String::new());
        }
        v[i] = p.filho("c:v").map_or(String::new(), |t| t.texto.trim().to_string());
    }
    v
}

/// O texto de um `c:rich` (título do gráfico, nome da série): os `a:t` juntos.
fn texto_rico(n: &No) -> String {
    let mut ts = Vec::new();
    n.todos("a:t", &mut ts);
    ts.iter().map(|t| t.texto.as_str()).collect::<String>()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn toda_geometria_gravada_volta_como_o_mesmo_tipo() {
        for t in Tipo::TODOS {
            // Texto/Retângulo dividem "rect"; o Círculo grava "ellipse" (volta Elipse, o mesmo desenho).
            if let Some(g) = gravar::geometria(t).filter(|_| !matches!(t, Tipo::Texto | Tipo::Circulo)) {
                assert_eq!(tipo_da_forma(g, true), t, "{g}");
            }
        }
    }
}
