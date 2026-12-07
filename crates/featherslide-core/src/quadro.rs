//! O quadro de um slide: tudo o que a interface precisa para desenhá-lo, já resolvido —
//! as linhas de texto quebradas e posicionadas, as cores, a dica da caixa vazia. A
//! interface não decide nada: pinta (RECEITA.md §3, o "quadro").

use serde::Serialize;

use crate::dados::{self, Primitiva};
use crate::medida;
use crate::modelo::{Alinhamento, Elemento, Papel, Slide, Sombra, Tipo, Vertical};

/// Margem interna padrão da caixa de texto, em pontos (a do PowerPoint: 0,1" dos lados, 0,05" em cima e
/// embaixo); cada elemento pode ter a sua ([`Elemento::margem`]). `MARGEM_X` também separa as colunas.
pub const MARGEM_X: f32 = 7.2;
pub const MARGEM_Y: f32 = 3.6;
/// Altura da linha, em múltiplos do tamanho da letra.
pub const ENTRELINHA: f32 = 1.2;
/// Da linha de cima do texto até a linha de base, em múltiplos do tamanho (o ascendente da Liberation Sans).
const ASCENDENTE: f32 = 0.905;

/// As dicas das caixas vazias do layout, na língua da interface (a interface manda).
#[derive(Clone, Debug, Default)]
pub struct Dicas {
    pub titulo: String,
    pub subtitulo: String,
    pub corpo: String,
    /// A data de hoje no fuso da pessoa (`dd/mm/aaaa`), para o rodapé; vazia = a do relógio UTC.
    pub hoje: String,
    /// Os nomes dos caminhos que o fluxograma põe sozinho ("Sim"/"Não"); vazios = em português.
    pub sim: String,
    pub nao: String,
}

/// Uma linha de texto pronta: o texto e onde fica a linha de base, em pontos do slide.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LinhaDeTexto {
    pub texto: String,
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub glifos: Vec<crate::texto_formato::Glifo>,
    /// O parágrafo da linha na caixa (0, 1…), para animar por parágrafo.
    #[serde(skip)]
    pub paragrafo: usize,
}

/// Um elemento pronto para desenhar.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ElementoDesenhado {
    pub id: u64,
    pub tipo: &'static str,
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
    pub rotacao: f32,
    pub preenchimento: String,
    pub gradiente: Option<crate::estilo_forma::Gradiente>,
    pub contorno: String,
    pub espessura: f32,
    #[serde(skip_serializing_if = "crate::modelo::Imagem::esta_vazia")]
    pub imagem: crate::modelo::Imagem,
    /// Correções visuais para renderizadores e exportadores.
    pub visual_imagem: crate::imagem::VisualImagem,
    pub texto_alternativo: String,
    /// Os ajustes da forma (ver `Elemento::ajustes`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ajustes: Vec<f32>,
    /// A forma que recorta a imagem (`retangulo` = sem recorte).
    pub recorte: &'static str,
    /// Opacidade da imagem (1 = opaca) e tolerância do "remover fundo" (0 = desligado).
    pub opacidade: f32,
    pub fundo_removido: f32,
    /// Cor do fundo a remover (vazia = a dos cantos).
    pub fundo_cor: String,
    /// Suavidade da borda do remover fundo (0 duro … 1 suave).
    pub fundo_suave: f32,
    /// 0 = cor para alfa, 1 = só o fundo ligado à borda.
    pub fundo_modo: u8,
    /// Refinar a borda com filtro guiado.
    pub fundo_refino: bool,
    /// Marcas de manter/remover do watershed (ver `Elemento::fundo_marcas`).
    pub fundo_marcas: String,
    /// Ajuste (px, + expande, − contrai) e suavização (px) da borda do fundo removido.
    pub fundo_borda: f32,
    pub fundo_pena: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sombra: Option<Sombra>,
    pub linhas: Vec<LinhaDeTexto>,
    /// As linhas são a dica da caixa vazia (desenhada em cinza, só no editor).
    pub dica: bool,
    /// Transformação do texto artístico (vazia nos demais elementos).
    pub wordart: String,
    pub fonte: String,
    pub tamanho: f32,
    pub cor: String,
    /// Cor de fundo atrás do texto (vazia = sem).
    pub realce: String,
    pub negrito: bool,
    pub italico: bool,
    pub sublinhado: bool,
    pub tachado: bool,
    pub sublinhado_duplo: bool,
    pub tachado_duplo: bool,
    /// O desenho de uma tabela ou gráfico (vazio nos outros tipos); em pontos do slide.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub primitivas: Vec<Primitiva>,
    /// O retângulo (x, y, largura, altura) para o qual as primitivas foram calculadas: a
    /// interface usa para esticar o desenho enquanto se puxa uma alça.
    pub base: [f32; 4],
    /// As divisas internas de uma tabela (vazias nos outros tipos): x entre as colunas e y entre as
    /// linhas, em pontos do slide; onde se arrasta para mudar a medida.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub divisas: Vec<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub divisas_linhas: Vec<f32>,
}

/// O slide pronto para desenhar.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Quadro {
    pub versao: u64,
    pub largura: f32,
    pub altura: f32,
    pub fundo: String,
    pub elementos: Vec<ElementoDesenhado>,
}

