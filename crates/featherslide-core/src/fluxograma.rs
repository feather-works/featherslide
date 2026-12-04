//! Fluxograma escrito em texto: um passo por linha, e o desenho (formas, setas e rótulos) sai sozinho.
//!
//! ```text
//! Início
//! Receber pedido
//! Tem estoque?
//!   Sim: Separar produto
//!   Não: Pedir ao fornecedor
//!        Esperar entrega -> Tem estoque?
//! Enviar
//! Fim
//! ```
//!
//! - Linha que termina em `?` é uma decisão (losango). As linhas mais para dentro logo abaixo são os
//!   caminhos dela; `Sim:`/`Não:` (ou qualquer palavra seguida de `:`) dá o nome do caminho.
//!   Os caminhos voltam a se juntar no passo seguinte à decisão.
//! - `-> Nome` no fim da linha pula para o passo com esse texto (volta, laço) em vez de seguir.
//! - Início/fim (e `(texto)`) viram terminador; `/texto/` entrada ou saída; `[texto]` documento.
//!
//! O resultado são formas nativas num grupo, ligadas por conectores (`#CON a b fluxo`) que
//! acompanham as formas quando se mexe nelas; cada seta leva a ponta (`#SETA`) e o rótulo do
//! caminho é uma caixa de texto que segue o conector (`#ROTULO_DE id`). O texto fica guardado
//! no primeiro passo (`#FLUXO …`) para reabrir o editor.

use crate::modelo::{Alinhamento, Elemento, EstiloDoTexto, Tipo, Vertical};
use crate::sessao::{Mudanca, Sessao};

/// Teto de passos: mais que isso não cabe legível num slide.
pub const PASSOS_MAX: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forma {
    Terminador,
    Processo,
    Decisao,
    Dados,
    Documento,
}

#[derive(Clone, Debug, PartialEq)]
pub struct No {
    pub texto: String,
    pub forma: Forma,
    /// Coluna (no sentido de fora do fluxo) e linha (no sentido do fluxo).
    pub coluna: usize,
    pub linha: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ligacao {
    pub de: usize,
    pub para: usize,
    pub rotulo: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fluxo {
    pub nos: Vec<No>,
    pub ligacoes: Vec<Ligacao>,
}

// ------------------------------------------------------------------ leitura do texto

struct Linha {
    recuo: usize,
    texto: String,
}

enum Bloco {
    Passo { texto: String, salto: Option<String> },
    Decisao { texto: String, ramos: Vec<(String, Vec<Bloco>)> },
}

/// "Sim: texto" → ("Sim", "texto"). Só palavras curtas antes dos dois-pontos.
fn rotulo(t: &str) -> Option<(String, String)> {
    let (a, b) = t.split_once(':')?;
    let a = a.trim();
    (!a.is_empty() && a.chars().count() <= 20 && a.split_whitespace().count() <= 3 && !a.ends_with('?'))
        .then(|| (a.to_string(), b.trim().to_string()))
}

fn sequencia(linhas: &mut Vec<Linha>, i: &mut usize, base: usize, sim_nao: (&str, &str)) -> Vec<Bloco> {
    let mut saida = Vec::new();
    while *i < linhas.len() && linhas[*i].recuo >= base {
        let recuo = linhas[*i].recuo;
        let texto = linhas[*i].texto.clone();
        *i += 1;
        let (texto, salto) = match texto.rsplit_once("->") {
            Some((a, b)) if !a.trim().is_empty() => (a.trim().to_string(), Some(b.trim().to_string()).filter(|s| !s.is_empty())),
            _ => (texto, None),
        };
        if !texto.ends_with('?') || salto.is_some() {
            saida.push(Bloco::Passo { texto, salto });
            continue;
        }
        // Os caminhos: as linhas mais para dentro logo abaixo.
        let mut ramos: Vec<(String, Vec<Bloco>)> = Vec::new();
        while *i < linhas.len() && linhas[*i].recuo > recuo {
            let dentro = linhas[*i].recuo;
            let (nome, base) = match rotulo(&linhas[*i].texto) {
                Some((nome, resto)) => {
                    if resto.is_empty() {
                        *i += 1;
                    } else {
                        linhas[*i] = Linha { recuo: dentro + 1, texto: resto };
                    }
                    (nome, dentro + 1)
                }
                // Sem nome, a própria linha abre o caminho (com `dentro + 1` ela não era lida e o laço não andava).
                None => (if ramos.is_empty() { sim_nao.0.into() } else { sim_nao.1.into() }, dentro),
            };
            let passos = sequencia(linhas, i, base, sim_nao);
            ramos.push((nome, passos));
        }
        saida.push(Bloco::Decisao { texto, ramos });
    }
    saida
}

fn forma_de(texto: &str) -> (Forma, String) {
    let t = texto.trim();
    let entre = |a: char, b: char| t.len() >= 2 && t.starts_with(a) && t.ends_with(b);
    if entre('(', ')') {
        return (Forma::Terminador, t[1..t.len() - 1].trim().to_string());
    }
    if entre('/', '/') {
        return (Forma::Dados, t[1..t.len() - 1].trim().to_string());
    }
    if entre('[', ']') {
        return (Forma::Documento, t[1..t.len() - 1].trim().to_string());
    }
    let chave = normalizar(t);
    if ["inicio", "fim", "fin", "start", "end", "begin", "comeco", "final", "termino"].contains(&chave.as_str()) {
        return (Forma::Terminador, t.to_string());
    }
    if t.ends_with('?') {
        return (Forma::Decisao, t.to_string());
    }
    (Forma::Processo, t.to_string())
}

/// Sem acento, sem maiúscula, espaços simples: para achar o passo de `-> Nome`.
fn normalizar(t: &str) -> String {
    let sem: String = t
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'É' | 'Ê' => 'e',
            'í' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ü' | 'Ú' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            c => c,
        })
        .collect::<String>()
        .to_lowercase();
    sem.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct Montagem {
    fluxo: Fluxo,
    saltos: Vec<(usize, String)>,
    /// (de, para): `para` fica abaixo de `de` mesmo sem seta entre eles (o passo depois de uma decisão
    /// fica abaixo de todos os caminhos dela, inclusive os que voltam).
    abaixo: Vec<(usize, usize)>,
    sim_nao: (String, String),
}

impl Montagem {
    fn no(&mut self, texto: &str, coluna: usize) -> usize {
        let (forma, texto) = forma_de(texto);
        self.fluxo.nos.push(No { texto, forma, coluna, linha: 0 });
        self.fluxo.nos.len() - 1
    }

