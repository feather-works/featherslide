//! Tabela e gráfico de verdade: os dados (uma grade de textos, gravada em texto compacto no
//! `Elemento::dados`) e o desenho deles em **primitivas** (retângulos, linhas, setores e textos
//! já posicionados em pontos do slide). A interface só pinta as primitivas — a conta do
//! layout, das escalas e dos ângulos é toda daqui.

use serde::Serialize;

use crate::medida;
use crate::modelo::{Alinhamento, Elemento};

/// Uma grade de textos: linhas × colunas.
pub type Grade = Vec<Vec<String>>;

/// Uma peça do desenho de uma tabela ou de um gráfico, em pontos do slide.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "k")]
pub enum Primitiva {
    /// Curvas SVG preservadas: os segmentos são vetores, nunca uma imagem rasterizada.
    Vetor { segmentos: Vec<crate::vetores::Segmento>, par: bool, preenchimento: String, contorno: String, espessura: f32 },
    /// Retângulo; cor vazia = sem preenchimento / sem contorno.
    Ret { x: f32, y: f32, w: f32, h: f32, preenchimento: String, contorno: String, espessura: f32 },
    Linha { x1: f32, y1: f32, x2: f32, y2: f32, cor: String, espessura: f32 },
    /// Fatia de elipse (graus, horário a partir das 3 horas), centro e raio.
    Setor { cx: f32, cy: f32, r: f32, de: f32, ate: f32, preenchimento: String, contorno: String, espessura: f32 },
    /// Poligonal aberta.
    Poli { pontos: Vec<[f32; 2]>, cor: String, espessura: f32 },
    /// Polígono preenchido (os ícones).
    Poligono { pontos: Vec<[f32; 2]>, preenchimento: String },
    /// Caminho composto fechado; preserva os vazios internos das letras.
    Caminho { contornos: Vec<Vec<[f32; 2]>>, preenchimento: String, contorno: String, espessura: f32 },
    /// Texto ancorado em (`x`, `y`): `y` é o meio da linha; `alinh` diz se `x` é o começo
    /// (`e`), o centro (`c`) ou o fim (`d`) do texto.
    Texto { x: f32, y: f32, tamanho: f32, cor: String, negrito: bool, alinh: &'static str, texto: String },
}

// ------------------------------------------------------------------ texto compacto

fn escapar(c: &str) -> String {
    c.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

fn desescapar(c: &str) -> String {
    let mut saida = String::new();
    let mut it = c.chars();
    while let Some(ch) = it.next() {
        if ch != '\\' {
            saida.push(ch);
            continue;
        }
        match it.next() {
            Some('t') => saida.push('\t'),
            Some('n') => saida.push('\n'),
            Some(outro) => saida.push(outro),
            None => {}
        }
    }
    saida
}

/// A grade em texto: linhas separadas por `\n`, células por `\t` (com escape).
pub fn codificar(grade: &Grade) -> String {
    grade.iter().map(|l| l.iter().map(|c| escapar(c)).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n")
}

/// Tetos da grade lida (os mesmos do `.odp`): sem eles, 40 kB de Tabs e quebras pediam ~10 GB.
pub const LINHAS_MAX: usize = 1000;
pub const COLUNAS_MAX: usize = 64;

pub fn decodificar(texto: &str) -> Grade {
    if texto.is_empty() {
        return Vec::new();
    }
    texto.split('\n').take(LINHAS_MAX).map(|l| l.split('\t').take(COLUNAS_MAX).map(desescapar).collect()).collect()
}

/// Deixa a grade retangular (todas as linhas com o mesmo número de colunas) e com ao menos 1×1.
fn retangular(mut g: Grade) -> Grade {
    if g.is_empty() {
        g.push(vec![String::new()]);
    }
    let colunas = g.iter().map(Vec::len).max().unwrap_or(1).max(1);
    for l in &mut g {
        l.resize(colunas, String::new());
    }
    g
}

pub fn ler_tabela(e: &Elemento) -> Grade {
    retangular(decodificar(&e.dados))
}

pub fn gravar_tabela(g: &Grade) -> String {
    codificar(g)
}

/// O gráfico: o tipo (`colunas`, `barras`, `linhas`, `pizza`), o título e a grade de dados
/// (linha 0 = nomes das séries a partir da coluna 1; coluna 0 = nomes das categorias).
#[derive(Clone, Debug, PartialEq)]
pub struct Grafico {
    pub tipo: String,
    pub titulo: String,
    pub grade: Grade,
    /// A cor de cada série (na pizza e na rosca, de cada fatia), `#rrggbb`; vazia = a da paleta. Vem do `.pptx`;
    /// fica no 3º campo do cabeçalho de `dados`, separada por `;` (arquivo antigo: sem o campo, a paleta de sempre).
    pub cores: Vec<String>,
}

/// Uma cor `#rrggbb` que dá para pintar.
fn cor_valida(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn ler_grafico(e: &Elemento) -> Grafico {
    let mut linhas = decodificar(&e.dados);
    let cabeca = if linhas.is_empty() { Vec::new() } else { linhas.remove(0) };
    let tipo = cabeca.first().cloned().filter(|t| !t.is_empty()).unwrap_or_else(|| "colunas".into());
    let titulo = cabeca.get(1).cloned().unwrap_or_default();
    // Até 256 cores; a que não é `#rrggbb` fica vazia (vale a da paleta), sem tirar as outras do lugar.
    let cores = cabeca.get(2).map_or_else(Vec::new, |c| c.split(';').take(256).map(|c| if cor_valida(c) { c.to_string() } else { String::new() }).collect());
    Grafico { tipo, titulo, grade: retangular(linhas), cores }
}

pub fn gravar_grafico(g: &Grafico) -> String {
    let mut cabeca = vec![g.tipo.clone(), g.titulo.clone()];
    if g.cores.iter().any(|c| !c.is_empty()) {
        cabeca.push(g.cores.join(";"));
    }
    let mut tudo = vec![cabeca];
    tudo.extend(g.grade.iter().cloned());
    codificar(&tudo)
}

/// Os dados de exemplo de um gráfico novo.
pub fn grafico_exemplo(tipo: &str) -> Grafico {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let titulo = match tipo {
        "barras" => "Gráfico de barras",
        "pizza" => "Gráfico de pizza",
        "rosca" => "Gráfico de rosca",
        "area" => "Gráfico de área",
        "linhas" => "Gráfico de linhas",
        "dispersao" => "Gráfico de dispersão",
        "radar" => "Gráfico de radar",
        t if t.ends_with("_100") => "Gráfico 100% empilhado",
        t if t.contains("empilhad") => "Gráfico empilhado",
        _ => "Gráfico de colunas",
    };
    let grade = if tipo == "pizza" || tipo == "rosca" {
        vec![s(&["", "Vendas"]), s(&["Produto A", "45"]), s(&["Produto B", "30"]), s(&["Produto C", "25"])]
    } else if tipo == "dispersao" {
        // Na dispersão a 1ª coluna é o valor de x.
        vec![s(&["x", "Série 1", "Série 2"]), s(&["1", "12", "20"]), s(&["2.5", "30", "26"]), s(&["4", "22", "41"]), s(&["6", "48", "35"]), s(&["8", "40", "58"])]
    } else {
        vec![s(&["", "Série 1", "Série 2"]), s(&["Categoria 1", "40", "28"]), s(&["Categoria 2", "55", "42"]), s(&["Categoria 3", "35", "60"]), s(&["Categoria 4", "70", "50"])]
    };
    Grafico { tipo: tipo.into(), titulo: titulo.into(), grade, cores: Vec::new() }
}

// ------------------------------------------------------------------ tabela

const PASSO: f32 = 1.2;
const MARGEM_CELULA: f32 = 6.0;

fn ret(x: f32, y: f32, w: f32, h: f32, preenchimento: &str, contorno: &str, espessura: f32) -> Primitiva {
    Primitiva::Ret { x, y, w, h, preenchimento: preenchimento.into(), contorno: contorno.into(), espessura }
}

fn texto(x: f32, y: f32, tamanho: f32, cor: &str, negrito: bool, alinh: &'static str, t: &str) -> Primitiva {
    Primitiva::Texto { x, y, tamanho, cor: cor.into(), negrito, alinh, texto: t.into() }
}

fn caixa(e: &Elemento) -> (f32, f32, f32, f32) {
    (e.x.min(e.x + e.largura), e.y.min(e.y + e.altura), e.largura.abs(), e.altura.abs())
}

/// As medidas das `m` colunas e das `n` linhas, em fração da tabela (cada lista soma 1). Ficam em
/// `Elemento::ajustes` depois das três opções de estilo: as `m` das colunas e, se alguma linha mudou,
/// as `n` das linhas. Com outra contagem (arquivo de antes, grade trocada por fora), todas iguais.
fn fracoes(e: &Elemento, n: usize, m: usize) -> (Vec<f32>, Vec<f32>) {
    let v = e.ajustes.get(3..).unwrap_or_default();
    let validas = |v: &[f32]| v.iter().all(|f| f.is_finite() && *f > 0.0);
    let normal = |v: &[f32]| {
        let soma: f32 = v.iter().sum();
        v.iter().map(|f| f / soma).collect::<Vec<_>>()
    };
    let iguais = |k: usize| vec![1.0 / k.max(1) as f32; k];
    let colunas = if (v.len() == m || v.len() == m + n) && validas(&v[..m]) { normal(&v[..m]) } else { iguais(m) };
    let linhas = if v.len() == m + n && validas(&v[m..]) { normal(&v[m..]) } else { iguais(n) };
    (colunas, linhas)
}

/// A largura de cada uma das `m` colunas, em fração da tabela (somam 1).
pub fn fracoes_colunas(e: &Elemento, m: usize) -> Vec<f32> {
    fracoes(e, ler_tabela(e).len(), m).0
}

/// A altura de cada linha, em fração da tabela (somam 1).
pub fn fracoes_linhas(e: &Elemento) -> Vec<f32> {
    let g = ler_tabela(e);
    fracoes(e, g.len(), g[0].len()).1
}

fn gravar_fracoes(e: &mut Elemento, colunas: Vec<f32>, linhas: Vec<f32>) {
    let opcoes = opcoes_tabela(e).map(|v| if v { 1.0 } else { 0.0 });
    let linhas_iguais = linhas.iter().all(|f| (f - linhas[0]).abs() < 1e-6);
    e.ajustes = opcoes.into_iter().chain(colunas).chain(if linhas_iguais { Vec::new() } else { linhas }).collect();
}

/// Onde começa cada faixa e onde termina a última (`k + 1` posições, em pontos do slide).
fn bordas(origem: f32, tamanho: f32, fr: &[f32]) -> Vec<f32> {
    let mut b = vec![origem];
    let mut acc = origem;
    for f in fr {
        acc += f * tamanho;
        b.push(acc);
    }
    b
}

/// As bordas das colunas (x) e das linhas (y) da tabela, em pontos do slide.
fn grade_bordas(e: &Elemento) -> (Vec<f32>, Vec<f32>) {
    let g = ler_tabela(e);
    let (x, y, w, h) = caixa(e);
    let (col, lin) = fracoes(e, g.len(), g[0].len());
    (bordas(x, w, &col), bordas(y, h, &lin))
}

/// As divisas internas da tabela (sem as bordas de fora): x entre as colunas e y entre as linhas,
/// onde se arrasta para mudar a medida.
pub fn divisas(e: &Elemento) -> (Vec<f32>, Vec<f32>) {
    let (bx, by) = grade_bordas(e);
    (bx[1..bx.len() - 1].to_vec(), by[1..by.len() - 1].to_vec())
}

/// A tabela com a divisa `divisa` (0 = depois da 1ª coluna, ou da 1ª linha se `linha`) levada a
/// `pos` (x ou y do slide): só as duas vizinhas mudam, e nenhuma fica com menos de 12 pt.
pub fn mover_divisa(e: &mut Elemento, divisa: usize, pos: f32, linha: bool) -> bool {
    let g = ler_tabela(e);
    let (n, m) = (g.len(), g[0].len());
    let (_, _, w, h) = caixa(e);
    let total = if linha { h } else { w };
    let k = if linha { n } else { m };
    if divisa + 1 >= k || total <= 0.0 || !pos.is_finite() {
        return false;
    }
    let (bx, by) = grade_bordas(e);
    let b = if linha { by } else { bx };
    let minimo = 12.0_f32.min((b[divisa + 2] - b[divisa]) / 2.0);
    let pos = pos.clamp(b[divisa] + minimo, b[divisa + 2] - minimo);
    let (mut col, mut lin) = fracoes(e, n, m);
    let fr = if linha { &mut lin } else { &mut col };
    fr[divisa] = (pos - b[divisa]) / total;
    fr[divisa + 1] = (b[divisa + 2] - pos) / total;
    gravar_fracoes(e, col, lin);
    true
}

/// Depois de a grade mudar de `antes` para `depois` (linhas, colunas; inseridas ou apagadas no fim),
/// as medidas das que ficaram seguem; as novas entram com a medida média.
pub fn seguir_medidas(e: &mut Elemento, antes: (usize, usize), depois: (usize, usize)) {
    if e.ajustes.len() <= 3 || antes == depois {
        return;
    }
    let (col, lin) = fracoes(e, antes.0, antes.1);
    let refazer = |fr: Vec<f32>, k: usize| -> Vec<f32> {
        let media = fr.iter().sum::<f32>() / fr.len().max(1) as f32;
        let mut v: Vec<f32> = fr.into_iter().take(k).collect();
        v.resize(k, media);
        let soma: f32 = v.iter().sum();
        v.into_iter().map(|f| f / soma).collect()
    };
    gravar_fracoes(e, refazer(col, depois.1), refazer(lin, depois.0));
}

// ------------------------------------------------------------------ células mescladas

/// Célula coberta por uma mesclagem, com a dona à esquerda (o `hMerge` do .pptx) ou acima
/// (`vMerge`). Como no .pptx, a marca fica na própria célula: o texto compacto e o `.fsdz` não mudam.
pub const COBERTA_ESQ: &str = "\u{1}";
pub const COBERTA_CIMA: &str = "\u{2}";

pub fn coberta(texto: &str) -> bool {
    texto == COBERTA_ESQ || texto == COBERTA_CIMA
}

/// A célula dona da mesclagem que cobre (`r`, `c`); ela mesma, se não está coberta.
pub fn dona(g: &Grade, mut r: usize, mut c: usize) -> (usize, usize) {
    loop {
        match g[r][c].as_str() {
            COBERTA_ESQ if c > 0 => c -= 1,
            COBERTA_CIMA if r > 0 => r -= 1,
            _ => return (r, c),
        }
    }
}

/// Quantas linhas e colunas a célula dona (`r`, `c`) ocupa.
pub fn extensao(g: &Grade, r: usize, c: usize) -> (usize, usize) {
    let colunas = 1 + (c + 1..g[r].len()).take_while(|&k| coberta(&g[r][k]) && dona(g, r, k) == (r, c)).count();
    let linhas = 1 + (r + 1..g.len()).take_while(|&k| coberta(&g[k][c]) && dona(g, k, c) == (r, c)).count();
    (linhas, colunas)
}

/// Junta numa célula o retângulo entre `a` e `b` (linha, coluna), crescendo até não cortar outra
/// mesclagem. Os textos das células juntadas ficam na dona, um por linha. `false` se não juntou nada.
pub fn mesclar(g: &mut Grade, a: (usize, usize), b: (usize, usize)) -> bool {
    let (n, m) = (g.len(), g.first().map_or(0, Vec::len));
    let (mut r0, mut c0, mut r1, mut c1) = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
    if r1 >= n || c1 >= m {
        return false;
    }
    // Cada dona é medida uma vez só (medir por célula, numa mesclagem grande, levava minutos).
    let mut vistas = std::collections::HashSet::new();
    loop {
        let (mut nr0, mut nc0, mut nr1, mut nc1) = (r0, c0, r1, c1);
        for r in r0..=r1 {
            for c in c0..=c1 {
                if !coberta(&g[r][c]) && !vistas.insert((r, c)) {
                    continue;
                }
                let (dr, dc) = dona(g, r, c);
                if (dr, dc) != (r, c) && !vistas.insert((dr, dc)) {
                    continue;
                }
                let (rs, cs) = extensao(g, dr, dc);
                (nr0, nc0, nr1, nc1) = (nr0.min(dr), nc0.min(dc), nr1.max(dr + rs - 1), nc1.max(dc + cs - 1));
            }
        }
        if (nr0, nc0, nr1, nc1) == (r0, c0, r1, c1) {
            break;
        }
        (r0, c0, r1, c1) = (nr0, nc0, nr1, nc1);
    }
    if (r0, c0) == (r1, c1) || extensao(g, r0, c0) == (r1 - r0 + 1, c1 - c0 + 1) {
        return false;
    }
    let mut textos = Vec::new();
    for r in r0..=r1 {
        for c in c0..=c1 {
            let t = std::mem::take(&mut g[r][c]);
            if !t.is_empty() && !coberta(&t) {
                textos.push(t);
            }
            g[r][c] = if r == r0 { COBERTA_ESQ } else if c == c0 { COBERTA_CIMA } else { COBERTA_ESQ }.to_string();
        }
    }
    g[r0][c0] = textos.join("\n");
    true
}

/// Desfaz a mesclagem que cobre (`r`, `c`): as células cobertas voltam vazias. `false` se não havia.
pub fn dividir(g: &mut Grade, r: usize, c: usize) -> bool {
    let (dr, dc) = dona(g, r, c);
    let (rs, cs) = extensao(g, dr, dc);
    for linha in g.iter_mut().skip(dr).take(rs) {
        for celula in linha.iter_mut().skip(dc).take(cs) {
            if coberta(celula) {
                celula.clear();
            }
        }
    }
    rs * cs > 1
}

/// O retângulo (x, y, largura, altura) da célula (`linha`, `coluna`); numa mesclagem, o da mesclagem toda.
pub fn celula_retangulo(e: &Elemento, linha: usize, coluna: usize) -> Option<[f32; 4]> {
    let g = ler_tabela(e);
    let (n, m) = (g.len(), g[0].len());
    if linha >= n || coluna >= m {
        return None;
    }
    let (linha, coluna) = dona(&g, linha, coluna);
    let (rs, cs) = extensao(&g, linha, coluna);
    let (bx, by) = grade_bordas(e);
    Some([bx[coluna], by[linha], bx[coluna + cs] - bx[coluna], by[linha + rs] - by[linha]])
}

/// A célula sob o ponto (x, y) do slide.
pub fn celula_no_ponto(e: &Elemento, px: f32, py: f32) -> Option<(usize, usize)> {
    let g = ler_tabela(e);
    let (n, m) = (g.len(), g[0].len());
    let (x, y, w, h) = caixa(e);
    if px < x || py < y || px > x + w || py > y + h || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let (bx, by) = grade_bordas(e);
    let c = bx[1..].iter().position(|&b| px <= b).unwrap_or(m - 1);
    let r = by[1..].iter().position(|&b| py <= b).unwrap_or(n - 1);
    Some(dona(&g, r, c))
}

/// As opções de estilo de uma tabela, guardadas em `Elemento::ajustes` (como os ajustes das formas):
/// `[linhas alternadas, primeira coluna destacada, linha de totais]`, 1 = ligado. Sem ajustes, só as
/// linhas alternadas (o desenho de sempre).
pub fn opcoes_tabela(e: &Elemento) -> [bool; 3] {
    let liga = |i: usize, padrao: bool| e.ajustes.get(i).map_or(padrao, |v| *v > 0.5);
    [liga(0, true), liga(1, false), liga(2, false)]
}

/// A cor escura pede letra branca (a soma dos canais abaixo da metade).
pub fn cor_escura(cor: &str) -> bool {
    let c = |i: usize| u32::from_str_radix(cor.get(1 + 2 * i..3 + 2 * i).unwrap_or("ff"), 16).unwrap_or(255);
    cor.len() >= 7 && c(0) * 299 + c(1) * 587 + c(2) * 114 < 140_000
}

/// A grade de um texto colado de planilha (células por Tab, linhas por quebra), se for uma grade:
/// pelo menos duas células e algum Tab. As linhas ficam com o mesmo número de colunas.
pub fn grade_colada(texto: &str) -> Option<Grade> {
    let texto = texto.replace("\r\n", "\n");
    let texto = texto.trim_end_matches('\n');
    if !texto.contains('\t') {
        return None;
    }
    let grade: Grade = texto.split('\n').map(|l| l.split('\t').map(|c| c.trim().to_string()).collect()).collect();
    (grade.iter().map(Vec::len).sum::<usize>() >= 2).then(|| retangular(grade))
}

pub fn primitivas_tabela(e: &Elemento) -> Vec<Primitiva> {
    let g = ler_tabela(e);
    let n = g.len();
    let [faixas, primeira_coluna, totais] = opcoes_tabela(e);
    let (bordas, bordas_y) = grade_bordas(e);
    let borda = if e.espessura <= 0.0 { "" } else if e.contorno.is_empty() { "#bdc1c6" } else { e.contorno.as_str() };
    let cabecalho = if e.preenchimento.is_empty() { "#e8f0fe" } else { e.preenchimento.as_str() };
    let est = &e.estilo;
    let mut p = Vec::new();
    for (r, linha) in g.iter().enumerate() {
        for (c, celula) in linha.iter().enumerate() {
            if dona(&g, r, c) != (r, c) {
                continue;
            }
            let celula = if coberta(celula) { "" } else { celula.as_str() };
            let (rs, cs) = extensao(&g, r, c);
            let (cx, cy, cw, rh) = (bordas[c], bordas_y[r], bordas[c + cs] - bordas[c], bordas_y[r + rs] - bordas_y[r]);
            let destaque = r == 0 || (totais && r + 1 == n && n > 1);
            let faixa = if e.preenchimento.is_empty() { "#f8f9fa".to_string() } else { mistura_branco(cabecalho, 0.85) };
            let fundo = if destaque { cabecalho } else if faixas && r % 2 == 0 { faixa.as_str() } else { "#ffffff" };
            p.push(ret(cx, cy, cw, rh, fundo, borda, e.espessura));
            if celula.is_empty() {
                continue;
            }
            let negrito = est.negrito || destaque || (primeira_coluna && c == 0);
            let cor_texto = if destaque && cor_escura(cabecalho) { "#ffffff" } else { est.cor.as_str() };
            let util = (cw - 2.0 * MARGEM_CELULA).max(est.tamanho);
            let mut linhas: Vec<String> = celula.split('\n').flat_map(|par| medida::quebrar_na_fonte(par, est.tamanho, negrito, false, &est.fonte, util)).collect();
            let cabem = ((rh / (est.tamanho * PASSO)).floor() as usize).max(1);
            linhas.truncate(cabem);
            let k = linhas.len() as f32;
            for (i, l) in linhas.iter().enumerate() {
                let ty = cy + rh / 2.0 + (i as f32 - (k - 1.0) / 2.0) * est.tamanho * PASSO;
                let (tx, alinh) = match est.alinhamento {
                    Alinhamento::Centro => (cx + cw / 2.0, "c"),
                    Alinhamento::Direita => (cx + cw - MARGEM_CELULA, "d"),
                    _ => (cx + MARGEM_CELULA, "e"),
                };
                p.push(texto(tx, ty, est.tamanho, cor_texto, negrito, alinh, l));
            }
        }
    }
    p
}

// ------------------------------------------------------------------ gráfico

const CORES: [&str; 6] = ["#1a73e8", "#34a853", "#fbbc04", "#ea4335", "#8e24aa", "#00acc1"];
const CINZA: &str = "#5f6368";
const GRADE: &str = "#e0e3e7";

/// `cor` clareada com branco (`t` = 0 é a cor, 1 é branco).
fn mistura_branco(cor: &str, t: f32) -> String {
    let c = |i: usize| u8::from_str_radix(cor.get(1 + 2 * i..3 + 2 * i).unwrap_or("00"), 16).unwrap_or(0) as f32;
    let m = |i: usize| (c(i) + (255.0 - c(i)) * t).round() as u8;
    format!("#{:02x}{:02x}{:02x}", m(0), m(1), m(2))
}

/// O valor de uma célula do gráfico, de 0 a 10^15: `inf` vira 0 e o teto deixa a escala finita
/// (com o topo infinito, o laço da grade não acabava).
pub fn numero(s: &str) -> f32 {
    s.trim().replace(',', ".").parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, 1e15)
}

fn formatar(v: f32) -> String {
    if (v - v.round()).abs() < 0.005 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.1}")
    }
}

/// O passo "redondo" da escala e o topo dela, para ~4 divisões.
fn escala_bonita(maximo: f32) -> (f32, f32) {
    let m = maximo.max(1e-6);
    let bruto = m / 4.0;
    let mag = 10f32.powf(bruto.log10().floor());
    let norm = bruto / mag;
    let passo = mag * if norm <= 1.0 { 1.0 } else if norm <= 2.0 { 2.0 } else if norm <= 2.5 { 2.5 } else if norm <= 5.0 { 5.0 } else { 10.0 };
    (passo, passo * (m / passo).ceil().max(1.0))
}

/// Corta o texto com reticências para caber em `max` pontos.
fn caber(t: &str, tamanho: f32, max: f32) -> String {
    if medida::largura(t, tamanho, false) <= max {
        return t.to_string();
    }
    // Nenhuma letra é mais estreita que ~0,2 do tamanho: corta antes, senão um título de 20 mil
    // letras media o texto inteiro a cada letra tirada (0,7 s por desenho).
    let cabe = (max / (tamanho * 0.2).max(0.1)).max(0.0) as usize + 1;
    let mut s: String = t.chars().take(cabe).collect();
    while !s.is_empty() && medida::largura(&format!("{s}…"), tamanho, false) > max {
        s.pop();
    }
    format!("{s}…")
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Empilhar {
    Nao,
    Sim,
    Cem,
}

/// O desenho de base (`colunas`, `barras`, `area`…) e o empilhamento do tipo:
/// `colunas_empilhadas`, `barras_100`, `area_empilhada`…
pub fn modo_do_tipo(tipo: &str) -> (&str, Empilhar) {
    let base = tipo.split('_').next().unwrap_or(tipo);
    let modo = if tipo.ends_with("_100") { Empilhar::Cem } else if tipo.contains("_empilhad") { Empilhar::Sim } else { Empilhar::Nao };
    (base, modo)
}

/// Colunas ou barras de uma série só com mais de uma cor guardada: cada barra tem a sua (o `c:dPt` do .pptx),
/// como as fatias da pizza.
pub fn cor_por_barra(g: &Grafico) -> bool {
    matches!(modo_do_tipo(&g.tipo).0, "colunas" | "barras") && g.grade.first().is_some_and(|l| l.len() == 2) && g.cores.len() > 1
}

pub fn primitivas_grafico(e: &Elemento) -> Vec<Primitiva> {
    let g = ler_grafico(e);
    let (x, y, w, h) = caixa(e);
    let fundo = if e.preenchimento.is_empty() { "#ffffff" } else { e.preenchimento.as_str() };
    let borda = if e.contorno.is_empty() { "#dadce0" } else { e.contorno.as_str() };
    let mut p = vec![ret(x, y, w, h, fundo, borda, 1.0)];
    let cats: Vec<&str> = g.grade.iter().skip(1).map(|l| l[0].as_str()).collect();
    let series: Vec<&str> = g.grade[0].iter().skip(1).map(String::as_str).collect();
    if cats.is_empty() || series.is_empty() {
        p.push(texto(x + w / 2.0, y + h / 2.0, 13.0, CINZA, false, "c", "Sem dados"));
        return p;
    }
    let pizza = g.tipo == "pizza" || g.tipo == "rosca";
    let com_legenda = !pizza && (series.len() > 1 || g.tipo == "dispersao");
    // Empilhado: cada série começa onde a anterior terminou; 100%: a pilha da categoria vira 100.
    let (base, modo) = modo_do_tipo(&g.tipo);
    let mut d = Desenho {
        g: &g,
        por_barra: cor_por_barra(&g),
        caixa: (x, y, w, h),
        cats,
        series,
        modo,
        maximo: 0.0,
        topo_titulo: if g.titulo.is_empty() { 0.0 } else { 34.0 },
        com_legenda,
        rodape: if com_legenda { 24.0 } else { 0.0 },
    };
    d.maximo = match modo {
        Empilhar::Cem => 100.0,
        _ => (0..d.cats.len()).flat_map(|c| (0..d.series.len()).map(move |s| (c, s))).map(|(c, s)| d.faixa(c, s).1).fold(0.0, f32::max),
    };
    if !g.titulo.is_empty() {
        p.push(texto(x + w / 2.0, y + 20.0, 15.0, "#202124", true, "c", &caber(&g.titulo, 15.0, w - 20.0)));
    }
    match base {
        "dispersao" => d.dispersao(&mut p),
        "radar" => d.radar(&mut p),
        "pizza" | "rosca" => d.pizza(&mut p, fundo),
        "barras" => d.barras(&mut p),
        tipo => d.colunas(&mut p, tipo),
    }
    p
}

/// O que todos os tipos de gráfico usam para desenhar: a caixa, os nomes, o empilhamento e a escala.
struct Desenho<'a> {
    g: &'a Grafico,
    por_barra: bool,
    caixa: (f32, f32, f32, f32),
    cats: Vec<&'a str>,
    series: Vec<&'a str>,
    modo: Empilhar,
    maximo: f32,
    topo_titulo: f32,
    com_legenda: bool,
    rodape: f32,
}

impl Desenho<'_> {
    /// A cor da série `i` (na pizza e na rosca, da fatia): a do arquivo ou a da paleta.
    fn cor_de(&self, i: usize) -> &str {
        self.g.cores.get(i).map(String::as_str).filter(|c| !c.is_empty()).unwrap_or(CORES[i % CORES.len()])
    }