/// O texto a mostrar: o do elemento ou, vazio e com papel de layout, a dica (só no editor).
fn texto_a_mostrar<'a>(e: &'a Elemento, dicas: &'a Dicas, editor: bool) -> (&'a str, bool) {
    if !e.texto.is_empty() || !editor {
        return (&e.texto, false);
    }
    let dica = match e.papel {
        Papel::Titulo => &dicas.titulo,
        Papel::Subtitulo => &dicas.subtitulo,
        Papel::Corpo => &dicas.corpo,
        Papel::Livre | Papel::Fundo => return ("", false),
    };
    (dica, true)
}

/// As linhas do texto da caixa, quebradas na largura dela e alinhadas.
fn linhas_de(e: &Elemento, texto: &str) -> Vec<LinhaDeTexto> {
    if texto.is_empty() || !e.tipo.aceita_texto() {
        return Vec::new();
    }
    let est = &e.estilo;
    let [m_esq, m_cima, _, m_baixo] = e.margens_do_texto();
    let duas_colunas = est.colunas == 2;
    let personalizado = !e.indices_texto.is_empty() || e.espacamento_letras != 0.0;
    let Quebra { linhas: quebradas, larg_col, corte, passo, ys, altura: altura_texto } = quebrar_caixa(e, texto);
    let par = est.paragrafo;
    let topo = match est.vertical {
        Vertical::Topo => e.y + m_cima,
        Vertical::Meio => e.y + m_cima + (e.altura - m_cima - m_baixo - altura_texto) / 2.0,
        Vertical::Base => e.y + e.altura - m_baixo - altura_texto,
    };
    let mut byte = 0;
    let mut paragrafo = 0;
    // A última linha de cada parágrafo não se justifica.
    let fecha: Vec<bool> = (0..quebradas.len()).map(|i| quebradas.get(i + 1).is_none_or(|(_, abre)| *abre)).collect();
    quebradas
        .into_iter()
        .enumerate()
        .map(|(i, (texto, primeira))| {
            if primeira && i > 0 {
                paragrafo += 1;
            }
            let col_idx = if duas_colunas && i >= corte { 1 } else { 0 };
            let offset_x = if col_idx == 1 { larg_col + MARGEM_X } else { 0.0 };
            let recuo = par.recuo + if primeira { par.primeira_linha } else { 0.0 };
            let base_x = e.x + m_esq + offset_x + recuo;
            let larg_col = (larg_col - recuo - par.recuo_direito).max(0.0);
            let inicio = e.texto.get(byte..).and_then(|s|s.find(&texto)).map_or(byte,|p|byte+p);
            byte = inicio + texto.len();
            let mut largura = if personalizado { texto.char_indices().map(|(i,c)|crate::texto_formato::avancar(e,inicio+i,c)).sum::<f32>() - if texto.is_empty(){0.0}else{e.espacamento_letras} } else { medida::largura_na_fonte(&texto, est.tamanho, est.negrito, est.italico, &est.fonte) };
            let x = match est.alinhamento {
                Alinhamento::Esquerda | Alinhamento::Justificado => base_x,
                Alinhamento::Centro => base_x + (larg_col - largura) / 2.0,
                Alinhamento::Direita => base_x + larg_col - largura,
            };
            let y = topo + ys[i] + (passo - est.tamanho) / 2.0 + est.tamanho * ASCENDENTE;
            let mut glifos = Vec::new();
            // Justificado: as palavras espalhadas até a borda, cada uma no seu glifo (a tela e o PDF
            // desenham os glifos); `largura` passa a ser a da coluna, para o sublinhado ir junto.
            // shortcut: só sem sobrescrito/espaçamento de letras (`personalizado`), justificar esses quando pedirem.
            if est.alinhamento == Alinhamento::Justificado && !personalizado && !fecha[i] {
                let palavras: Vec<&str> = texto.split(' ').filter(|p| !p.is_empty()).collect();
                let medir = |p: &str| medida::largura_na_fonte(p, est.tamanho, est.negrito, est.italico, &est.fonte);
                let soma: f32 = palavras.iter().map(|p| medir(p)).sum();
                let vao = if palavras.len() > 1 { (larg_col - soma) / (palavras.len() - 1) as f32 } else { 0.0 };
                // Vão enorme (linha com duas palavras numa coluna larga) fica feio: essa linha não estica.
                if vao > 0.0 && vao < est.tamanho * 2.0 {
                    let mut gx = x;
                    for p in &palavras {
                        glifos.push(crate::texto_formato::Glifo { texto: p.to_string(), x: gx, y, tamanho: est.tamanho, largura: medir(p) });
                        gx += medir(p) + vao;
                    }
                    largura = larg_col;
                }
            }
            if personalizado {
                let mut gx=x;
                for (i,c) in texto.char_indices() {
                    let nivel=crate::texto_formato::nivel(e,inicio+i);
                    let tamanho=est.tamanho*if nivel==0{1.0}else{0.65};
                    let gy=y+if nivel>0{-est.tamanho*0.35}else if nivel<0{est.tamanho*0.2}else{0.0};
                    let largura=crate::texto_formato::avancar(e,inicio+i,c);
                    glifos.push(crate::texto_formato::Glifo{texto:c.to_string(),x:gx,y:gy,tamanho,largura});
                    gx+=largura;
                }
            }
            LinhaDeTexto { texto, x, y, largura, glifos, paragrafo }
        })
        .collect()
}