    /// Monta a sequência na coluna `coluna`; `pendentes` são as setas que chegam ao primeiro passo.
    /// Devolve as setas que saem do fim (para o passo seguinte) e as colunas usadas.
    fn sequencia(&mut self, blocos: &[Bloco], coluna: usize, mut pendentes: Vec<(usize, String)>) -> (Vec<(usize, String)>, usize) {
        let mut largura = 1;
        let mut bloco_anterior = 0..0;
        for bloco in blocos {
            let texto = match bloco {
                Bloco::Passo { texto, .. } | Bloco::Decisao { texto, .. } => texto,
            };
            let n = self.no(texto, coluna);
            for de in std::mem::replace(&mut bloco_anterior, 0..0) {
                self.abaixo.push((de, n));
            }
            for (de, rotulo) in pendentes.drain(..) {
                self.fluxo.ligacoes.push(Ligacao { de, para: n, rotulo });
            }
            match bloco {
                Bloco::Passo { salto: Some(alvo), .. } => self.saltos.push((n, alvo.clone())),
                Bloco::Passo { .. } => pendentes.push((n, String::new())),
                Bloco::Decisao { ramos, .. } => {
                    let mut col = coluna;
                    let mut usadas = 0;
                    for (k, (nome, passos)) in ramos.iter().enumerate() {
                        if passos.is_empty() {
                            pendentes.push((n, nome.clone()));
                            continue;
                        }
                        // O primeiro caminho desce na mesma coluna; os outros vão para o lado. Um caminho
                        // escrito sozinho também vai para o lado: o outro (sem passos) segue reto para baixo.
                        if k > 0 && usadas > 0 {
                            col += usadas;
                        } else if ramos.len() == 1 {
                            col = coluna + 1;
                        }
                        let (saem, w) = self.sequencia(passos, col, vec![(n, nome.clone())]);
                        pendentes.extend(saem);
                        usadas = w;
                    }
                    bloco_anterior = n..self.fluxo.nos.len();
                    if ramos.len() < 2 {
                        let outro = match ramos.first() {
                            Some(r) => oposto(&r.0, &self.sim_nao),
                            None => String::new(),
                        };
                        pendentes.push((n, outro.to_string()));
                    }
                    largura = largura.max(col + usadas.max(1) - coluna);
                }
            }
        }
        (pendentes, largura)
    }
}

/// O nome do outro caminho de uma decisão com um só escrito: na língua do que foi escrito
/// ("No" → "Yes"), senão na da interface (`sim_nao`).
fn oposto(escrito: &str, sim_nao: &(String, String)) -> String {
    let (sim, nao) = (normalizar(&sim_nao.0), normalizar(&sim_nao.1));
    let par = match normalizar(escrito).as_str() {
        r if r == nao => sim_nao.0.as_str(),
        r if r == sim => sim_nao.1.as_str(),
        "nao" => "Sim",
        "no" => "Yes",
        "sim" => "Não",
        "yes" => "No",
        "si" => "No",
        _ => sim_nao.1.as_str(),
    };
    par.to_string()
}

/// Lê o texto do fluxograma com os caminhos automáticos em português.
pub fn ler(texto: &str) -> Result<Fluxo, String> {
    ler_com(texto, ("Sim", "Não"))
}

/// Lê o texto do fluxograma; `sim_nao` dá o nome dos caminhos que não foram escritos.
/// Erro em português quando algo não fecha (a interface traduz).
pub fn ler_com(texto: &str, sim_nao: (&str, &str)) -> Result<Fluxo, String> {
    let mut linhas: Vec<Linha> = texto
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let recuo = l.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum();
            Linha { recuo, texto: l.trim().to_string() }
        })
        .collect();
    if linhas.is_empty() {
        return Err("Escreva os passos, um por linha.".into());
    }
    // Antes da recursão: cada linha recuada desce um nível.
    if linhas.len() > PASSOS_MAX * 2 {
        return Err(format!("O fluxograma aceita até {PASSOS_MAX} passos."));
    }
    let base = linhas.iter().map(|l| l.recuo).min().unwrap_or(0);
    let mut i = 0;
    let mut blocos = Vec::new();
    while i < linhas.len() {
        blocos.extend(sequencia(&mut linhas, &mut i, base, sim_nao));
        // Linha menos recuada que a primeira (não acontece, base é o mínimo); segura contra laço.
        if i < linhas.len() && linhas[i].recuo < base {
            i += 1;
        }
    }
    let mut m = Montagem { fluxo: Fluxo::default(), saltos: Vec::new(), abaixo: Vec::new(), sim_nao: (sim_nao.0.to_string(), sim_nao.1.to_string()) };
    m.sequencia(&blocos, 0, Vec::new());
    if m.fluxo.nos.len() > PASSOS_MAX {
        return Err(format!("O fluxograma aceita até {PASSOS_MAX} passos."));
    }
    for (de, alvo) in std::mem::take(&mut m.saltos) {
        let chave = normalizar(alvo.trim_start_matches(['(', '/', '[']).trim_end_matches([')', '/', ']']));
        let para = m
            .fluxo
            .nos
            .iter()
            .position(|n| normalizar(&n.texto) == chave)
            .ok_or_else(|| format!("Não achei o passo \"{alvo}\" (do \"-> {alvo}\")."))?;
        m.fluxo.ligacoes.push(Ligacao { de, para, rotulo: String::new() });
    }
    linhas_do_fluxo(&mut m.fluxo, &m.abaixo);
    Ok(m.fluxo)
}