    fn valor(&self, c: usize, s: usize) -> f32 {
        self.g.grade.get(c + 1).and_then(|l| l.get(s + 1)).map_or(0.0, |v| numero(v))
    }

    fn soma(&self, c: usize, ate: usize) -> f32 {
        (0..ate).map(|k| self.valor(c, k)).sum()
    }

    fn faixa(&self, c: usize, s: usize) -> (f32, f32) {
        match self.modo {
            Empilhar::Nao => (0.0, self.valor(c, s)),
            Empilhar::Sim => (self.soma(c, s), self.soma(c, s + 1)),
            Empilhar::Cem => {
                let total = self.soma(c, self.series.len());
                if total <= 0.0 { (0.0, 0.0) } else { (100.0 * self.soma(c, s) / total, 100.0 * self.soma(c, s + 1) / total) }
            }
        }
    }

    fn rotulo_eixo(&self, v: f32) -> String {
        if self.modo == Empilhar::Cem { format!("{}%", formatar(v)) } else { formatar(v) }
    }

    fn legenda(&self, p: &mut Vec<Primitiva>, nomes: &[&str], x0: f32, y0: f32, vertical: bool, largura: f32) {
        let mut cx = x0;
        for (i, n) in nomes.iter().enumerate() {
            let cor = self.cor_de(i);
            let nome = caber(n, 11.0, largura.min(110.0));
            if vertical {
                p.push(ret(x0, y0 + i as f32 * 20.0 - 5.0, 10.0, 10.0, cor, "", 0.0));
                p.push(texto(x0 + 16.0, y0 + i as f32 * 20.0, 11.0, CINZA, false, "e", &nome));
            } else {
                p.push(ret(cx, y0 - 5.0, 10.0, 10.0, cor, "", 0.0));
                p.push(texto(cx + 14.0, y0, 11.0, CINZA, false, "e", &nome));
                cx += 14.0 + medida::largura(&nome, 11.0, false) + 18.0;
            }
        }
    }