/// O texto quebrado na caixa.
struct Quebra {
    /// Cada linha e se ela abre um parágrafo.
    linhas: Vec<(String, bool)>,
    /// A largura da coluna (sem os recuos).
    larg_col: f32,
    /// Quantas linhas ficam na 1ª coluna.
    corte: usize,
    /// A altura de uma linha.
    passo: f32,
    /// O topo de cada linha, a partir do topo da coluna dela.
    ys: Vec<f32>,
    /// A altura do texto na coluna mais alta.
    altura: f32,
}

/// A quebra de linha dentro do parágrafo (U+2028, o `a:br` do PowerPoint, Shift+Enter): a linha seguinte continua
/// o parágrafo (sem o espaço entre parágrafos). O `\n` separa parágrafos.
pub const QUEBRA_DE_LINHA: char = '\u{2028}';

/// O texto quebrado na largura da caixa, com os recuos e o espaço entre os parágrafos.
fn quebrar_caixa(e: &Elemento, texto: &str) -> Quebra {
    let est = &e.estilo;
    let par = est.paragrafo;
    let entrelinha = if est.entrelinha > 0.0 { est.entrelinha } else { ENTRELINHA };
    let [m_esq, _, m_dir, _] = e.margens_do_texto();
    let util = (e.largura - m_esq - m_dir).max(est.tamanho);
    let duas_colunas = est.colunas == 2;
    let larg_col = if duas_colunas { ((util - MARGEM_X) / 2.0).max(est.tamanho) } else { util };
    // A 1ª linha de cada parágrafo tem o seu recuo; as outras, o recuo do parágrafo.
    let resto = (larg_col - par.recuo - par.recuo_direito).max(est.tamanho);
    let primeira = (resto - par.primeira_linha).max(est.tamanho);
    let personalizado = !e.indices_texto.is_empty() || e.espacamento_letras != 0.0;
    let linhas: Vec<(String, bool)> = if personalizado {
        quebrar_personalizado(e, texto, primeira, resto)
    } else {
        let quebrar = |p: &str, w: f32| medida::quebrar_na_fonte(p, est.tamanho, est.negrito, est.italico, &est.fonte, w);
        // A quebra de linha (`QUEBRA_DE_LINHA`, o `a:br` do .pptx) começa outra linha no mesmo parágrafo: sem o
        // espaço entre parágrafos nem o recuo da 1ª linha.
        let pedacos = |p: &str| p.split(QUEBRA_DE_LINHA).map(str::to_string).collect::<Vec<_>>();
        texto.split('\n').flat_map(|p| {
            let mut pedacos = pedacos(p).into_iter();
            let p = pedacos.next().unwrap_or_default();
            let p = p.as_str();
            let mut ls = quebrar(p, primeira);
            if ls.len() > 1 && primeira != resto {
                // Só a 1ª linha usa a largura dela; o resto do parágrafo quebra de novo na outra.
                // A quebra tira os espaços do começo: conta a partir do texto sem eles.
                let ini = p.len() - p.trim_start_matches(' ').len();
                let depois = p.get(ini + ls[0].len()..).unwrap_or("").trim_start_matches(' ');
                ls.truncate(1);
                ls.extend(quebrar(depois, resto));
            }
            let mut ls: Vec<(String, bool)> = ls.into_iter().enumerate().map(|(i, l)| (l, i == 0)).collect();
            ls.extend(pedacos.flat_map(|q| quebrar(&q, resto)).map(|l| (l, false)));
            ls
        }).collect()
    };
    let corte = if duas_colunas { linhas.len().div_ceil(2) } else { linhas.len() };
    let passo = est.tamanho * entrelinha;
    let (mut ys, mut altura, mut y) = (Vec::with_capacity(linhas.len()), 0.0_f32, 0.0_f32);
    for (i, (_, abre)) in linhas.iter().enumerate() {
        if i == corte {
            y = 0.0;
        }
        // O espaço antes não empurra a 1ª linha da coluna; o depois vem antes do próximo parágrafo.
        if *abre && i != 0 && i != corte {
            y += par.antes + par.depois;
        }
        ys.push(y);
        y += passo;
        altura = altura.max(y);
    }
    Quebra { linhas, larg_col, corte, passo, ys, altura }
}

/// Menor fração da letra ao encolher (a do PowerPoint é 25 %; abaixo de 40 % ninguém lê no telão).
const ENCOLHER_ATE: f32 = 0.4;

/// A fração (≤ 1) a que a letra encolhe para o texto caber na altura da caixa, como o "reduzir o
/// texto ao ultrapassar" do PowerPoint. Nas caixas do layout (título, subtítulo, corpo) e nas formas
/// de um grupo (diagrama, fluxograma), como o SmartArt; a caixa livre e a forma solta ficam como a pessoa as fez.
pub fn escala_do_texto(e: &Elemento) -> f32 {
    escala_para(&caixa_visivel(e), &e.texto)
}