/// A linha de cada passo: o caminho mais longo pelas setas que andam para a frente (voltas não contam),
/// e nenhum passo na mesma célula de outro.
fn linhas_do_fluxo(f: &mut Fluxo, abaixo: &[(usize, usize)]) {
    let n = f.nos.len();
    let mut linha = vec![0usize; n];
    // Os passos nascem em ordem: toda seta para a frente vai de um índice menor para um maior.
    for i in 0..n {
        for l in f.ligacoes.iter().filter(|l| l.para == i && l.de < i) {
            linha[i] = linha[i].max(linha[l.de] + 1);
        }
        for (de, _) in abaixo.iter().filter(|(de, para)| *para == i && *de < i) {
            linha[i] = linha[i].max(linha[*de] + 1);
        }
        while (0..i).any(|j| f.nos[j].coluna == f.nos[i].coluna && linha[j] == linha[i]) {
            linha[i] += 1;
        }
    }
    for (no, l) in f.nos.iter_mut().zip(linha) {
        no.linha = l;
    }
}

// ------------------------------------------------------------------ desenho

/// Onde o fluxograma vai e em que sentido.
#[derive(Clone, Copy, Debug)]
pub struct Opcoes {
    /// Área do slide (x, y, largura, altura) em pontos.
    pub area: [f32; 4],
    /// Da esquerda para a direita em vez de cima para baixo.
    pub deitado: bool,
}

/// Texto guardado no primeiro passo: as quebras viram `\n` escrito, para caber numa linha de `dados`.
fn guardar(texto: &str) -> String {
    texto.replace('\\', "\\\\").replace('\n', "\\n")
}