    /// A legenda das séries embaixo, quando há mais de uma.
    fn legenda_embaixo(&self, p: &mut Vec<Primitiva>) {
        let (x, y, _, h) = self.caixa;
        self.legenda(p, &self.series, x + 16.0, y + h - 14.0, false, 110.0);
    }

    fn dispersao(&self, p: &mut Vec<Primitiva>) {
        let (x, y, w, h) = self.caixa;
        let (cats, series) = (&self.cats, &self.series);
        let (px, py) = (x + 44.0, y + self.topo_titulo + 12.0);
        let (pw, ph) = (w - 44.0 - 16.0, h - self.topo_titulo - 12.0 - 30.0 - self.rodape);
        let xs: Vec<f32> = (0..cats.len()).map(|c| numero(cats[c])).collect();
        let (passo_x, topo_x) = escala_bonita(xs.iter().copied().fold(0.0, f32::max));
        let (passo, topo) = escala_bonita(self.maximo);
        let mut v = 0.0;
        while v <= topo + passo * 0.01 {
            let gy = py + ph - ph * v / topo;
            p.push(Primitiva::Linha { x1: px, y1: gy, x2: px + pw, y2: gy, cor: GRADE.into(), espessura: 1.0 });
            p.push(texto(px - 6.0, gy, 10.0, CINZA, false, "d", &formatar(v)));
            v += passo;
        }
        let mut v = 0.0;
        while v <= topo_x + passo_x * 0.01 {
            p.push(texto(px + pw * v / topo_x, py + ph + 14.0, 10.0, CINZA, false, "c", &formatar(v)));
            v += passo_x;
        }
        for s in 0..series.len() {
            let cor = self.cor_de(s);
            for (c, vx) in xs.iter().enumerate() {
                let (qx, qy) = (px + pw * vx / topo_x, py + ph - ph * self.valor(c, s) / topo);
                p.push(Primitiva::Setor { cx: qx, cy: qy, r: 4.5, de: 0.0, ate: 359.99, preenchimento: cor.into(), contorno: "#ffffff".into(), espessura: 1.0 });
            }
        }
        p.push(Primitiva::Linha { x1: px, y1: py + ph, x2: px + pw, y2: py + ph, cor: CINZA.into(), espessura: 1.0 });
        p.push(Primitiva::Linha { x1: px, y1: py, x2: px, y2: py + ph, cor: CINZA.into(), espessura: 1.0 });
        self.legenda_embaixo(p);
    }