/// O elemento com a caixa que se vê (a forma espelhada tem largura/altura negativa; o texto não espelha).
fn caixa_visivel(e: &Elemento) -> std::borrow::Cow<'_, Elemento> {
    if e.largura < 0.0 || e.altura < 0.0 {
        let [x, y, largura, altura] = crate::escala::visivel([e.x, e.y, e.largura, e.altura]);
        std::borrow::Cow::Owned(Elemento { x, y, largura, altura, ..e.clone() })
    } else {
        std::borrow::Cow::Borrowed(e)
    }
}

fn escala_para(e: &Elemento, texto: &str) -> f32 {
    let no_grupo = e.grupo != 0 && e.tipo != Tipo::Texto;
    if !(e.papel.do_layout() || no_grupo) || e.sem_encolher || texto.is_empty() || !e.tipo.aceita_texto() || e.tipo == Tipo::WordArt {
        return 1.0;
    }
    let [m_esq, m_cima, m_dir, m_baixo] = e.margens_do_texto();
    let cabe = e.altura.abs() - m_cima - m_baixo;
    // Na forma de diagrama, a palavra mais larga também tem de caber: senão ela quebra no meio ("Prep/arar").
    let pela_palavra = if no_grupo {
        let est = &e.estilo;
        let maior = texto.split_whitespace().map(|p| medida::largura_na_fonte(p, est.tamanho, est.negrito, est.italico, &est.fonte)).fold(0.0, f32::max);
        let largura = e.largura.abs() - m_esq - m_dir;
        if maior > largura && largura > 0.0 { largura / maior } else { 1.0 }
    } else {
        1.0
    };
    let altura = |f: f32| quebrar_caixa(&com_escala(e, f), texto).altura;
    // Uma linha só numa caixa do layout não encolhe: o rótulo baixinho com entrelinha herdada (12 pt numa caixa de
    // 14 pt, linha de 18 pt) saía a 70 %; o PowerPoint e o LibreOffice o desenham inteiro (o `fontScale` do arquivo já vem lido).
    if !no_grupo && quebrar_caixa(e, texto).linhas.len() <= 1 {
        return 1.0;
    }
    if cabe <= 0.0 || altura(1.0) <= cabe + 0.01 {
        return if pela_palavra < 1.0 { ((pela_palavra * 40.0).floor() / 40.0).max(ENCOLHER_ATE) } else { 1.0 };
    }
    if altura(ENCOLHER_ATE) > cabe {
        return ENCOLHER_ATE;
    }
    // A altura desce aos degraus (linhas inteiras): a busca acha o maior tamanho que ainda cabe.
    let (mut cabe_em, mut nao_cabe) = (ENCOLHER_ATE, 1.0);
    for _ in 0..10 {
        let meio = (cabe_em + nao_cabe) / 2.0;
        if altura(meio) <= cabe { cabe_em = meio } else { nao_cabe = meio }
    }
    // Arredonda para baixo em passos de 2,5 % (o `fontScale` do .pptx anda assim): a tela não treme a cada letra.
    ((cabe_em.min(pela_palavra) * 40.0).floor() / 40.0).max(ENCOLHER_ATE)
}

/// A altura de que a caixa de texto livre precisa para o texto caber (`None` se já cabe): ela
/// cresce para baixo ao receber texto, como a caixa de texto do PowerPoint. Não encolhe: o tamanho
/// que a pessoa deu fica.
pub fn altura_para_caber(e: &Elemento) -> Option<f32> {
    if e.tipo != Tipo::Texto || e.papel != Papel::Livre || e.texto.is_empty() || e.altura <= 0.0 {
        return None;
    }
    let [_, m_cima, _, m_baixo] = e.margens_do_texto();
    let precisa = quebrar_caixa(e, &e.texto).altura + m_cima + m_baixo;
    (precisa > e.altura + 0.01).then_some(precisa)
}

fn com_escala(e: &Elemento, f: f32) -> Elemento {
    let mut e = e.clone();
    e.estilo.tamanho *= f;
    e.espacamento_letras *= f;
    e
}

/// Um elemento pronto para desenhar.
fn desenhar(e: &Elemento, dicas: &Dicas, editor: bool) -> ElementoDesenhado {
    desenhar_com(e, dicas, editor, None)
}

/// A fração a que a letra de cada elemento encolhe para caber ([`escala_do_texto`]). As formas de um grupo
/// (diagrama, fluxograma) encolhem todas igual, como o SmartArt: a menor fração do grupo vale para as que
/// têm o mesmo tamanho de letra. O `.pptx` exportado usa a mesma conta.
pub fn escalas_dos_textos(elementos: &[&Elemento], dicas: &Dicas, editor: bool) -> Vec<f32> {
    let propria: Vec<f32> = elementos.iter().map(|e| escala_para(&caixa_visivel(e), texto_a_mostrar(e, dicas, editor).0)).collect();
    let do_grupo = |e: &Elemento| e.grupo != 0 && e.tipo != Tipo::Texto && !e.texto.is_empty();
    let mut menor: std::collections::HashMap<(u32, u32), f32> = std::collections::HashMap::new();
    for (e, f) in elementos.iter().zip(&propria).filter(|(e, _)| do_grupo(e)) {
        let m = menor.entry((e.grupo, e.estilo.tamanho.to_bits())).or_insert(1.0);
        *m = m.min(*f);
    }
    elementos
        .iter()
        .zip(propria)
        .map(|(e, f)| if do_grupo(e) { f.min(menor.get(&(e.grupo, e.estilo.tamanho.to_bits())).copied().unwrap_or(1.0)) } else { f })
        .collect()
}

