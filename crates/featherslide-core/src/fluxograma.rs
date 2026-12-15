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
    /// A linha do texto de onde o passo veio e o recuo com que ele conta (o de "Sim: x" é o de dentro).
    pub origem: usize,
    pub recuo: usize,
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
    origem: usize,
}

enum Bloco {
    Passo { texto: String, salto: Option<String>, origem: usize, recuo: usize },
    Decisao { texto: String, ramos: Vec<(String, Vec<Bloco>)>, origem: usize, recuo: usize },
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
        let (recuo, origem) = (linhas[*i].recuo, linhas[*i].origem);
        let texto = linhas[*i].texto.clone();
        *i += 1;
        let (texto, salto) = match texto.rsplit_once("->") {
            Some((a, b)) if !a.trim().is_empty() => (a.trim().to_string(), Some(b.trim().to_string()).filter(|s| !s.is_empty())),
            _ => (texto, None),
        };
        if !texto.ends_with('?') || salto.is_some() {
            saida.push(Bloco::Passo { texto, salto, origem, recuo });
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
                        linhas[*i] = Linha { recuo: dentro + 1, texto: resto, origem: linhas[*i].origem };
                    }
                    (nome, dentro + 1)
                }
                // Sem nome, a própria linha abre o caminho (com `dentro + 1` ela não era lida e o laço não andava).
                None => (if ramos.is_empty() { sim_nao.0.into() } else { sim_nao.1.into() }, dentro),
            };
            let passos = sequencia(linhas, i, base, sim_nao);
            ramos.push((nome, passos));
        }
        saida.push(Bloco::Decisao { texto, ramos, origem, recuo });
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
    fn no(&mut self, texto: &str, coluna: usize, origem: usize, recuo: usize) -> usize {
        let (forma, texto) = forma_de(texto);
        self.fluxo.nos.push(No { texto, forma, coluna, linha: 0, origem, recuo });
        self.fluxo.nos.len() - 1
    }

    /// Monta a sequência na coluna `coluna`; `pendentes` são as setas que chegam ao primeiro passo.
    /// Devolve as setas que saem do fim (para o passo seguinte) e as colunas usadas.
    fn sequencia(&mut self, blocos: &[Bloco], coluna: usize, mut pendentes: Vec<(usize, String)>) -> (Vec<(usize, String)>, usize) {
        let mut largura = 1;
        let mut bloco_anterior = 0..0;
        for bloco in blocos {
            let (texto, origem, recuo) = match bloco {
                Bloco::Passo { texto, origem, recuo, .. } | Bloco::Decisao { texto, origem, recuo, .. } => (texto, *origem, *recuo),
            };
            let n = self.no(texto, coluna, origem, recuo);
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

fn recuo_de(l: &str) -> usize {
    l.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum()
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
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(origem, l)| Linha { recuo: recuo_de(l), texto: l.trim().to_string(), origem })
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

// ------------------------------------------------------------------ edição pelo slide

/// A linha logo depois do passo e de tudo o que pertence a ele (os caminhos de uma decisão).
fn fim_do_passo(linhas: &[String], no: &No, com_salto: bool) -> usize {
    let mut j = no.origem + 1;
    if no.forma == Forma::Decisao && !com_salto {
        while j < linhas.len() && (linhas[j].trim().is_empty() || recuo_de(&linhas[j]) > no.recuo) {
            j += 1;
        }
    }
    j
}

/// O `-> Alvo` do fim da linha, se houver: (o resto da linha, o alvo).
fn salto_da_linha(l: &str) -> Option<(&str, &str)> {
    let (a, b) = l.rsplit_once("->")?;
    (!a.trim().is_empty() && !b.trim().is_empty()).then(|| (a.trim_end(), b.trim()))
}

fn mesmo_passo(alvo: &str, texto: &str) -> bool {
    normalizar(alvo.trim_start_matches(['(', '/', '[']).trim_end_matches([')', '/', ']'])) == normalizar(texto)
}

/// Acrescenta um passo (ou uma decisão com um caminho "Não") logo depois do passo `k`. O `-> Alvo`
/// do passo `k`, se houver, passa para o novo (ele fica no meio). `novos`: os textos do passo, da
/// pergunta e do "Não". Devolve o texto e o índice do passo novo.
pub fn acrescentar(texto: &str, k: usize, decisao: bool, novos: (&str, &str, &str)) -> Result<(String, usize), String> {
    let f = ler(texto)?;
    let no = f.nos.get(k).ok_or("Esse passo não está no fluxograma.")?;
    let mut linhas: Vec<String> = texto.lines().map(str::to_string).collect();
    let mut salto = String::new();
    if let Some((resto, alvo)) = salto_da_linha(&linhas[no.origem]) {
        salto = format!(" -> {alvo}");
        linhas[no.origem] = resto.to_string();
    }
    let j = fim_do_passo(&linhas, no, !salto.is_empty());
    let ind = " ".repeat(no.recuo);
    let (passo, pergunta, nao) = novos;
    // Nome que nenhum passo tem ("Novo passo 2"…): o "Voltar para" e o `-> Nome` acham o passo certo.
    let livre = |base: &str| {
        let usado = |t: &str| f.nos.iter().any(|n| mesmo_passo(t, &n.texto));
        let (raiz, fim) = base.strip_suffix('?').map_or((base, ""), |r| (r, "?"));
        (1..).map(|i| if i == 1 { base.to_string() } else { format!("{raiz} {i}{fim}") }).find(|t| !usado(t)).unwrap_or_default()
    };
    let (passo, pergunta) = (livre(passo), livre(pergunta));
    let novas = if decisao { vec![format!("{ind}{pergunta}"), format!("{ind}  {nao}: {passo}{salto}")] } else { vec![format!("{ind}{passo}{salto}")] };
    linhas.splice(j..j, novas);
    let novo = linhas.join("\n");
    let k_novo = ler(&novo)?.nos.iter().position(|n| n.origem == j).ok_or("O passo novo não entrou.")?;
    Ok((novo, k_novo))
}

/// Faz o passo `k` voltar ao passo `alvo` (um laço): a seta que saía de `k` passa a ir para o `alvo`
/// (`-> Nome` no fim da linha). Pede um nome que só um passo tem (senão a seta iria para o primeiro).
pub fn voltar(texto: &str, k: usize, alvo: usize) -> Result<String, String> {
    let f = ler(texto)?;
    let no = f.nos.get(k).ok_or("Esse passo não está no fluxograma.")?;
    let nome = f.nos.get(alvo).ok_or("Esse passo não está no fluxograma.")?.texto.trim().to_string();
    if no.forma == Forma::Decisao || f.nos.iter().filter(|n| mesmo_passo(&nome, &n.texto)).count() != 1 {
        return Err("Não dá para voltar a esse passo.".into());
    }
    let mut linhas: Vec<String> = texto.lines().map(str::to_string).collect();
    let resto = salto_da_linha(&linhas[no.origem]).map_or(linhas[no.origem].trim_end().to_string(), |(r, _)| r.to_string());
    linhas[no.origem] = format!("{resto} -> {nome}");
    let novo = linhas.join("\n");
    ler(&novo)?;
    Ok(novo)
}

/// Os passos anteriores a `k` para onde ele pode voltar: (índice, texto), nomes que só um passo tem.
pub fn voltas_possiveis(texto: &str, k: usize) -> Vec<(usize, String)> {
    let Ok(f) = ler(texto) else { return Vec::new() };
    if f.nos.get(k).is_none_or(|n| n.forma == Forma::Decisao) {
        return Vec::new();
    }
    f.nos[..k.min(f.nos.len())]
        .iter()
        .enumerate()
        .filter(|(_, n)| f.nos.iter().filter(|m| mesmo_passo(&n.texto, &m.texto)).count() == 1)
        .map(|(i, n)| (i, n.texto.trim().to_string()))
        .collect()
}

/// O texto guardado com o que se escreveu nas formas (`mudados`: passo e texto da forma) e sem os
/// passos `removidos` (uma decisão sai com os caminhos dela). Quem apontava (`->`) para um passo
/// renomeado segue o nome novo; para um removido, perde o salto.
pub fn sincronizar(texto: &str, mudados: &[(usize, String)], removidos: &[usize]) -> Result<String, String> {
    let f = ler(texto)?;
    let mut linhas: Vec<String> = texto.lines().map(str::to_string).collect();
    let mut renomes: Vec<(String, String)> = Vec::new();
    for (k, novo) in mudados {
        let (Some(no), novo) = (f.nos.get(*k), novo.split_whitespace().collect::<Vec<_>>().join(" ")) else { continue };
        if novo.is_empty() || novo == no.texto || removidos.contains(k) {
            continue;
        }
        let l = &mut linhas[no.origem];
        let corte = salto_da_linha(l).map_or(l.len(), |(resto, _)| resto.len());
        if let Some(p) = l[..corte].rfind(&no.texto) {
            l.replace_range(p..p + no.texto.len(), &novo);
            renomes.push((no.texto.clone(), novo));
        }
    }
    let mut fora = vec![false; linhas.len()];
    let mut sumidos = Vec::new();
    for k in removidos {
        let Some(no) = f.nos.get(*k) else { continue };
        let com_salto = salto_da_linha(&linhas[no.origem]).is_some();
        for x in &mut fora[no.origem..fim_do_passo(&linhas, no, com_salto)] {
            *x = true;
        }
        // "Não: passo" com mais passos abaixo: o nome do caminho fica ("Não:"), os de baixo seguem nele.
        if let Some((nome, resto)) = rotulo(linhas[no.origem].trim()) {
            if !resto.is_empty() && no.recuo > recuo_de(&linhas[no.origem]) {
                linhas[no.origem] = format!("{}{nome}:", " ".repeat(recuo_de(&linhas[no.origem])));
                fora[no.origem] = false;
            }
        }
        sumidos.push(no.texto.clone());
    }
    for l in &mut linhas {
        let Some((resto, alvo)) = salto_da_linha(l).map(|(r, a)| (r.to_string(), a.to_string())) else { continue };
        if sumidos.iter().any(|t| mesmo_passo(&alvo, t)) {
            *l = resto;
        } else if let Some((_, novo)) = renomes.iter().find(|(velho, _)| mesmo_passo(&alvo, velho)) {
            *l = format!("{resto} -> {novo}");
        }
    }
    Ok(linhas.into_iter().zip(fora).filter(|(_, f)| !f).map(|(l, _)| l).collect::<Vec<_>>().join("\n"))
}

fn passo_de(e: &Elemento) -> Option<usize> {
    e.dados.lines().find_map(|l| l.strip_prefix("#PASSO ")?.parse().ok())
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
/// A faixa de cada linha do fluxo e a linha dentro dela: `por_faixa` linhas em cada uma das `faixas`.
/// A decisão não fica no fim de uma faixa (as duas saídas dela iriam juntas para a faixa seguinte, uma
/// por cima da outra): ela passa para a seguinte. A última faixa recebe o que sobrar.
fn faixas_das_linhas(f: &Fluxo, n_linhas: usize, por_faixa: usize, faixas: usize) -> Vec<(usize, usize)> {
    let decisao_na = |l: usize| f.nos.iter().any(|n| n.linha == l && n.forma == Forma::Decisao);
    let mut lugar = Vec::with_capacity(n_linhas);
    let (mut faixa, mut dentro) = (0usize, 0usize);
    for l in 0..n_linhas {
        if dentro > 0 && faixa + 1 < faixas && (dentro == por_faixa || (dentro + 1 == por_faixa && decisao_na(l) && l + 1 < n_linhas)) {
            faixa += 1;
            dentro = 0;
        }
        lugar.push((faixa, dentro));
        dentro += 1;
    }
    lugar
}

fn elementos(f: &Fluxo, op: Opcoes, cores: (&str, &str, &str), fonte: &str) -> Vec<Elemento> {
    let (destaque, texto_escuro, fundo) = cores;
    let colunas = f.nos.iter().map(|n| n.coluna + 1).max().unwrap_or(1) as f32;
    let linhas = f.nos.iter().map(|n| n.linha + 1).max().unwrap_or(1) as f32;
    // Medidas de uma célula em pontos "naturais"; depois tudo encolhe para caber.
    // Deitado, as caixas são mais estreitas: seis passos lado a lado ainda deixam a letra legível.
    let (w, h, vao_fluxo, vao_lado) = (if op.deitado { 130.0 } else { 170.0 }, 64.0, 34.0, 46.0);
    let (passo_lado, passo_fluxo) = if op.deitado { (h + vao_lado, w + vao_fluxo + 10.0) } else { (w + vao_lado, h + vao_fluxo) };
    let [ax, ay, aw, ah] = op.area;
    // Fluxo comprido continua numa faixa ao lado (em pé: outra coluna; deitado: outra fileira), como texto
    // em colunas: sem isso cada passo novo encolhia o desenho todo. Fica o número de faixas com a maior letra.
    let medidas = |faixas: f32| {
        let por_faixa = (linhas / faixas).ceil();
        let (w, h) = if op.deitado {
            (por_faixa * passo_fluxo - vao_fluxo - 10.0, faixas * colunas * passo_lado - vao_lado)
        } else {
            (faixas * colunas * passo_lado - vao_lado, por_faixa * passo_fluxo - vao_fluxo)
        };
        (por_faixa, w, h, (aw / w).min(ah / h).min(1.3), faixas as usize)
    };
    let mut melhor = medidas(1.0);
    for faixas in 2..=4 {
        let m = medidas(faixas as f32);
        // Só divide se o desenho teria de encolher abaixo do tamanho natural e a divisão o salva de verdade
        // (e nunca deixa uma faixa vazia); ampliar além do natural não conta.
        if faixas as f32 <= linhas && m.3.min(1.0) > melhor.3.min(1.0) * 1.15 {
            melhor = m;
        }
    }
    let lugar = faixas_das_linhas(f, linhas as usize, melhor.0 as usize, melhor.4);
    let (faixas, por_faixa) = (lugar.last().map_or(1, |p| p.0 + 1) as f32, lugar.iter().map(|p| p.1 + 1).max().unwrap_or(1) as f32);
    let (natural_w, natural_h) = if op.deitado {
        (por_faixa * passo_fluxo - vao_fluxo - 10.0, faixas * colunas * passo_lado - vao_lado)
    } else {
        (faixas * colunas * passo_lado - vao_lado, por_faixa * passo_fluxo - vao_fluxo)
    };
    let escala = (aw / natural_w).min(ah / natural_h).min(1.3);
    let (ox, oy) = (ax + (aw - natural_w * escala) / 2.0, ay + (ah - natural_h * escala) / 2.0);
    let claro = |c: &str| !crate::dados::cor_escura(c);
    let mut saida = Vec::new();
    for no in &f.nos {
        let (faixa, linha) = lugar.get(no.linha).copied().unwrap_or((0, no.linha));
        let coluna = no.coluna + faixa * colunas as usize;
        let (cx, cy) = if op.deitado {
            (linha as f32 * passo_fluxo, coluna as f32 * passo_lado)
        } else {
            (coluna as f32 * passo_lado, linha as f32 * passo_fluxo)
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
            // O índice do passo: liga a forma à linha do texto guardado em `#FLUXO`.
            dados: format!("#PASSO {}\n", saida.len()),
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
    } else if b[0] >= a[0] + a[2] + 10.0 {
        // Para cima e para a direita: o fluxo que continua na coluna ao lado. Sai pelo lado, sobe pelo vão
        // entre as colunas e entra por cima do destino.
        let vao = (a[0] + a[2] + b[0]) / 2.0;
        let (ay, acima) = (a[1] + a[3] / 2.0, b_cima - 14.0);
        vec![[a[0] + a[2], ay], [vao, ay], [vao, acima], [bcx, acima], [bcx, b_cima]]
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
        let fluxo = self.fluxograma_ler(texto)?;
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
        // O passo que a pessoa arrastou sozinho fica arrastado no desenho novo (antes voltava ao lugar).
        let desvios = self.fluxograma_desvios(grupo, deitado, area);
        let passos: Vec<String> = novos.iter().filter(|e| passo_de(e).is_some()).map(|e| e.texto.clone()).collect();
        for e in novos.iter_mut().filter(|e| passo_de(e).is_some()) {
            let unico = passos.iter().filter(|t| **t == e.texto).count() == 1;
            if let Some((_, [dx, dy])) = desvios.iter().find(|(t, _)| unico && *t == e.texto) {
                e.x += dx;
                e.y += dy;
            }
        }
        let n_nos = fluxo.nos.len();
        if let Some(primeiro) = novos.first_mut() {
            let [x, y, w, h] = area;
            primeiro.dados = format!("#FLUXO {} {x},{y},{w},{h} {}\n{}", if deitado { "deitado" } else { "em_pe" }, guardar(texto), primeiro.dados);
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

    /// O quanto cada passo do fluxograma `grupo` foi arrastado sozinho, pelo texto da forma (só textos únicos):
    /// a distância entre onde ele está e onde o layout guardado o pôs, menos o que a área nova (`area`) já andou
    /// — o desenho arrastado inteiro anda pela área, não passo a passo. Virar (`deitado` mudou) refaz tudo.
    fn fluxograma_desvios(&self, grupo: u32, deitado: bool, area: [f32; 4]) -> Vec<(String, [f32; 2])> {
        let passos: Vec<&Elemento> = self.slide().elementos.iter().filter(|e| e.grupo == grupo && passo_de(e).is_some()).collect();
        let guardado = self.slide().elementos.iter().filter(|e| e.grupo == grupo).find_map(fonte_do_elemento);
        let Some((texto, deitado_antes, Some(antes))) = guardado else { return Vec::new() };
        let Ok(fluxo) = self.fluxograma_ler(&texto) else { return Vec::new() };
        if deitado_antes != deitado {
            return Vec::new();
        }
        let layout = elementos(&fluxo, Opcoes { area: antes, deitado }, ("", "", ""), "");
        let (ax, ay) = (area[0] - antes[0], area[1] - antes[1]);
        passos
            .iter()
            .filter(|e| passos.iter().filter(|o| o.texto == e.texto).count() == 1)
            .filter_map(|e| {
                let k = passo_de(e)?;
                let l = layout.iter().find(|l| passo_de(l) == Some(k))?;
                let d = [e.x - l.x - ax, e.y - l.y - ay];
                (d[0].abs() > 0.5 || d[1].abs() > 0.5).then(|| (e.texto.clone(), d))
            })
            .collect()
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

    /// O texto do fluxograma lido com o "Sim"/"Não" da interface.
    fn fluxograma_ler(&self, texto: &str) -> Result<Fluxo, String> {
        let d = &self.dicas;
        if d.sim.is_empty() || d.nao.is_empty() { ler(texto) } else { ler_com(texto, (&d.sim, &d.nao)) }
    }

    /// O passo do fluxograma que a forma `id` é: grupo, texto guardado, deitado, área guardada e índice.
    /// Barato (o palco pergunta a cada desenho); a área de quem vai redesenhar vem de [`Sessao::fluxograma_area_atual`].
    fn fluxograma_do_passo(&self, id: u64) -> Option<(u32, String, bool, [f32; 4], usize)> {
        let e = self.slide().elementos.iter().find(|e| e.id == id && e.grupo != 0)?;
        let k = passo_de(e)?;
        let (texto, deitado, area) = self.slide().elementos.iter().filter(|x| x.grupo == e.grupo).find_map(fonte_do_elemento)?;
        Some((e.grupo, texto, deitado, area?, k))
    }

    /// A área para redesenhar: segue o desenho. Se a pessoa o arrastou, o 1º passo não está onde o
    /// layout o pôs e a área anda junto (senão o próximo "+" o puxava de volta).
    fn fluxograma_area_atual(&self, grupo: u32, texto: &str, deitado: bool, mut area: [f32; 4]) -> [f32; 4] {
        let agora = self.slide().elementos.iter().find(|x| x.grupo == grupo && passo_de(x) == Some(0));
        let antes = self.fluxograma_ler(texto).ok().and_then(|f| elementos(&f, Opcoes { area, deitado }, ("", "", ""), "").into_iter().next());
        if let (Some(a), Some(b)) = (agora, antes) {
            area[0] += a.x - b.x;
            area[1] += a.y - b.y;
        }
        area
    }

    /// A forma selecionada, se for um passo de fluxograma (e o sentido dele): é onde o palco põe os "+".
    pub fn fluxograma_passo_selecionado(&self) -> Option<(u64, bool)> {
        let [id] = self.selecao[..] else { return None };
        self.fluxograma_do_passo(id).map(|(_, _, d, _, _)| (id, d))
    }

    /// O texto guardado com os textos que estão nas formas agora (a pessoa edita direto na forma).
    fn fluxograma_texto_atual(&self, grupo: u32, texto: &str, removidos: &[usize]) -> Result<String, String> {
        let mudados: Vec<(usize, String)> = self.slide().elementos.iter().filter(|e| e.grupo == grupo).filter_map(|e| Some((passo_de(e)?, e.texto.clone()))).collect();
        sincronizar(texto, &mudados, removidos)
    }

    /// Acrescenta um passo (ou uma decisão) depois da forma `id` e redesenha o fluxograma, num passo
    /// do desfazer. `novos`: os textos do passo, da pergunta e do "Não". Devolve a forma nova, que fica selecionada.
    pub fn fluxograma_acrescentar(&mut self, id: u64, decisao: bool, novos: (&str, &str, &str)) -> Result<u64, String> {
        let (grupo, texto, deitado, area, k) = self.fluxograma_do_passo(id).ok_or("Selecione uma forma do fluxograma.")?;
        let area = self.fluxograma_area_atual(grupo, &texto, deitado, area);
        let texto = self.fluxograma_texto_atual(grupo, &texto, &[])?;
        let (novo, k_novo) = acrescentar(&texto, k, decisao, novos)?;
        self.fluxograma_previa(&novo, deitado, Some(grupo), None, area)?;
        self.confirmar_previa();
        let id_novo = self.slide().elementos.iter().find(|e| e.grupo == grupo && passo_de(e) == Some(k_novo)).map(|e| e.id).ok_or("O passo novo não entrou.")?;
        self.selecao = vec![id_novo];
        Ok(id_novo)
    }

    /// Troca o sentido do fluxograma da forma `id` (de cima para baixo ↔ da esquerda para a direita),
    /// num passo do desfazer; a forma continua selecionada.
    pub fn fluxograma_virar(&mut self, id: u64) -> Result<(), String> {
        let (grupo, texto, deitado, area, k) = self.fluxograma_do_passo(id).ok_or("Selecione uma forma do fluxograma.")?;
        let area = self.fluxograma_area_atual(grupo, &texto, deitado, area);
        let texto = self.fluxograma_texto_atual(grupo, &texto, &[])?;
        self.fluxograma_previa(&texto, !deitado, Some(grupo), None, area)?;
        self.confirmar_previa();
        self.selecao = self.slide().elementos.iter().filter(|e| e.grupo == grupo && passo_de(e) == Some(k)).map(|e| e.id).collect();
        Ok(())
    }

    /// Os passos anteriores para onde o passo `id` pode voltar (o menu do botão direito).
    pub fn fluxograma_voltas(&self, id: u64) -> Vec<(usize, String)> {
        let Some((grupo, texto, _, _, k)) = self.fluxograma_do_passo(id) else { return Vec::new() };
        self.fluxograma_texto_atual(grupo, &texto, &[]).map(|t| voltas_possiveis(&t, k)).unwrap_or_default()
    }

    /// Faz o passo `id` voltar ao passo `alvo` e redesenha, num passo do desfazer.
    pub fn fluxograma_voltar(&mut self, id: u64, alvo: usize) -> Result<(), String> {
        let (grupo, texto, deitado, area, k) = self.fluxograma_do_passo(id).ok_or("Selecione uma forma do fluxograma.")?;
        let area = self.fluxograma_area_atual(grupo, &texto, deitado, area);
        let novo = voltar(&self.fluxograma_texto_atual(grupo, &texto, &[])?, k, alvo)?;
        self.fluxograma_previa(&novo, deitado, Some(grupo), None, area)?;
        self.confirmar_previa();
        self.selecao = self.slide().elementos.iter().filter(|e| e.grupo == grupo && passo_de(e) == Some(k)).map(|e| e.id).collect();
        Ok(())
    }

    /// Seleciona o fluxograma inteiro da forma `id` (formas, setas e rótulos): para arrastar ou copiar o
    /// desenho todo, já que clicar num passo pega só ele.
    pub fn fluxograma_selecionar_tudo(&mut self, id: u64) -> bool {
        let Some((grupo, ..)) = self.fluxograma_do_passo(id) else { return false };
        self.selecao = self.slide().elementos.iter().filter(|e| e.grupo == grupo).map(|e| e.id).collect();
        true
    }

    /// Excluir com passos de um só fluxograma selecionados: tira os passos do texto e redesenha
    /// (sem passos, o fluxograma inteiro sai). `None` se a seleção não é só de passos.
    pub(crate) fn fluxograma_remover(&mut self) -> Option<Result<Mudanca, String>> {
        let passos: Vec<(u32, String, bool, [f32; 4], usize)> = self.selecao.iter().map(|id| self.fluxograma_do_passo(*id)).collect::<Option<_>>()?;
        let (grupo, texto, deitado, area, _) = passos.first()?.clone();
        if passos.iter().any(|p| p.0 != grupo) {
            return None;
        }
        let removidos: Vec<usize> = passos.iter().map(|p| p.4).collect();
        let area = self.fluxograma_area_atual(grupo, &texto, deitado, area);
        let r = (|| {
            let novo = self.fluxograma_texto_atual(grupo, &texto, &removidos)?;
            if ler(&novo).is_err() {
                // Sem passos (ou o que sobrou não fecha): sai o desenho todo.
                return self.editar(|s| {
                    s.selecao.clear();
                    s.slide_mut().elementos.retain(|e| e.grupo != grupo);
                    Ok((vec![s.atual], false))
                });
            }
            self.fluxograma_previa(&novo, deitado, Some(grupo), None, area)?;
            self.confirmar_previa();
            self.selecao.clear();
            Ok(Mudanca { versao: self.versao, slides: vec![self.atual], lista: false })
        })();
        Some(r)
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
        let (texto, deitado, _) = s.slide().elementos.iter().filter(|e| e.grupo == g).find_map(fonte_do_elemento).unwrap();
        assert_eq!((texto.as_str(), deitado), (EXEMPLO, true));
        // Clicar num passo pega só ele (não o grupo): é nele que os "+" agem.
        let passo = s.slide().elementos.iter().find(|e| e.texto == "Enviar").unwrap().id;
        assert!(s.selecionar_por_id(passo));
        assert_eq!(s.fluxograma_passo_selecionado(), Some((passo, true)));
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

    #[test]
    fn passo_volta_a_um_anterior_pelo_menu() {
        let texto = "Início\nPreparar\nTestar\nFim";
        assert_eq!(voltas_possiveis(texto, 2), vec![(0, "Início".into()), (1, "Preparar".into())]);
        let novo = voltar(texto, 2, 1).unwrap();
        assert_eq!(novo, "Início\nPreparar\nTestar -> Preparar\nFim");
        let f = ler(&novo).unwrap();
        assert!(f.ligacoes.iter().any(|l| l.de == 2 && l.para == 1), "a seta volta: {:?}", f.ligacoes);
        // Trocar o destino de novo troca o salto, não acumula.
        assert_eq!(voltar(&novo, 2, 0).unwrap(), "Início\nPreparar\nTestar -> Início\nFim");
        // Nomes repetidos não aparecem (a seta iria para o primeiro deles).
        assert_eq!(voltas_possiveis("Início\nPasso\nPasso\nFim", 3), vec![(0, "Início".into())]);
        assert!(voltar("Início\nPasso\nPasso\nFim", 3, 1).is_err());
    }

    #[test]
    fn acrescenta_e_tira_passos_pelo_slide() {
        let novos = ("Novo passo", "Nova decisão?", "Não");
        // Depois de uma decisão, o passo novo vem depois dos caminhos; o salto passa para o novo.
        let (t, k) = acrescentar(EXEMPLO, 2, false, novos).unwrap();
        assert_eq!(ler(&t).unwrap().nos[k].texto, "Novo passo");
        assert!(t.contains("Esperar entrega -> Tem estoque?\nNovo passo\nEnviar"), "{t}");
        let (t, k) = acrescentar(EXEMPLO, 5, false, novos).unwrap();
        assert!(t.contains("       Esperar entrega\n       Novo passo -> Tem estoque?"), "{t}");
        assert_eq!(ler(&t).unwrap().nos[k].texto, "Novo passo");
        // O segundo passo novo ganha número (o "Voltar para" precisa de nomes únicos).
        let (t2, k2) = acrescentar(&t, k, false, novos).unwrap();
        assert_eq!(ler(&t2).unwrap().nos[k2].texto, "Novo passo 2");
        let (t3, k3) = acrescentar(&t2, k2, true, novos).unwrap();
        let (t3, k4) = acrescentar(&t3, k3, true, novos).unwrap();
        assert_eq!(ler(&t3).unwrap().nos[k4].texto, "Nova decisão 2?");
        // Decisão nova dentro de um caminho rotulado: fica no caminho, com o "Não" ao lado.
        let (t, k) = acrescentar(EXEMPLO, 3, true, novos).unwrap();
        let f = ler(&t).unwrap();
        assert_eq!(f.nos[k].forma, Forma::Decisao);
        assert!(f.ligacoes.iter().any(|l| l.de == 3 && l.para == k));
        // Texto mudado na forma: o nome segue, e quem saltava para ele também.
        let t = sincronizar(EXEMPLO, &[(2, "Há estoque?".into())], &[]).unwrap();
        assert!(t.contains("Há estoque?\n") && t.contains("-> Há estoque?"), "{t}");
        // Tirar o passo de um caminho rotulado guarda o nome do caminho para o passo de baixo.
        let t = sincronizar(EXEMPLO, &[], &[4]).unwrap();
        let f = ler(&t).unwrap();
        assert!(f.ligacoes.iter().any(|l| l.rotulo == "Não" && f.nos[l.para].texto == "Esperar entrega"), "{t}");
        // Tirar a decisão leva os caminhos dela; o salto para ela some.
        let t = sincronizar(EXEMPLO, &[], &[2]).unwrap();
        assert_eq!(ler(&t).unwrap().nos.len(), 4, "{t}");
    }

    #[test]
    fn sessao_acrescenta_e_exclui_passos_num_desfazer_cada() {
        let mut s = Sessao::default();
        s.slide_novo("em_branco").unwrap();
        s.fluxograma_previa("Início\nPasso\nFim", false, None, None, [50.0, 50.0, 800.0, 440.0]).unwrap();
        s.confirmar_previa();
        let passo = s.slide().elementos.iter().find(|e| e.texto == "Passo").unwrap().id;
        s.selecao = vec![passo];
        assert_eq!(s.fluxograma_passo_selecionado(), Some((passo, false)));
        // O que se escreveu na forma não se perde ao acrescentar.
        s.slide_mut().elementos.iter_mut().find(|e| e.id == passo).unwrap().texto = "Conferir".into();
        let novo = s.fluxograma_acrescentar(passo, false, ("Novo passo", "Nova decisão?", "Não")).unwrap();
        let textos: Vec<String> = s.slide().elementos.iter().filter(|e| passo_de(e).is_some()).map(|e| e.texto.clone()).collect();
        assert_eq!(textos, ["Início", "Conferir", "Novo passo", "Fim"]);
        assert_eq!(s.selecao, vec![novo]);
        // Arrastar o desenho todo e acrescentar: ele fica onde foi posto.
        let x0: Vec<f32> = s.slide().elementos.iter().filter(|e| passo_de(e).is_some()).map(|e| e.x + e.largura / 2.0).collect();
        for e in s.slide_mut().elementos.iter_mut().filter(|e| e.grupo != 0) {
            e.x += 40.0;
        }
        let mais = s.fluxograma_acrescentar(novo, false, ("Outro", "?", "Não")).unwrap();
        let outro = s.slide().elementos.iter().find(|e| e.id == mais).map(|e| e.x + e.largura / 2.0).unwrap();
        assert!((outro - (x0[2] + 40.0)).abs() < 1.0, "o passo novo entra no lugar arrastado: {outro} vs {}", x0[2] + 40.0);
        s.desfazer().unwrap();
        // Arrastar um passo sozinho e acrescentar outro: o desvio dele fica (e a seta o segue).
        let centro = |s: &Sessao, t: &str| s.slide().elementos.iter().find(|e| e.texto == t).map(|e| (e.x + e.largura / 2.0, e.y)).unwrap();
        let desvio = |s: &Sessao| centro(s, "Conferir").0 - centro(s, "Novo passo").0;
        assert!(desvio(&s).abs() < 1.0, "na mesma coluna antes de arrastar");
        s.slide_mut().elementos.iter_mut().find(|e| e.texto == "Conferir").unwrap().x += 120.0;
        crate::outras_galerias::atualizar_conectores(s.slide_mut());
        s.fluxograma_acrescentar(novo, false, ("Depois", "?", "Não")).unwrap();
        assert!((desvio(&s) - 120.0).abs() < 1.0, "o passo arrastado não volta: {}", desvio(&s));
        let id_conferir = s.slide().elementos.iter().find(|e| e.texto == "Conferir").unwrap().id;
        let x_conferir = centro(&s, "Conferir").0;
        let seta = s.slide().elementos.iter().find(|e| e.dados.contains(&format!("#CON {id_conferir} "))).expect("seta que sai do passo");
        assert!(seta.x + seta.largura >= x_conferir - 1.0, "a seta sai do lugar novo");
        // O desenho todo arrastado depois: anda inteiro (comparado com o mesmo acrescentar sem o arraste,
        // porque o passo a mais pode quebrar o fluxo em colunas), e o desvio do passo continua.
        let depois = s.slide().elementos.iter().find(|e| e.texto == "Depois").unwrap().id;
        let mut controle = s.clone();
        controle.fluxograma_acrescentar(depois, false, ("Mais um", "?", "Não")).unwrap();
        for e in s.slide_mut().elementos.iter_mut().filter(|e| e.grupo != 0) {
            e.x += 30.0;
        }
        s.fluxograma_acrescentar(depois, false, ("Mais um", "?", "Não")).unwrap();
        for t in ["Início", "Conferir", "Mais um", "Fim"] {
            assert!((centro(&s, t).0 - centro(&controle, t).0 - 30.0).abs() < 1.0, "{t} anda junto com o desenho");
        }
        assert!((desvio(&s) - 120.0).abs() < 1.0, "e o passo arrastado continua desviado: {}", desvio(&s));
        s.desfazer().unwrap();
        s.desfazer().unwrap();
        // Virar: o mesmo passo segue selecionado, agora deitado, e um Ctrl+Z volta em pé.
        let y = |s: &Sessao| s.slide().elementos.iter().filter(|e| passo_de(e).is_some()).map(|e| e.y).collect::<Vec<_>>();
        s.fluxograma_virar(novo).unwrap();
        let virado = s.selecao[0];
        assert_eq!(s.fluxograma_passo_selecionado(), Some((virado, true)));
        assert_eq!(s.slide().elementos.iter().find(|e| e.id == virado).unwrap().texto, "Novo passo");
        assert!(y(&s).windows(2).all(|w| (w[0] - w[1]).abs() < 1.0), "deitado: os passos numa linha");
        s.desfazer().unwrap();
        s.selecao = vec![novo];
        assert_eq!(s.fluxograma_passo_selecionado(), Some((novo, false)));
        let setas = s.slide().elementos.iter().filter(|e| e.dados.contains("#CON ")).count();
        assert_eq!(setas, 3);
        // Excluir o passo: as setas se refazem (nenhuma solta).
        s.selecao_excluir().unwrap();
        assert_eq!(s.slide().elementos.iter().filter(|e| e.dados.contains("#CON ")).count(), 2);
        assert!(!s.slide().elementos.iter().any(|e| e.texto == "Novo passo"));
        s.desfazer().unwrap();
        assert!(s.slide().elementos.iter().any(|e| e.texto == "Novo passo"), "um Ctrl+Z devolve o passo");
        // Selecionar todos os passos e excluir tira o desenho inteiro.
        s.selecao = s.slide().elementos.iter().filter(|e| passo_de(e).is_some()).map(|e| e.id).collect();
        s.selecao_excluir().unwrap();
        assert!(s.slide().elementos.iter().all(|e| e.grupo == 0 || !e.dados.contains("#CON ")));
    }

    #[test]
    fn fluxo_comprido_continua_ao_lado_em_vez_de_encolher() {
        let altura = |n: usize, deitado: bool| {
            let texto = (0..n).map(|i| format!("Passo {i}")).collect::<Vec<_>>().join("\n");
            let els = elementos(&ler(&texto).unwrap(), Opcoes { area: [58.0, 32.0, 845.0, 481.0], deitado }, ("#1a73e8", "#202124", "#ffffff"), "Sans");
            let xs: std::collections::BTreeSet<i32> = els.iter().filter(|e| passo_de(e).is_some()).map(|e| e.x as i32).collect();
            (els[0].altura, xs.len())
        };
        let (h4, _) = altura(4, false);
        let (h10, colunas) = altura(10, false);
        assert!(colunas >= 2, "10 passos em pé viram duas colunas");
        assert!(h10 >= h4 * 0.7, "a forma quase não encolhe: {h4} → {h10}");
        let (h12, _) = altura(12, true);
        assert!(h12 >= 40.0, "deitado também quebra em fileiras: {h12}");
    }

}