    fn radar(&self, p: &mut Vec<Primitiva>) {
        let (x, y, w, h) = self.caixa;
        let (cats, series) = (&self.cats, &self.series);
        let area_y = y + self.topo_titulo + 18.0;
        let area_h = h - self.topo_titulo - 36.0 - self.rodape;
        let r = (area_h.min(w - 120.0) / 2.0).max(10.0);
        let (cx, cy) = (x + w / 2.0, area_y + area_h / 2.0);
        let (passo, topo) = escala_bonita(self.maximo);
        let k = cats.len().max(3);
        let ponto = |i: usize, f: f32| {
            let a = (-90.0 + 360.0 * i as f32 / k as f32).to_radians();
            [cx + a.cos() * r * f, cy + a.sin() * r * f]
        };
        let mut v = passo;
        while v <= topo + passo * 0.01 {
            let mut anel: Vec<[f32; 2]> = (0..k).map(|i| ponto(i, v / topo)).collect();
            anel.push(anel[0]);
            p.push(Primitiva::Poli { pontos: anel, cor: GRADE.into(), espessura: 1.0 });
            v += passo;
        }
        for (i, cat) in cats.iter().enumerate() {
            let [ex, ey] = ponto(i, 1.0);
            p.push(Primitiva::Linha { x1: cx, y1: cy, x2: ex, y2: ey, cor: GRADE.into(), espessura: 1.0 });
            let [lx, ly] = ponto(i, 1.12);
            let alinh = if (lx - cx).abs() < 2.0 { "c" } else if lx > cx { "e" } else { "d" };
            p.push(texto(lx, ly, 11.0, CINZA, false, alinh, &caber(cat, 11.0, 90.0)));
        }
        for s in 0..series.len() {
            let cor = self.cor_de(s);
            let mut pontos: Vec<[f32; 2]> = (0..cats.len()).map(|c| ponto(c, self.valor(c, s) / topo)).collect();
            p.push(Primitiva::Poligono { pontos: pontos.clone(), preenchimento: mistura_branco(cor, 0.7) });
            pontos.push(pontos[0]);
            p.push(Primitiva::Poli { pontos, cor: cor.into(), espessura: 2.0 });
        }
        if self.com_legenda {
            self.legenda_embaixo(p);
        }
    }