/// `escala`: a fração da letra já decidida (o grupo todo usa a mesma); `None` = a desta forma.
fn desenhar_com(e: &Elemento, dicas: &Dicas, editor: bool, escala: Option<f32>) -> ElementoDesenhado {
    let (texto, dica) = texto_a_mostrar(e, dicas, editor);
    let escala = escala.unwrap_or_else(|| escala_para(&caixa_visivel(e), texto));
    let divisas = if e.tipo == Tipo::Tabela { dados::divisas(e) } else { Default::default() };
    let encolhido;
    let e = if escala < 1.0 {
        encolhido = com_escala(e, escala);
        &encolhido
    } else {
        e
    };
    ElementoDesenhado {
        id: e.id,
        tipo: e.tipo.nome(),
        x: e.x,
        y: e.y,
        largura: e.largura,
        altura: e.altura,
        rotacao: e.rotacao,
        // A cor do ícone vai dentro das primitivas; a caixa em si não leva fundo.
        preenchimento: if matches!(e.tipo, Tipo::Icone | Tipo::Caminho) || (crate::novas_formas::suporta(e.tipo) && e.gradiente.is_none() && e.opacidade==1.0 && e.sombra.cor.is_empty()) { String::new() } else { e.preenchimento.clone() },
        gradiente: e.gradiente.clone(),
        contorno: if matches!(e.tipo, Tipo::Icone | Tipo::Caminho) || (crate::novas_formas::suporta(e.tipo) && e.gradiente.is_none() && e.opacidade==1.0 && e.sombra.cor.is_empty()) { String::new() } else { e.contorno.clone() },
        espessura: e.espessura,
        // Os bytes do vídeo não vão ao desenho (nenhum desenhista tenta abri-los como foto).
        imagem: if e.tipo == Tipo::Midia { Default::default() } else { e.imagem.clone() },
        visual_imagem: e.visual_imagem.clone(),
        texto_alternativo: e.texto_alternativo.clone(),
        ajustes: e.ajustes.clone(),
        recorte: e.recorte.nome(),
        opacidade: e.opacidade,
        fundo_removido: e.fundo_removido,
        fundo_cor: e.fundo_cor.clone(),
        fundo_suave: e.fundo_suave,
        fundo_modo: e.fundo_modo,
        fundo_refino: e.fundo_refino,
        fundo_marcas: e.fundo_marcas.clone(),
        fundo_borda: e.fundo_borda,
        fundo_pena: e.fundo_pena,
        sombra: (!e.sombra.cor.is_empty()).then(|| e.sombra.clone()),
        // Forma espelhada (largura ou altura negativa): o texto não espelha, vai na caixa normal (como no PowerPoint).
        linhas: linhas_de(&caixa_visivel(e), texto),
        dica,
        wordart: if e.tipo == Tipo::WordArt { e.dados.clone() } else { String::new() },
        fonte: e.estilo.fonte.clone(),
        tamanho: e.estilo.tamanho,
        cor: if dica { "#80868b".into() } else { e.estilo.cor.clone() },
        realce: if dica { String::new() } else { e.estilo.realce.clone() },
        negrito: e.estilo.negrito,
        italico: e.estilo.italico,
        sublinhado: e.estilo.sublinhado && !dica,
        tachado: e.estilo.tachado && !dica,
        sublinhado_duplo: e.estilo.sublinhado_duplo,
        tachado_duplo: e.estilo.tachado_duplo,
        primitivas: match e.tipo {
            Tipo::Tabela => dados::primitivas_tabela(e),
            Tipo::Grafico => dados::primitivas_grafico(e),
            Tipo::Icone => crate::icones::primitivas(e),
            Tipo::Caminho => crate::booleanas::primitivas(e),
            Tipo::Midia => crate::midia::primitivas(e),
            tipo if crate::novas_formas::suporta(tipo) => crate::novas_formas::primitivas(e),
            _ => Vec::new(),
        },
        base: [e.x, e.y, e.largura, e.altura],
        divisas: divisas.0,
        divisas_linhas: divisas.1,
    }
}