fn recuperar(s: &str) -> String {
    let mut out = String::new();
    let mut c = s.chars();
    while let Some(ch) = c.next() {
        if ch == '\\' {
            match c.next() {
                Some('n') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// O texto, o sentido e a área de um fluxograma desenhado (do `#FLUXO sentido x,y,l,a texto`).
pub fn fonte_do_elemento(e: &Elemento) -> Option<(String, bool, Option<[f32; 4]>)> {
    let l = e.dados.lines().find_map(|l| l.strip_prefix("#FLUXO "))?;
    let (sentido, resto) = l.split_once(' ').unwrap_or((l, ""));
    let (area, texto) = resto.split_once(' ').unwrap_or((resto, ""));
    let numeros: Vec<f32> = area.split(',').filter_map(|n| n.parse().ok()).filter(|n: &f32| n.is_finite()).collect();
    let area = <[f32; 4]>::try_from(numeros).ok().filter(|a| a[2] > 1.0 && a[3] > 1.0);
    Some((recuperar(texto), sentido == "deitado", area))
}

/// As formas, conectores e rótulos do fluxo, sem ids (o chamador numera). Os conectores apontam para
/// o índice do passo em `#CON`; `numerar` troca pelos ids.
fn elementos(f: &Fluxo, op: Opcoes, cores: (&str, &str, &str), fonte: &str) -> Vec<Elemento> {
    let (destaque, texto_escuro, fundo) = cores;
    let colunas = f.nos.iter().map(|n| n.coluna + 1).max().unwrap_or(1) as f32;
    let linhas = f.nos.iter().map(|n| n.linha + 1).max().unwrap_or(1) as f32;
    // Medidas de uma célula em pontos "naturais"; depois tudo encolhe para caber.
    // Deitado, as caixas são mais estreitas: seis passos lado a lado ainda deixam a letra legível.
    let (w, h, vao_fluxo, vao_lado) = (if op.deitado { 130.0 } else { 170.0 }, 64.0, 34.0, 46.0);
    let (passo_lado, passo_fluxo) = if op.deitado { (h + vao_lado, w + vao_fluxo + 10.0) } else { (w + vao_lado, h + vao_fluxo) };
    let (natural_w, natural_h) = if op.deitado {
        (linhas * passo_fluxo - vao_fluxo - 10.0, colunas * passo_lado - vao_lado)
    } else {
        (colunas * passo_lado - vao_lado, linhas * passo_fluxo - vao_fluxo)
    };
    let [ax, ay, aw, ah] = op.area;
    let escala = (aw / natural_w).min(ah / natural_h).min(1.3);
    let (ox, oy) = (ax + (aw - natural_w * escala) / 2.0, ay + (ah - natural_h * escala) / 2.0);
    let claro = |c: &str| !crate::dados::cor_escura(c);
    let mut saida = Vec::new();
    for no in &f.nos {
        let (cx, cy) = if op.deitado {
            (no.linha as f32 * passo_fluxo, no.coluna as f32 * passo_lado)
        } else {
            (no.coluna as f32 * passo_lado, no.linha as f32 * passo_fluxo)
        };
        let (tipo, ajustes, preenchimento, cor_texto, ew, eh) = match no.forma {
            Forma::Terminador => (Tipo::RetanguloArredondado, vec![0.5], texto_escuro.to_string(), fundo.to_string(), w, h),
            Forma::Processo => (Tipo::RetanguloArredondado, vec![0.12], destaque.to_string(), if claro(destaque) { "#202124".into() } else { "#ffffff".into() }, w, h),
            Forma::Decisao => (Tipo::Losango, vec![], fundo.to_string(), texto_escuro.to_string(), w, h * 1.25),
            Forma::Dados => (Tipo::Paralelogramo, vec![], fundo.to_string(), texto_escuro.to_string(), w, h),
            Forma::Documento => (Tipo::Documento, vec![], fundo.to_string(), texto_escuro.to_string(), w, h),
        };
        // O losango é mais alto: centrado na célula, sobra para cima e para baixo.
        let (x, y) = (cx + (w - ew) / 2.0, cy + (h - eh) / 2.0);
        let tamanho = if no.texto.chars().count() > 28 { 11.0 } else { 13.0 };
        saida.push(Elemento {
            tipo,
            x: ox + x * escala,
            y: oy + y * escala,
            largura: ew * escala,
            altura: eh * escala,
            texto: no.texto.clone(),
            preenchimento,
            contorno: if no.forma == Forma::Processo { String::new() } else { destaque.to_string() },
            espessura: 1.5 * escala.max(0.5),
            ajustes,
            margem: Some([3.0; 4]),
            estilo: EstiloDoTexto {
                fonte: fonte.to_string(),
                tamanho: meio_ponto(tamanho * escala),
                cor: cor_texto,
                negrito: no.forma == Forma::Terminador,
                alinhamento: Alinhamento::Centro,
                vertical: Vertical::Meio,
                ..EstiloDoTexto::default()
            },
            ..Elemento::default()
        });
    }
    for l in &f.ligacoes {
        saida.push(Elemento {
            tipo: Tipo::Caminho,
            largura: 1.0,
            altura: 1.0,
            dados: format!("SVG1\nnormal\nM 0 0\nL 1 1\n#CON {} {} {}\n#SETA\n", l.de, l.para, if op.deitado { "fluxo_deitado" } else { "fluxo" }),
            contorno: texto_escuro.to_string(),
            espessura: 1.5 * escala.max(0.5),
            ..Elemento::default()
        });
        if !l.rotulo.is_empty() {
            saida.push(Elemento {
                tipo: Tipo::Texto,
                largura: 44.0 * escala.max(0.6),
                altura: 18.0 * escala.max(0.6),
                texto: l.rotulo.clone(),
                // O índice do conector na lista; `numerar` troca pelo id.
                dados: format!("#ROTULO_DE {}\n", saida.len() - 1),
                estilo: EstiloDoTexto { fonte: fonte.to_string(), tamanho: meio_ponto(11.0 * escala), cor: texto_escuro.to_string(), negrito: true, ..EstiloDoTexto::default() },
                margem: Some([0.0; 4]),
                ..Elemento::default()
            });
        }
    }
    saida
}

/// A letra em meio ponto redondo e nunca abaixo de 8 pt (o palco não desenha menor que isso a 100 %).
fn meio_ponto(t: f32) -> f32 {
    ((t * 2.0).round() / 2.0).max(8.0)
}

/// Dá ids e grupo, e troca os índices de `#CON` e `#ROTULO_DE` pelos ids.
fn numerar(mut els: Vec<Elemento>, n_nos: usize, mut novo_id: impl FnMut() -> u64, grupo: u32) -> Vec<Elemento> {
    let ids: Vec<u64> = els.iter().map(|_| novo_id()).collect();
    for (e, id) in els.iter_mut().zip(&ids) {
        e.id = *id;
        e.grupo = grupo;
        if let Some(l) = e.dados.lines().find(|l| l.starts_with("#CON ")).map(str::to_string) {
            let c: Vec<&str> = l.split_whitespace().collect();
            if let (Ok(a), Ok(b)) = (c[1].parse::<usize>(), c[2].parse::<usize>()) {
                if a < n_nos && b < n_nos {
                    e.dados = e.dados.replace(&l, &format!("#CON {} {} {}", ids[a], ids[b], c.get(3).copied().unwrap_or("fluxo")));
                }
            }
        }
        if let Some(k) = e.dados.lines().find_map(|l| l.strip_prefix("#ROTULO_DE ")?.parse::<usize>().ok()) {
            e.dados = format!("#ROTULO_DE {}\n", ids[k]);
        }
    }
    els
}

/// Rota em ângulos retos de `a` para `b` (retângulos x, y, l, a): sai por baixo e entra por cima quando
/// `b` está abaixo; sai pelo lado e desce quando está ao lado; volta por fora, pela esquerda, quando
/// `b` está acima (um laço). Deitado, o mesmo girado. Devolve os pontos no slide.
pub fn rota(a: [f32; 4], b: [f32; 4], deitado: bool) -> Vec<[f32; 2]> {
    // Deitado: troca x e y, calcula como em pé e destroca.
    let t = |r: [f32; 4]| if deitado { [r[1], r[0], r[3], r[2]] } else { r };
    let (a, b) = (t(a), t(b));
    let (acx, bcx) = (a[0] + a[2] / 2.0, b[0] + b[2] / 2.0);
    let (a_baixo, b_cima) = (a[1] + a[3], b[1]);
    let lado_a_lado = b[1] < a_baixo && b[1] + b[3] > a[1];
    let pontos = if lado_a_lado && (b[0] >= a[0] + a[2] || b[0] + b[2] <= a[0]) {
        // Na mesma altura: reto de um lado ao outro, na altura do meio de quem sai.
        let y = a[1] + a[3] / 2.0;
        if bcx > acx { vec![[a[0] + a[2], y], [b[0], y]] } else { vec![[a[0], y], [b[0] + b[2], y]] }
    } else if b_cima >= a_baixo - 1.0 {
        if (acx - bcx).abs() < 1.0 {
            vec![[acx, a_baixo], [bcx, b_cima]]
        } else if b[1] < a[1] + a[3] / 2.0 + 40.0 && b_cima > a[1] + a[3] / 2.0 {
            // Logo ao lado e um pouco abaixo (o "Não" da decisão): sai pelo lado e desce.
            let lado = if bcx > acx { a[0] + a[2] } else { a[0] };
            vec![[lado, a[1] + a[3] / 2.0], [bcx, a[1] + a[3] / 2.0], [bcx, b_cima]]
        } else if bcx > acx + 1.0 && b[1] > a_baixo {
            // Mais abaixo e para o lado: pelo lado da forma, até a coluna, e desce.
            let lado = a[0] + a[2];
            vec![[lado, a[1] + a[3] / 2.0], [bcx, a[1] + a[3] / 2.0], [bcx, b_cima]]
        } else {
            // Voltando para a coluna da esquerda (um caminho que se junta): desce, anda, desce.
            let meio = b_cima - (b_cima - a_baixo).min(40.0) / 2.0;
            vec![[acx, a_baixo], [acx, meio], [bcx, meio], [bcx, b_cima]]
        }
    } else {
        // Laço para cima: sai pela esquerda, contorna por fora e entra pela esquerda do destino.
        let fora = a[0].min(b[0]) - 24.0;
        let (ay, by) = (a[1] + a[3] / 2.0, b[1] + b[3] / 2.0);
        vec![[a[0], ay], [fora, ay], [fora, by], [b[0], by]]
    };
    if deitado { pontos.into_iter().map(|p| [p[1], p[0]]).collect() } else { pontos }
}

/// A rota como caminho SVG1 na caixa dos pontos: devolve a caixa e o texto.
pub fn caminho(pontos: &[[f32; 2]]) -> ([f32; 4], String) {
    let x = pontos.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    let y = pontos.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let w = (pontos.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max) - x).max(1.0);
    let h = (pontos.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max) - y).max(1.0);
    let mut s = String::from("SVG1\nnormal\n");
    for (i, p) in pontos.iter().enumerate() {
        s.push_str(&format!("{} {} {}\n", if i == 0 { "M" } else { "L" }, (p[0] - x) / w, (p[1] - y) / h));
    }
    ([x, y, w, h], s)
}

/// A ponta da seta no fim do caminho: um triângulo fechado (pontos do slide) na direção do último trecho.
pub fn ponta(de: [f32; 2], ate: [f32; 2], espessura: f32) -> [[f32; 2]; 3] {
    let (dx, dy) = (ate[0] - de[0], ate[1] - de[1]);
    let n = (dx * dx + dy * dy).sqrt().max(0.001);
    let (ux, uy) = (dx / n, dy / n);
    let comp = 4.0 + espessura * 3.0;
    let larg = comp * 0.55;
    let base = [ate[0] - ux * comp, ate[1] - uy * comp];
    [ate, [base[0] - uy * larg, base[1] + ux * larg], [base[0] + uy * larg, base[1] - ux * larg]]
}

impl Sessao {
    /// Desenha o fluxograma do `texto` no slide atual, como prévia: chamar de novo troca o desenho
    /// (o painel chama a cada tecla) e `confirmar_previa` o deixa como um passo só do desfazer.
    /// `grupo`: o do fluxograma que está sendo editado (o desenho novo ocupa o lugar dele).
    /// `substituir`: a caixa de texto que virou o fluxograma (sai, e o desenho ocupa o lugar dela).
    /// Devolve o grupo do desenho.
    /// `area`: onde desenhar (de [`Sessao::fluxograma_area`], calculada uma vez ao abrir o editor).
    pub fn fluxograma_previa(&mut self, texto: &str, deitado: bool, grupo: Option<u32>, substituir: Option<u64>, area: [f32; 4]) -> Result<u32, String> {
        let d = &self.dicas;
        let fluxo = if d.sim.is_empty() || d.nao.is_empty() { ler(texto)? } else { ler_com(texto, (&d.sim, &d.nao))? };
        if self.no_mestre {
            return Err("Feche o slide mestre para inserir um fluxograma.".into());
        }
        if self.previa.is_none() {
            self.previa_sujo = self.sujo;
            self.previa = Some(self.retrato());
        }
        let tema = crate::temas::tema(&self.ap.tema);
        let (fonte, destaque, escuro, fundo) = (tema.fonte_texto, tema.destaque, tema.texto, tema.fundo);
        let grupo = match grupo.filter(|g| *g != 0) {
            Some(g) => g,
            None => self.slide().elementos.iter().map(|e| e.grupo).max().unwrap_or(0).checked_add(1).ok_or("Limite de grupos no slide atingido.")?,
        };
        let posicao = self.slide().elementos.iter().position(|e| e.grupo == grupo || Some(e.id) == substituir);
        let mut novos = elementos(&fluxo, Opcoes { area, deitado }, (destaque, escuro, fundo), fonte);
        let n_nos = fluxo.nos.len();
        if let Some(primeiro) = novos.first_mut() {
            let [x, y, w, h] = area;
            primeiro.dados = format!("#FLUXO {} {x},{y},{w},{h} {}\n", if deitado { "deitado" } else { "em_pe" }, guardar(texto));
        }
        let ap = &mut self.ap;
        let novos = numerar(std::mem::take(&mut novos), n_nos, || ap.novo_id(), grupo);
        let primeiro = novos.first().map(|e| e.id);
        // Conectores atrás das formas (senão a caixa de uma volta cobre o clique nas formas), rótulos na frente.
        let mut novos = novos;
        novos.sort_by_key(|e| if e.dados.contains("#CON ") { 0 } else if e.dados.starts_with("#ROTULO_DE ") { 2 } else { 1 });
        let slide = self.slide_mut();
        slide.elementos.retain(|e| e.grupo != grupo && Some(e.id) != substituir);
        let em = posicao.unwrap_or(slide.elementos.len()).min(slide.elementos.len());
        slide.elementos.splice(em..em, novos);
        crate::outras_galerias::atualizar_conectores(slide);
        self.selecao = primeiro.into_iter().collect();
        let atual = self.atual;
        self.mudou(vec![atual], false);
        Ok(grupo)
    }

    /// Onde o fluxograma vai: o lugar do fluxograma que se edita (ou da caixa que se converte);
    /// sem eles, o slide abaixo do título.
    pub fn fluxograma_area(&self, grupo: Option<u32>, substituir: Option<u64>) -> [f32; 4] {
        let (sw, sh) = self.ap.tamanho();
        // Só as formas e a caixa substituída contam para a área (os conectores das voltas passam por fora).
        let mut antigos: Vec<&Elemento> = grupo.map(|g| self.slide().elementos.iter().filter(|e| e.grupo == g && g != 0 && !e.dados.contains("#CON ") && !e.dados.starts_with("#ROTULO_DE ")).collect()).unwrap_or_default();
        antigos.extend(self.slide().elementos.iter().filter(|e| Some(e.id) == substituir));
        // Editando: ocupa a área do desenho antigo (se ainda for razoável); novo: o slide abaixo do título.
        let titulo = self.slide().elementos.iter().filter(|e| e.papel == crate::modelo::Papel::Titulo && !e.texto.trim().is_empty()).map(|e| e.y + e.altura).fold(0.0f32, f32::max);
        let guardada = grupo.and_then(|g| self.slide().elementos.iter().filter(|e| e.grupo == g).find_map(|e| fonte_do_elemento(e)?.2));
        if let Some(area) = guardada {
            area
        } else if !antigos.is_empty() {
            let x0 = antigos.iter().map(|e| e.x).fold(f32::INFINITY, f32::min);
            let y0 = antigos.iter().map(|e| e.y).fold(f32::INFINITY, f32::min);
            let x1 = antigos.iter().map(|e| e.x + e.largura).fold(f32::NEG_INFINITY, f32::max);
            let y1 = antigos.iter().map(|e| e.y + e.altura).fold(f32::NEG_INFINITY, f32::max);
            [x0, y0, (x1 - x0).max(sw * 0.3), (y1 - y0).max(sh * 0.3)]
        } else {
            let topo = (titulo + sh * 0.03).clamp(sh * 0.06, sh * 0.4);
            [sw * 0.06, topo, sw * 0.88, sh * 0.95 - topo]
        }
    }

    /// O fluxograma da seleção (texto, deitado e grupo), para reabrir o editor.
    pub fn fluxograma_da_selecao(&self) -> Option<(String, bool, u32)> {
        let grupos: Vec<u32> = self.slide().elementos.iter().filter(|e| self.selecao.contains(&e.id) && e.grupo != 0).map(|e| e.grupo).collect();
        self.slide().elementos.iter().filter(|e| grupos.contains(&e.grupo)).find_map(|e| fonte_do_elemento(e).map(|(t, d, _)| (t, d, e.grupo)))
    }

    /// O texto da caixa selecionada, linha a linha sem marcadores: para "Converter em fluxograma".
    pub fn texto_para_fluxograma(&self) -> Option<String> {
        let e = self.slide().elementos.iter().find(|e| self.selecao.contains(&e.id) && e.tipo.aceita_texto() && !e.texto.trim().is_empty())?;
        Some(
            e.texto
                .lines()
                .map(|l| {
                    let recuo = l.len() - l.trim_start().len();
                    let t = l.trim_start();
                    let t = crate::fluxograma::sem_marcador(t);
                    format!("{}{t}", &l[..recuo])
                })
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }

    /// Fecha o editor sem guardar: tira o desenho em prévia.
    pub fn fluxograma_cancelar(&mut self) -> Option<Mudanca> {
        self.cancelar_previa()
    }
}

/// Tira "• ", "◦ ", "▪ ", "- ", "* " ou "1. " do começo da linha.
pub fn sem_marcador(t: &str) -> &str {
    for m in ["• ", "◦ ", "▪ ", "- ", "* ", "– ", "— "] {
        if let Some(r) = t.strip_prefix(m) {
            return r;
        }
    }
    match t.split_once(". ") {
        Some((n, r)) if !n.is_empty() && n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()) => r,
        _ => t,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const EXEMPLO: &str = "Início\nReceber pedido\nTem estoque?\n  Sim: Separar produto\n  Não: Pedir ao fornecedor\n       Esperar entrega -> Tem estoque?\nEnviar\nFim";

    #[test]
    fn le_passos_decisoes_caminhos_e_voltas() {
        let f = ler(EXEMPLO).unwrap();
        let textos: Vec<&str> = f.nos.iter().map(|n| n.texto.as_str()).collect();
        assert_eq!(textos, ["Início", "Receber pedido", "Tem estoque?", "Separar produto", "Pedir ao fornecedor", "Esperar entrega", "Enviar", "Fim"]);
        assert_eq!(f.nos[0].forma, Forma::Terminador);
        assert_eq!(f.nos[2].forma, Forma::Decisao);
        let lig = |de: usize, para: usize| f.ligacoes.iter().find(|l| l.de == de && l.para == para).map(|l| l.rotulo.as_str());
        assert_eq!(lig(2, 3), Some("Sim"));
        assert_eq!(lig(2, 4), Some("Não"));
        assert_eq!(lig(5, 2), Some(""), "a volta");
        assert_eq!(lig(3, 6), Some(""), "o Sim junta no Enviar");
        assert_eq!(lig(5, 6), None, "quem volta não segue");
        // O Não vai para a coluna do lado; o Enviar fica abaixo dos dois caminhos.
        assert_eq!((f.nos[3].coluna, f.nos[4].coluna), (0, 1));
        assert!(f.nos[6].linha > f.nos[5].linha.max(f.nos[3].linha));
        // Nenhum passo em cima de outro.
        for (i, a) in f.nos.iter().enumerate() {
            assert!(f.nos[..i].iter().all(|b| (b.coluna, b.linha) != (a.coluna, a.linha)));
        }
    }

    #[test]
    fn formas_pelas_marcas_e_caminho_que_falta() {
        let f = ler("(Começo)\n/Ler nome/\n[Relatório]\nÉ maior?\n  Não: Recusar\nFim").unwrap();
        let formas: Vec<Forma> = f.nos.iter().map(|n| n.forma).collect();
        assert_eq!(formas, [Forma::Terminador, Forma::Dados, Forma::Documento, Forma::Decisao, Forma::Processo, Forma::Terminador]);
        assert_eq!(f.nos[0].texto, "Começo");
        // Só o "Não" escrito: o "Sim" segue direto para o Fim.
        assert!(f.ligacoes.iter().any(|l| l.de == 3 && l.para == 5 && l.rotulo == "Sim"));
        assert!(ler("A -> Nada").unwrap_err().contains("Nada"));
        assert!(ler("  \n").is_err());
        // Caminho recuado sem "Sim:" é uma sequência (antes o leitor girava sem fim).
        let f = ler("Pago?\n  Enviar\n  Avisar\nFim").unwrap();
        assert_eq!(f.nos.len(), 4);
        // Texto enorme é recusado antes de descer na recursão.
        let fundo: String = (0..5000).map(|i| format!("{}P{i}?\n", " ".repeat(i))).collect();
        assert!(ler(&fundo).is_err());
        // O caminho que não foi escrito sai na língua do que foi, ou na da interface.
        let f = ler_com("Paid?\n  No: Remind\nShip", ("Yes", "No")).unwrap();
        assert!(f.ligacoes.iter().any(|l| l.rotulo == "Yes"));
        let f = ler_com("Pago?\n  Não: Cobrar\nEnviar", ("Yes", "No")).unwrap();
        assert!(f.ligacoes.iter().any(|l| l.rotulo == "Sim"));
        // O caminho escrito sozinho fica ao lado; o seguinte desce reto, sem atravessá-lo.
        assert_eq!((f.nos[1].coluna, f.nos[2].coluna), (1, 0));
        let f = ler_com("Paid?\n  Remind\nShip", ("Yes", "No")).unwrap();
        assert!(f.ligacoes.iter().any(|l| l.rotulo == "Yes") && f.ligacoes.iter().any(|l| l.rotulo == "No"));
    }

    #[test]
    fn insere_como_previa_um_passo_so_e_reabre() {
        let mut s = Sessao::default();
        s.slide_novo("em_branco").unwrap();
        let antes = s.slide().elementos.len();
        let g = s.fluxograma_previa("A\nB", false, None, None, s.fluxograma_area(None, None)).unwrap();
        let g2 = s.fluxograma_previa(EXEMPLO, true, Some(g), None, s.fluxograma_area(None, None)).unwrap();
        assert_eq!(g, g2);
        s.confirmar_previa();
        let els = &s.slide().elementos;
        let formas = els.iter().filter(|e| e.grupo == g && e.tipo != Tipo::Caminho && e.tipo != Tipo::Texto).count();
        assert_eq!(formas, 8);
        // Os conectores foram roteados (a caixa saiu do 1×1) e levam a ponta.
        let con: Vec<&Elemento> = els.iter().filter(|e| e.dados.contains("#CON ")).collect();
        assert!(con.iter().all(|c| c.dados.contains("#SETA") && c.dados.contains("fluxo")));
        assert!(con.iter().any(|c| c.largura > 1.0 || c.altura > 1.0));
        // E desenham: o traço e a ponta.
        assert!(con.iter().all(|c| crate::booleanas::primitivas(c).len() == 2));
        let (texto, deitado, grupo) = { s.selecionar_tudo(); s.fluxograma_da_selecao().unwrap() };
        assert_eq!((texto.as_str(), deitado, grupo), (EXEMPLO, true, g));
        s.desfazer().unwrap();
        assert_eq!(s.slide().elementos.len(), antes, "um Ctrl+Z tira o fluxograma inteiro");
    }

    #[test]
    fn caixa_de_texto_vira_fluxograma_no_lugar_dela() {
        let mut s = Sessao::default();
        s.slide_novo("em_branco").unwrap();
        s.elemento_inserir(Tipo::Texto, Some([100.0, 120.0, 300.0, 200.0]), None).unwrap();
        let id = s.estado().selecao[0];
        s.texto_definir(id, "• Pedir\n• Pagou?\n    ◦ Não: Cobrar").unwrap();
        let texto = s.texto_para_fluxograma().unwrap();
        assert_eq!(texto, "Pedir\nPagou?\n    Não: Cobrar");
        s.fluxograma_previa(&texto, false, None, Some(id), s.fluxograma_area(None, Some(id))).unwrap();
        s.confirmar_previa();
        assert!(s.slide().elementos.iter().all(|e| e.id != id), "a caixa saiu");
        assert!(s.slide().elementos.iter().filter(|e| e.tipo != Tipo::Caminho && e.tipo != Tipo::Texto).all(|e| e.x >= 99.0 && e.x + e.largura <= 401.0));
        s.desfazer().unwrap();
        assert!(s.slide().elementos.iter().any(|e| e.id == id), "Ctrl+Z devolve a caixa");
    }

    #[test]
    fn rotas_em_angulo_reto() {
        let a = [0.0, 0.0, 100.0, 40.0];
        assert_eq!(rota(a, [0.0, 100.0, 100.0, 40.0], false), vec![[50.0, 40.0], [50.0, 100.0]]);
        let lado = rota(a, [150.0, 60.0, 100.0, 40.0], false);
        assert_eq!(lado.first(), Some(&[100.0, 20.0]));
        assert_eq!(lado.last(), Some(&[200.0, 60.0]));
        let volta = rota([0.0, 200.0, 100.0, 40.0], a, false);
        assert!(volta.iter().any(|p| p[0] < 0.0), "o laço passa por fora");
        for r in [lado, volta] {
            for w in r.windows(2) {
                assert!(w[0][0] == w[1][0] || w[0][1] == w[1][1], "só trechos retos");
            }
        }
    }
}