    fn pizza(&self, p: &mut Vec<Primitiva>, fundo: &str) {
        let (x, y, w, h) = self.caixa;
        let cats = &self.cats;
        let rosca = self.g.tipo == "rosca";
        let legenda_w = 130.0_f32.min(w * 0.35);
        let area_x = x + 12.0;
        let area_w = w - 24.0 - legenda_w;
        let area_y = y + self.topo_titulo + 8.0;
        let area_h = h - self.topo_titulo - 20.0;
        let r = (area_w.min(area_h) / 2.0).max(10.0);
        let (cx, cy) = (area_x + area_w / 2.0, area_y + area_h / 2.0);
        let total: f32 = (0..cats.len()).map(|c| self.valor(c, 0)).sum();
        if total <= 0.0 {
            p.push(texto(x + w / 2.0, y + h / 2.0, 13.0, CINZA, false, "c", "Sem dados"));
            return;
        }
        let mut inicio = 270.0_f32;
        for c in 0..cats.len() {
            let v = self.valor(c, 0);
            if v <= 0.0 {
                continue;
            }
            let varre = 360.0 * v / total;
            let (de, ate) = (inicio.rem_euclid(360.0), (inicio + varre).rem_euclid(360.0));
            let cor = self.cor_de(c);
            if varre >= 359.9 {
                p.push(Primitiva::Setor { cx, cy, r, de: 0.0, ate: 359.99, preenchimento: cor.into(), contorno: "#ffffff".into(), espessura: 1.5 });
            } else {
                p.push(Primitiva::Setor { cx, cy, r, de, ate, preenchimento: cor.into(), contorno: "#ffffff".into(), espessura: 1.5 });
            }
            if varre > 14.0 {
                let meio = (inicio + varre / 2.0).to_radians();
                let raio = if rosca { 0.78 } else { 0.62 };
                p.push(texto(cx + meio.cos() * r * raio, cy + meio.sin() * r * raio, 12.0, "#ffffff", true, "c", &format!("{:.0}%", 100.0 * v / total)));
            }
            inicio += varre;
        }
        if rosca {
            // O furo do meio, na cor do fundo do gráfico; os rótulos ficam no anel.
            p.push(Primitiva::Setor { cx, cy, r: r * 0.55, de: 0.0, ate: 359.99, preenchimento: fundo.into(), contorno: String::new(), espessura: 0.0 });
        }
        self.legenda(p, cats, x + w - legenda_w, y + h / 2.0 - (cats.len() as f32 - 1.0) * 10.0, true, legenda_w - 20.0);
    }