/// O desenho pronto levado a outra escala: cada ponto `p` vira `origem + p × f` (posições, tamanhos,
/// letras, traços, sombras e as primitivas de tabela, gráfico e vetores). Os folhetos usam para pôr
/// slides inteiros, já desenhados no tamanho deles, numa célula da página.
pub fn escalar(el: &mut ElementoDesenhado, f: f32, origem: (f32, f32)) {
    let (ox, oy) = origem;
    let (px, py) = (|x: f32| ox + x * f, |y: f32| oy + y * f);
    let pt = |p: &mut [f32; 2]| *p = [px(p[0]), py(p[1])];
    (el.x, el.y, el.largura, el.altura) = (px(el.x), py(el.y), el.largura * f, el.altura * f);
    el.base = [px(el.base[0]), py(el.base[1]), el.base[2] * f, el.base[3] * f];
    el.espessura *= f;
    el.tamanho *= f;
    if let Some(sb) = el.sombra.as_mut() {
        (sb.dx, sb.dy, sb.desfoque) = (sb.dx * f, sb.dy * f, sb.desfoque * f);
    }
    for l in &mut el.linhas {
        (l.x, l.y, l.largura) = (px(l.x), py(l.y), l.largura * f);
        for g in &mut l.glifos {
            (g.x, g.y, g.tamanho, g.largura) = (px(g.x), py(g.y), g.tamanho * f, g.largura * f);
        }
    }
    el.divisas.iter_mut().for_each(|x| *x = px(*x));
    el.divisas_linhas.iter_mut().for_each(|y| *y = py(*y));
    for p in &mut el.primitivas {
        match p {
            Primitiva::Vetor { segmentos, espessura, .. } => {
                *espessura *= f;
                for sg in segmentos {
                    use crate::vetores::Segmento as S;
                    match sg {
                        S::M(a) | S::L(a) => pt(a),
                        S::Q(a, b) => { pt(a); pt(b); }
                        S::C(a, b, c) => { pt(a); pt(b); pt(c); }
                        S::Z => {}
                    }
                }
            }
            Primitiva::Ret { x, y, w, h, espessura, .. } => (*x, *y, *w, *h, *espessura) = (px(*x), py(*y), *w * f, *h * f, *espessura * f),
            Primitiva::Linha { x1, y1, x2, y2, espessura, .. } => (*x1, *y1, *x2, *y2, *espessura) = (px(*x1), py(*y1), px(*x2), py(*y2), *espessura * f),
            Primitiva::Setor { cx, cy, r, espessura, .. } => (*cx, *cy, *r, *espessura) = (px(*cx), py(*cy), *r * f, *espessura * f),
            Primitiva::Poli { pontos, espessura, .. } => {
                *espessura *= f;
                pontos.iter_mut().for_each(pt);
            }
            Primitiva::Poligono { pontos, .. } => pontos.iter_mut().for_each(pt),
            Primitiva::Caminho { contornos, espessura, .. } => {
                *espessura *= f;
                contornos.iter_mut().flatten().for_each(pt);
            }
            Primitiva::Texto { x, y, tamanho, .. } => (*x, *y, *tamanho) = (px(*x), py(*y), *tamanho * f),
        }
    }
}

/// O quadro do slide. `editor` mostra as dicas das caixas vazias (a apresentação não mostra).
pub fn quadro(slide: &Slide, tamanho: (f32, f32), versao: u64, dicas: &Dicas, editor: bool) -> Quadro {
    let fundo = &slide.fundo_config;
    let cor = if slide.fundo.is_empty() { "#ffffff" } else { &slide.fundo };
    let cor_fundo = if fundo.tipo != "solido" { "#ffffff".to_string() } else if fundo.opacidade < 1.0 { crate::configuracao_slide::cor_alpha(cor, fundo.opacidade) } else { cor.to_string() };
    let mut elementos: Vec<_> = crate::configuracao_slide::elementos_fundo(slide, tamanho).iter().map(|e| desenhar(e, dicas, false)).collect();
    let visiveis: Vec<&Elemento> = slide.elementos.iter().filter(|e| !e.oculto && !(slide.ocultar_mestre && e.papel == Papel::Fundo)).collect();
    let escalas = escalas_dos_textos(&visiveis, dicas, editor);
    elementos.extend(visiveis.iter().zip(escalas).map(|(e, f)| desenhar_com(e, dicas, editor, Some(f))));
    Quadro {
        versao,
        largura: tamanho.0,
        altura: tamanho.1,
        fundo: cor_fundo,
        elementos,
    }
}

fn quebrar_personalizado(e: &Elemento, texto: &str, primeira: f32, resto: f32) -> Vec<(String, bool)> {
    let mut linhas = Vec::new();
    let mut inicio = 0;
    let mut largura = 0.0;
    let mut espaco = None;
    let mut abre = true;
    for (i, c) in texto.char_indices() {
        if c == '\n' || c == QUEBRA_DE_LINHA {
            linhas.push((texto[inicio..i].to_string(), abre));
            inicio = i + c.len_utf8();
            largura = 0.0;
            espaco = None;
            abre = c == '\n';
            continue;
        }
        if c.is_whitespace() {
            espaco = Some(i);
        }
        let av = crate::texto_formato::avancar(e, i, c);
        let maximo = if abre { primeira } else { resto };
        // O espaçamento depois da última letra da linha não ocupa lugar (o desenho também o desconta).
        if largura + av - e.espacamento_letras > maximo && i > inicio {
            let corte = espaco.filter(|p| *p > inicio && *p < i).unwrap_or(i);
            linhas.push((texto[inicio..corte].to_string(), abre));
            abre = false;
            inicio = corte;
            while inicio < i && texto[inicio..].starts_with(' ') {
                inicio += 1;
            }
            largura = texto[inicio..i]
                .char_indices()
                .map(|(j, c)| crate::texto_formato::avancar(e, inicio + j, c))
                .sum();
            espaco = None;
        }
        largura += av;
    }
    linhas.push((texto[inicio..].to_string(), abre));
    linhas
}