    fn barras(&self, p: &mut Vec<Primitiva>) {
        let (x, y, w, h) = self.caixa;
        let (cats, series, modo) = (&self.cats, &self.series, self.modo);
        let esq = 92.0_f32.min(w * 0.3);
        let (px, py) = (x + esq, y + self.topo_titulo + 12.0);
        let (pw, ph) = (w - esq - 20.0, h - self.topo_titulo - 12.0 - 26.0 - self.rodape);
        let (passo, topo) = escala_bonita(self.maximo);
        let mut v = 0.0;
        while v <= topo + passo * 0.01 {
            let gx = px + pw * v / topo;
            p.push(Primitiva::Linha { x1: gx, y1: py, x2: gx, y2: py + ph, cor: GRADE.into(), espessura: 1.0 });
            p.push(texto(gx, py + ph + 12.0, 10.0, CINZA, false, "c", &self.rotulo_eixo(v)));
            v += passo;
        }
        let gh = ph / cats.len() as f32;
        let lado_a_lado = if modo == Empilhar::Nao { series.len() } else { 1 };
        let bh = gh * 0.7 / lado_a_lado as f32;
        for (c, cat) in cats.iter().enumerate() {
            let gy = py + c as f32 * gh;
            p.push(texto(px - 6.0, gy + gh / 2.0, 11.0, CINZA, false, "d", &caber(cat, 11.0, esq - 10.0)));
            for s in 0..series.len() {
                let (de, ate) = self.faixa(c, s);
                let fila = if modo == Empilhar::Nao { s } else { 0 };
                p.push(ret(px + pw * de / topo, gy + gh * 0.15 + fila as f32 * bh, pw * (ate - de) / topo, bh, self.cor_de(if self.por_barra { c } else { s }), "", 0.0));
            }
        }
        p.push(Primitiva::Linha { x1: px, y1: py, x2: px, y2: py + ph, cor: CINZA.into(), espessura: 1.0 });
        if self.com_legenda {
            self.legenda_embaixo(p);
        }
    }

    /// Colunas, linhas e área: eixo vertical com escala, categorias embaixo.
    fn colunas(&self, p: &mut Vec<Primitiva>, tipo: &str) {
        let (x, y, w, h) = self.caixa;
        let cats = &self.cats;
        let (px, py) = (x + 44.0, y + self.topo_titulo + 12.0);
        let (pw, ph) = (w - 44.0 - 16.0, h - self.topo_titulo - 12.0 - 30.0 - self.rodape);
        let (passo, topo) = escala_bonita(self.maximo);
        let mut v = 0.0;
        while v <= topo + passo * 0.01 {
            let gy = py + ph - ph * v / topo;
            p.push(Primitiva::Linha { x1: px, y1: gy, x2: px + pw, y2: gy, cor: GRADE.into(), espessura: 1.0 });
            p.push(texto(px - 6.0, gy, 10.0, CINZA, false, "d", &self.rotulo_eixo(v)));
            v += passo;
        }
        let gw = pw / cats.len() as f32;
        for (c, cat) in cats.iter().enumerate() {
            p.push(texto(px + c as f32 * gw + gw / 2.0, py + ph + 14.0, 11.0, CINZA, false, "c", &caber(cat, 11.0, gw - 4.0)));
        }
        let grade = Eixos { px, py, ph, gw, topo };
        match tipo {
            "area" => self.area(p, &grade),
            "linhas" => self.linhas(p, &grade),
            _ => self.barras_em_pe(p, &grade),
        }
        p.push(Primitiva::Linha { x1: px, y1: py + ph, x2: px + pw, y2: py + ph, cor: CINZA.into(), espessura: 1.0 });
        if self.com_legenda {
            self.legenda_embaixo(p);
        }
    }

    /// Área: cada série preenchida até o eixo, clara, com a linha forte por cima; a última
    /// série fica na frente (as de trás aparecem acima dela).
    /// Empilhada: cada faixa vai da linha de cima da anterior até a sua, sem transparência.
    fn area(&self, p: &mut Vec<Primitiva>, q: &Eixos) {
        let n = self.cats.len();
        for s in 0..self.series.len() {
            let cor = self.cor_de(s);
            let em = |c: usize, v: f32| [q.px + c as f32 * q.gw + q.gw / 2.0, q.py + q.ph - q.ph * v / q.topo];
            let pontos: Vec<[f32; 2]> = (0..n).map(|c| em(c, self.faixa(c, s).1)).collect();
            let mut poligono = pontos.clone();
            poligono.extend((0..n).rev().map(|c| em(c, self.faixa(c, s).0)));
            let clara = if self.modo == Empilhar::Nao { 0.45 } else { 0.25 };
            p.push(Primitiva::Poligono { pontos: poligono, preenchimento: mistura_branco(cor, clara) });
            p.push(Primitiva::Poli { pontos, cor: cor.into(), espessura: 2.0 });
        }
    }