#[cfg(test)]
mod testes {
    use super::*;

    fn caixa(papel: Papel, texto: &str) -> Elemento {
        let mut e = Elemento { papel, largura: 400.0, altura: 100.0, texto: texto.into(), ..Default::default() };
        e.estilo.tamanho = 32.0;
        e
    }

    /// Rótulo de uma linha numa caixa do layout mais baixa que a entrelinha: fica do tamanho dele (o "petro" saía a 70 %);
    /// texto de várias linhas que não cabe continua encolhendo.
    #[test]
    fn uma_linha_do_layout_nao_encolhe_pela_entrelinha() {
        let mut e = Elemento { tipo: Tipo::Texto, papel: crate::modelo::Papel::Corpo, largura: 500.0, altura: 14.0, texto: "GUIA DO TEMPLATE".into(), margem: Some([0.0; 4]), ..Elemento::default() };
        (e.estilo.tamanho, e.estilo.entrelinha) = (12.0, 1.56);
        assert_eq!(escala_do_texto(&e), 1.0);
        e.texto = "uma linha\noutra linha\nmais uma".into();
        assert!(escala_do_texto(&e) < 1.0);
        // Veio de um .pptx (o PowerPoint já decidiu o tamanho): não encolhe por cima.
        e.sem_encolher = true;
        assert_eq!(escala_do_texto(&e), 1.0);
    }

    /// O espaçamento entre letras depois da última letra não faz a linha quebrar ("INDICADORES DO CASO" no "j").
    #[test]
    fn espacamento_da_ultima_letra_nao_quebra_a_linha() {
        let mut e = Elemento { tipo: Tipo::Texto, largura: 1000.0, altura: 40.0, texto: "ABCDE".into(), margem: Some([0.0; 4]), espacamento_letras: 2.0, ..Elemento::default() };
        e.estilo.tamanho = 10.0;
        let justo: f32 = e.texto.char_indices().map(|(i, c)| crate::texto_formato::avancar(&e, i, c)).sum::<f32>() - 2.0;
        e.largura = justo + 0.5;
        assert_eq!(quebrar_caixa(&e, "ABCDE").linhas.len(), 1);
        e.largura = justo - 0.5;
        assert_eq!(quebrar_caixa(&e, "ABCDE").linhas.len(), 2);
    }

    /// Mudar o texto desliga a marca do .pptx: dali em diante a caixa encolhe como as outras.
    #[test]
    fn editar_o_texto_volta_a_encolher() {
        let mut s = crate::sessao::Sessao::default();
        let id = s.slide().elementos.iter().find(|e| e.papel.do_layout()).unwrap().id;
        s.slide_mut().elementos.iter_mut().find(|e| e.id == id).unwrap().sem_encolher = true;
        s.texto_definir(id, "Outro título").unwrap();
        assert!(!s.slide().elementos.iter().find(|e| e.id == id).unwrap().sem_encolher);
        // Também pelo Substituir (outro caminho que muda o texto).
        s.slide_mut().elementos.iter_mut().find(|e| e.id == id).unwrap().sem_encolher = true;
        s.busca_definir("Outro", Default::default());
        s.busca_substituir_tudo("Novo").unwrap();
        let e = s.slide().elementos.iter().find(|e| e.id == id).unwrap();
        assert!(e.texto.starts_with("Novo") && !e.sem_encolher, "{e:?}");
    }

    #[test]
    fn justificado_estica_ate_a_borda_menos_a_ultima_linha() {
        let mut e = caixa(Papel::Livre, "um dois três quatro cinco seis sete oito nove dez onze doze treze\nfim");
        e.estilo.tamanho = 18.0;
        e.estilo.alinhamento = Alinhamento::Justificado;
        let ls = linhas_de(&e, &e.texto.clone());
        assert!(ls.len() >= 3);
        let [m_esq, _, m_dir, _] = e.margens_do_texto();
        let coluna = e.largura - m_esq - m_dir;
        assert!(ls[0].glifos.len() > 1 && (ls[0].largura - coluna).abs() < 0.01, "1ª linha esticada");
        let ultimo = ls[0].glifos.last().unwrap();
        let fim = ultimo.x + medida::largura_na_fonte(&ultimo.texto, 18.0, false, false, &e.estilo.fonte);
        assert!((fim - (ls[0].x + coluna)).abs() < 0.1, "a última palavra encosta na borda");
        let ult_do_par = ls.len() - 2;
        assert!(ls[ult_do_par].glifos.is_empty() && ls[ls.len() - 1].glifos.is_empty(), "fecho do parágrafo e 'fim' ficam como estão");
    }