    fn linhas(&self, p: &mut Vec<Primitiva>, q: &Eixos) {
        for s in 0..self.series.len() {
            let cor = self.cor_de(s);
            let pontos: Vec<[f32; 2]> = (0..self.cats.len()).map(|c| [q.px + c as f32 * q.gw + q.gw / 2.0, q.py + q.ph - q.ph * self.valor(c, s) / q.topo]).collect();
            p.push(Primitiva::Poli { pontos: pontos.clone(), cor: cor.into(), espessura: 2.5 });
            for ponto in pontos {
                p.push(Primitiva::Setor { cx: ponto[0], cy: ponto[1], r: 4.0, de: 0.0, ate: 359.99, preenchimento: cor.into(), contorno: "#ffffff".into(), espessura: 1.0 });
            }
        }
    }

    fn barras_em_pe(&self, p: &mut Vec<Primitiva>, q: &Eixos) {
        let (cats, series, modo) = (&self.cats, &self.series, self.modo);
        let lado_a_lado = if modo == Empilhar::Nao { series.len() } else { 1 };
        let bw = q.gw * 0.7 / lado_a_lado as f32;
        for c in 0..cats.len() {
            for s in 0..series.len() {
                let (de, ate) = self.faixa(c, s);
                let altura = q.ph * (ate - de) / q.topo;
                let fila = if modo == Empilhar::Nao { s } else { 0 };
                let bx = q.px + c as f32 * q.gw + q.gw * 0.15 + fila as f32 * bw;
                p.push(ret(bx, q.py + q.ph - q.ph * ate / q.topo, bw, altura, self.cor_de(if self.por_barra { c } else { s }), "", 0.0));
                if series.len() == 1 && cats.len() <= 8 {
                    p.push(texto(bx + bw / 2.0, q.py + q.ph - altura - 8.0, 10.0, CINZA, false, "c", &formatar(self.valor(c, s))));
                }
            }
        }
    }
}

/// O quadro de colunas/linhas/área: origem, altura, largura de cada categoria e o topo da escala.
struct Eixos {
    px: f32,
    py: f32,
    ph: f32,
    gw: f32,
    topo: f32,
}

#[cfg(test)]
mod testes_rosca_area {
    use super::*;
    use crate::modelo::Tipo;

    fn grafico(tipo: &str) -> Elemento {
        Elemento { tipo: Tipo::Grafico, x: 0.0, y: 0.0, largura: 400.0, altura: 300.0, dados: gravar_grafico(&grafico_exemplo(tipo)), ..Elemento::default() }
    }

    #[test]
    fn rosca_tem_furo_e_area_tem_preenchimento() {
        let p = primitivas_grafico(&grafico("rosca"));
        let setores: Vec<f32> = p.iter().filter_map(|q| if let Primitiva::Setor { r, .. } = q { Some(*r) } else { None }).collect();
        let maior = setores.iter().cloned().fold(0.0, f32::max);
        assert!(setores.iter().any(|r| (r - maior * 0.55).abs() < 0.01), "furo de 55%: {setores:?}");
        let a = primitivas_grafico(&grafico("area"));
        assert_eq!(a.iter().filter(|q| matches!(q, Primitiva::Poligono { .. })).count(), 2, "uma área por série");
        assert_eq!(grafico_exemplo("rosca").titulo, "Gráfico de rosca");
    }

    fn barras(p: &[Primitiva]) -> Vec<[f32; 4]> {
        // Pula o fundo (1º) e os quadradinhos da legenda (10 × 10).
        p.iter().skip(1).filter_map(|q| if let Primitiva::Ret { x, y, w, h, .. } = q { Some([*x, *y, *w, *h]) } else { None }).filter(|r| r[2] != 10.0).collect()
    }

    #[test]
    fn empilhadas_ficam_uma_sobre_a_outra_e_100_chegam_ao_topo() {
        let normal = barras(&primitivas_grafico(&grafico("colunas")));
        let pilha = barras(&primitivas_grafico(&grafico("colunas_empilhadas")));
        assert_eq!((normal.len(), pilha.len()), (8, 8));
        // A 2ª série da 1ª categoria começa onde a 1ª termina, na mesma coluna.
        assert_eq!(pilha[0][0], pilha[1][0]);
        assert!((pilha[1][1] + pilha[1][3] - pilha[0][1]).abs() < 0.01);
        let cem = barras(&primitivas_grafico(&grafico("colunas_100")));
        let topo = cem.iter().map(|r| r[1]).fold(f32::MAX, f32::min);
        assert!(cem.chunks(2).all(|par| (par[1][1] - topo).abs() < 0.01), "toda pilha 100% vai ao topo");
        let b = barras(&primitivas_grafico(&grafico("barras_empilhadas")));
        assert_eq!(b[0][1], b[1][1], "barras empilhadas ficam na mesma fila");
        assert_eq!(modo_do_tipo("area_100"), ("area", Empilhar::Cem));
        assert_eq!(primitivas_grafico(&grafico("area_empilhada")).iter().filter(|q| matches!(q, Primitiva::Poligono { .. })).count(), 2);
    }

    #[test]
    fn dispersao_e_radar_desenham_pontos_e_poligonos() {
        let d = primitivas_grafico(&grafico("dispersao"));
        assert_eq!(d.iter().filter(|q| matches!(q, Primitiva::Setor { r, .. } if *r == 4.5)).count(), 10);
        let r = primitivas_grafico(&grafico("radar"));
        assert_eq!(r.iter().filter(|q| matches!(q, Primitiva::Poligono { .. })).count(), 2);
    }

    #[test]
    fn arrastar_a_divisa_alarga_uma_coluna_e_estreita_a_vizinha() {
        let grade: Grade = vec![vec!["a".into(), "b".into(), "c".into()]; 2];
        let mut e = Elemento { tipo: Tipo::Tabela, x: 100.0, y: 0.0, largura: 300.0, altura: 60.0, dados: gravar_tabela(&grade), ajustes: vec![0.0, 1.0, 0.0], ..Elemento::default() };
        assert_eq!(divisas(&e), (vec![200.0, 300.0], vec![30.0]));
        assert!(mover_divisa(&mut e, 0, 250.0, false));
        assert_eq!(opcoes_tabela(&e), [false, true, false], "as opções de estilo ficam");
        let larguras: Vec<f32> = (0..3).map(|c| celula_retangulo(&e, 0, c).unwrap()[2]).collect();
        assert!((larguras[0] - 150.0).abs() < 0.01 && (larguras[1] - 50.0).abs() < 0.01 && (larguras[2] - 100.0).abs() < 0.01, "{larguras:?}");
        assert_eq!(celula_no_ponto(&e, 240.0, 10.0), Some((0, 0)));
        assert_eq!(celula_no_ponto(&e, 260.0, 10.0), Some((0, 1)));
        assert!(mover_divisa(&mut e, 1, 10_000.0, false));
        assert!((celula_retangulo(&e, 0, 2).unwrap()[2] - 12.0).abs() < 0.01, "a coluna não some");
        assert!(!mover_divisa(&mut e, 2, 0.0, false), "não há divisa depois da última coluna");
        assert!(mover_divisa(&mut e, 0, 20.0, true));
        assert_eq!(celula_retangulo(&e, 1, 0).map(|r| (r[1], r[3])), Some((20.0, 40.0)), "a linha de cima encolhe, a de baixo cresce");
        assert_eq!(celula_no_ponto(&e, 120.0, 25.0), Some((1, 0)));
        let antes = fracoes_colunas(&e, 3);
        let mais = vec![vec!["a".into(), "b".into(), "c".into(), "d".into()]; 2];
        e.dados = gravar_tabela(&mais);
        seguir_medidas(&mut e, (2, 3), (2, 4));
        let depois = fracoes_colunas(&e, 4);
        assert!((depois[0] / depois[1] - antes[0] / antes[1]).abs() < 0.001, "coluna nova não desfaz as larguras: {depois:?}");
        assert_eq!(fracoes_linhas(&e).len(), 2);
        assert!((fracoes_linhas(&e)[0] - 1.0 / 3.0).abs() < 0.001, "as alturas ficam");
        let p = primitivas_tabela(&e);
        let [_, _, w0, h0] = celula_retangulo(&e, 0, 0).unwrap();
        assert!(p.iter().any(|q| matches!(q, Primitiva::Ret { w, h, .. } if (*w - w0).abs() < 0.01 && (*h - h0).abs() < 0.01)), "o desenho segue as medidas");
    }