    #[test]
    fn recuo_deslocado_com_espacos_no_comeco_nao_repete_nem_perde_texto() {
        let texto = "    • ação ação ação ação ação ação ação ação ação ação ação ação ação ação fim";
        let mut e = caixa(Papel::Livre, texto);
        e.estilo.tamanho = 18.0;
        e.estilo.paragrafo = crate::modelo::Paragrafo { recuo: 36.0, primeira_linha: -36.0, ..Default::default() };
        let ls = linhas_de(&e, texto);
        let junto: Vec<&str> = ls.iter().flat_map(|l| l.texto.split_whitespace()).collect();
        assert_eq!(junto, texto.split_whitespace().collect::<Vec<_>>(), "{:?}", ls.iter().map(|l| &l.texto).collect::<Vec<_>>());
    }

    #[test]
    fn recuo_deslocado_e_espaco_entre_paragrafos() {
        let mut e = caixa(Papel::Livre, "um dois três quatro cinco seis sete oito nove dez onze\nfim");
        e.estilo.tamanho = 18.0;
        let sem = linhas_de(&e, &e.texto.clone());
        e.estilo.paragrafo = crate::modelo::Paragrafo { recuo: 36.0, primeira_linha: -36.0, antes: 6.0, depois: 4.0, ..Default::default() };
        let com = linhas_de(&e, &e.texto.clone());
        assert!(com.len() >= 3, "o 1º parágrafo quebra: {:?}", com.iter().map(|l| &l.texto).collect::<Vec<_>>());
        assert!((com[0].x - sem[0].x).abs() < 0.01, "a 1ª linha volta o recuo todo");
        assert!((com[1].x - sem[1].x - 36.0).abs() < 0.01, "a 2ª linha fica no recuo");
        let passo = com[1].y - com[0].y;
        let ultimo = com.len() - 1;
        assert!((com[ultimo].y - com[ultimo - 1].y - passo - 10.0).abs() < 0.01, "antes + depois entre os parágrafos");
        assert!(altura_para_caber(&Elemento { altura: 10.0, ..e.clone() }).unwrap() > passo * com.len() as f32 + 9.0);
    }

    #[test]
    fn texto_que_passa_da_caixa_do_layout_encolhe_ate_caber() {
        let curto = caixa(Papel::Corpo, "Pouco texto");
        assert_eq!(escala_do_texto(&curto), 1.0);
        let longo = caixa(Papel::Corpo, &"Uma frase comprida que passa da caixa. ".repeat(4));
        let f = escala_do_texto(&longo);
        assert!(f < 1.0 && f >= ENCOLHER_ATE, "{f}");
        let d = desenhar(&longo, &Dicas::default(), true);
        assert_eq!(d.tamanho, 32.0 * f);
        let ultima = d.linhas.last().unwrap();
        assert!(ultima.y <= longo.y + longo.altura, "a última linha fica dentro da caixa");
        // Forma de diagrama (num grupo) encolhe; a mesma forma solta, não.
        let forma = Elemento { tipo: Tipo::Retangulo, grupo: 3, ..caixa(Papel::Livre, &longo.texto) };
        assert!(escala_do_texto(&forma) < 1.0);
        assert!(desenhar(&forma, &Dicas::default(), true).tamanho < 32.0, "e o desenho usa a letra menor");
        // Espelhada, a forma com pouco texto não encolhe (a conta usa a caixa visível).
        let espelhada = Elemento { texto: "Pouco".into(), x: forma.x + forma.largura, largura: -forma.largura, ..forma.clone() };
        assert_eq!(escala_do_texto(&espelhada), 1.0);
        // No grupo, as formas com a mesma letra encolhem igual (a menor fração vale para todas).
        let curta = Elemento { id: 2, texto: "Ok".into(), ..forma.clone() };
        let slide = crate::modelo::Slide { elementos: vec![forma.clone(), curta], ..crate::sessao::Sessao::default().apresentacao().slides[0].clone() };
        let q = quadro(&slide, (960.0, 540.0), 1, &Dicas::default(), true);
        assert_eq!(q.elementos[0].tamanho, q.elementos[1].tamanho, "mesmo tamanho no grupo");
        assert!(q.elementos[1].tamanho < 32.0);
        // Uma palavra mais larga que a forma de diagrama encolhe até caber inteira na linha.
        let estreita = Elemento { texto: "Preparar".into(), largura: 80.0, altura: 200.0, ..forma.clone() };
        let f = escala_do_texto(&estreita);
        let livre = 80.0 - estreita.margens_do_texto()[0] - estreita.margens_do_texto()[2];
        assert!(f < 1.0 && medida::largura_na_fonte("Preparar", 32.0 * f, false, false, "") <= livre + 0.5, "{f}");
        assert_eq!(escala_do_texto(&Elemento { grupo: 0, ..forma }), 1.0);
        let livre = caixa(Papel::Livre, &longo.texto);
        assert_eq!(escala_do_texto(&livre), 1.0, "caixa livre não encolhe");
        let h = altura_para_caber(&livre).expect("caixa livre cresce");
        assert!(h > livre.altura);
        assert_eq!(altura_para_caber(&Elemento { altura: h, ..livre }), None, "com a altura nova, cabe");
        assert_eq!(altura_para_caber(&curto), None);
    }
}