    #[test]
    fn dados_hostis_nao_travam_nem_explodem() {
        // Valores infinitos ou no limite do f32 deixavam a grade num laço sem fim.
        for v in ["inf", "1e39", "NaN", "3.4e38", "-5"] {
            for tipo in ["colunas", "barras", "pizza", "linhas"] {
                let mut g = grafico_exemplo(tipo);
                g.grade[1][1] = v.into();
                g.titulo = "x".repeat(20_000);
                let e = Elemento { dados: gravar_grafico(&g), ..grafico(tipo) };
                assert!(primitivas_grafico(&e).len() < 500, "{tipo} {v}");
            }
        }
        let tabela = Elemento { tipo: Tipo::Tabela, dados: format!("{}{}", "\t".repeat(20_000), "\n".repeat(20_000)), ..Elemento::default() };
        let g = ler_tabela(&tabela);
        assert_eq!((g.len(), g[0].len()), (LINHAS_MAX, COLUNAS_MAX));
    }
}

#[cfg(test)]
mod testes_tabela_estilo {
    use super::*;
    use crate::sessao::Sessao;

    #[test]
    fn colar_de_planilha_vira_tabela_com_um_desfazer() {
        let mut s = Sessao::default();
        let antes = s.slide().elementos.len();
        s.colar("Produto\tVendas\r\nA\t10\r\nB\t20\r\n").unwrap();
        let e = s.slide().elementos.last().unwrap();
        assert_eq!(e.tipo, crate::modelo::Tipo::Tabela);
        assert_eq!(ler_tabela(e), vec![vec!["Produto".to_string(), "Vendas".into()], vec!["A".into(), "10".into()], vec!["B".into(), "20".into()]]);
        s.desfazer().unwrap();
        assert_eq!(s.slide().elementos.len(), antes, "um Ctrl+Z tira a tabela inteira");
        assert!(grade_colada("só texto\nsem tab").is_none());
        assert!(grade_colada("um\tdois").is_some());
    }

    #[test]
    fn opcoes_mudam_o_desenho_e_cabecalho_escuro_tem_letra_branca() {
        let mut s = Sessao::default();
        s.tabela_inserir(3, 2).unwrap();
        s.formatar(crate::Formatacao::Preenchimento("#1a73e8".into())).unwrap();
        s.tabela_opcoes_definir([false, true, true]).unwrap();
        let e = s.slide().elementos.last().unwrap().clone();
        assert_eq!(opcoes_tabela(&e), [false, true, true]);
        let p = primitivas_tabela(&e);
        let fundos: Vec<&str> = p.iter().filter_map(|q| if let Primitiva::Ret { preenchimento, .. } = q { Some(preenchimento.as_str()) } else { None }).collect();
        assert_eq!(&fundos[4..6], &["#1a73e8", "#1a73e8"], "a linha de totais tem a cor do cabeçalho");
        assert!(!fundos.contains(&"#f8f9fa"), "sem linhas alternadas");
        let brancos = p.iter().filter(|q| matches!(q, Primitiva::Texto { cor, .. } if cor == "#ffffff")).count();
        assert_eq!(brancos, 2, "o texto do cabeçalho azul fica branco");
    }
}

#[cfg(test)]
mod testes_mesclar {
    use super::*;
    use crate::sessao::Sessao;

    fn grade(n: usize, m: usize) -> Grade {
        (0..n).map(|r| (0..m).map(|c| format!("{r}{c}")).collect()).collect()
    }

    #[test]
    fn mesclar_junta_textos_cresce_ate_nao_cortar_e_dividir_desfaz() {
        let mut g = grade(3, 3);
        assert!(mesclar(&mut g, (1, 1), (0, 0)));
        assert_eq!(g[0][0], "00\n01\n10\n11");
        assert_eq!((dona(&g, 1, 1), extensao(&g, 0, 0)), ((0, 0), (2, 2)));
        assert!(!mesclar(&mut g, (0, 0), (1, 1)), "já é uma mesclagem só");
        // Pegar só a célula (1,2) e a coberta (1,1) cresce até cobrir a mesclagem inteira.
        assert!(mesclar(&mut g, (1, 1), (1, 2)));
        assert_eq!(extensao(&g, 0, 0), (2, 3));
        assert!(dividir(&mut g, 1, 2));
        assert!(g.iter().flatten().all(|c| !coberta(c)));
        assert!(!dividir(&mut g, 2, 2));
    }

    #[test]
    fn mesclar_sobre_mesclagem_grande_e_rapido() {
        let mut g: Grade = vec![vec![String::new(); COLUNAS_MAX]; LINHAS_MAX];
        let t = std::time::Instant::now();
        assert!(mesclar(&mut g, (0, 0), (499, 63)));
        assert!(mesclar(&mut g, (10, 10), (999, 20)), "cresce até cobrir a mesclagem e junta as linhas de baixo");
        assert_eq!(extensao(&g, 0, 0), (1000, 64));
        assert!(t.elapsed().as_secs_f32() < 5.0, "levou {:?}", t.elapsed());
    }

    #[test]
    fn mesclada_desenha_uma_celula_e_o_clique_cai_na_dona() {
        let mut s = Sessao::default();
        s.tabela_inserir(2, 2).unwrap();
        let id = s.slide().elementos.last().unwrap().id;
        s.tabela_mesclar(id, (0, 0), (0, 1)).unwrap();
        let e = s.slide().elementos.last().unwrap().clone();
        let fundos = primitivas_tabela(&e).iter().filter(|p| matches!(p, Primitiva::Ret { .. })).count();
        assert_eq!(fundos, 3);
        let [x, y, w, _] = celula_retangulo(&e, 0, 1).unwrap();
        assert_eq!((x, w), (e.x, e.largura));
        assert_eq!(celula_no_ponto(&e, e.x + e.largura - 1.0, y + 1.0), Some((0, 0)));
        s.desfazer().unwrap();
        assert!(!s.slide().elementos.last().unwrap().dados.contains(COBERTA_ESQ));
    }
}
