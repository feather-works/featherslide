//! As abas da faixa depois de "Página inicial": Inserir, Design, Transições, Animações,
//! Apresentação e Exibir. O que o motor decide (temas, efeitos, ordem das animações) vem
//! pronto no `Contexto`; aqui só se desenha e se manda a mensagem.

use crate::localidade::{texto, tr};
use featherslide_core::booleanas::OperacaoBooleana;
use featherslide_core::modelo::{Animacao, Direcao, InicioAnimacao, Proporcao, Tipo, TipoAnimacao, TipoTransicao, Transicao};
use featherslide_core::temas::TEMAS;
use pelicano::{button, column, container, pick_list, row, text, Space};
use pelicano::{Align, Background, Border, Color, Element, Length, Status, Style, Theme};

use crate::encaixe::{g, Grupo};
use crate::faixa::FaixaMensagem;
use crate::icones::*;
use crate::tema::*;

type Msg = FaixaMensagem;

/// O que as abas precisam saber do documento e da interface.
pub struct Contexto {
    /// Só este grupo da aba, para abrir o que foi recolhido por falta de largura.
    pub so_grupo: Option<usize>,
    /// Janela estreita: a barra de abas larga o F12 e o nome "Início" para Ajuda e Configurações caberem.
    pub estreita: bool,
    pub tem_selecao: bool,
    /// O tipo do primeiro elemento selecionado (`tabela`, `grafico`…); vazio se não há.
    pub tipo_sel: String,
    pub tema: String,
    pub proporcao: Proporcao,
    pub fundo: String,
    pub transicao: Transicao,
    pub animacao: Option<Animacao>,
    pub slide_oculto: bool,
    pub repetir: bool,
    pub mostrar_painel: bool,
    pub mostrar_notas: bool,
    pub grade: bool,
    pub guias: bool,
    pub regua: bool,
    pub ortografia_automatica: bool,
    pub gramatica_automatica: bool,
    pub classificacao: bool,
    /// O editor está no slide mestre.
    pub no_mestre: bool,
    pub zoom: f32,
    /// A ponta escolhida para arredondar (`None` = todas).
    pub canto: Option<usize>,
    pub carrossel_temas: usize,
    /// Quantos elementos estão selecionados (alinhar pede 2, distribuir pede 3).
    pub n_selecao: usize,
    pub painel_selecao: bool,
    /// Alinhar ao slide (padrão) ou à seleção (entre si).
    pub alinhar_ao_slide: bool,
    /// Onde o texto fica na caixa selecionada: `topo`, `meio` ou `base` (vazio sem seleção).
    pub vertical: String,
    /// Alinhamento horizontal exibido como seleção na Ribbon compartilhada.
    pub alinhamento: String,
    /// Se o modo interativo de enquadramento da foto no palco está ativo.
    pub modo_recorte: bool,
    /// Parâmetros de remoção do fundo da imagem selecionada.
    pub fundo_removido: f32,
    pub fundo_cor: String,
    pub pegando_cor: bool,
    pub fundo_suave: f32,
    /// 0 = cor para alfa, 1 = só o fundo ligado à borda.
    pub fundo_modo: u8,
    /// Refino da borda (filtro guiado) ligado.
    pub fundo_refino: bool,
    /// Ajuste (px, + expande, − contrai) e suavização (px) da borda.
    pub fundo_borda: f32,
    pub fundo_pena: f32,
    /// Configuração completa da imagem selecionada, para controles compactos da faixa.
    pub visual_imagem: featherslide_core::imagem::VisualImagem,
    pub margens_imagem: [f32; 4],
    pub imagem_sombra: bool,
    pub imagem_ajuste_selecionado: &'static str,
    pub imagem_efeito_selecionado: &'static str,
    pub imagem_borda_selecionada: &'static str,
    pub imagem_fundo_detalhes: bool,
    pub imagem_alt_expandido: bool,
    pub imagem_alt_texto: String,
    pub imagem_opacidade_texto: String,
    /// Marcando o watershed (`Some(true)` = manter, `Some(false)` = remover) e quantas marcas há.
    pub marcando: Option<bool>,
    pub marcas: (usize, usize),
    /// Cores (`#rrggbb`, vazia = sem) e espessura do contorno do elemento selecionado.
    pub preenchimento: String,
    pub contorno: String,
    pub espessura: f32,
    /// As opções de estilo da tabela selecionada (linhas alternadas, primeira coluna, totais).
    pub tabela_opcoes: [bool; 3],
    pub indice_texto: i8,
    pub sublinhado_duplo: bool,
    pub tachado_duplo: bool,
    pub menu_fonte: Option<crate::menu_fonte::MenuFonte>,
    pub wordart_texto: String,
    pub wordart_modo: featherslide_core::wordart::Transformacao,
    pub wordart_intensidade: f32,
    pub wordart_sombra: bool,
    pub fonte: String,
    pub tamanho_fonte: f32,
    pub cor_texto: String,
}

/// A aba contextual de formato existe para imagem e para as formas desenhadas.
pub fn tem_aba_formato(tipo: &str) -> bool {
    matches!(tipo, "imagem" | "icone" | "caminho" | "wordart" | "retangulo" | "retangulo_arredondado" | "elipse" | "triangulo" | "seta" | "linha" | "setor")
        || featherslide_core::formas::ADICIONAIS.iter().any(|(t, _)| t.nome() == tipo)
}


/// Um grupo de cor: um botão só, com a cor atual, que abre o seletor completo (quadrado de
/// saturação/brilho, matiz, transparência, conta-gotas e campos R, G, B, A e hex).
fn grupo_cor<'a>(titulo: &'static str, atual: &str, alvo: crate::faixa::AlvoCor, rotulo_grupo: &'static str) -> Element<'a, Msg> {
    use crate::faixa::AlvoCor;
    let nome_marca = match alvo {
        AlvoCor::Preenchimento => "cor_preenchimento",
        AlvoCor::Contorno => "cor_contorno",
        AlvoCor::Texto => "cor_texto",
        AlvoCor::Realce => "cor_realce",
        AlvoCor::Fundo => "cor_fundo_imagem",
    };
    let tem_cor = !atual.is_empty();
    let botao = crate::medido::marcar(
        nome_marca,
        dica(
            feather_ui::formatacao::botao_cor(
                tr("Cor"), atual, Some(Msg::AbrirSeletorCor(alvo)), false,
            ),
            tr("Escolher a cor: matiz, transparência e valores R, G, B, A e hex"),
        ),
    );
    grupo(
        column![
            text(titulo).size(11).no_wrap().color(COR_TEXTO_MUTED()),
            botao,
            text(if tem_cor { atual.to_string() } else { tr("sem cor").to_string() }).size(10).no_wrap().color(COR_TEXTO_MUTED()),
        ]
        .spacing(4)
        .align(Align::Center)
        .into(),
        rotulo_grupo,
    )
}

/// O grupo do contorno: cor e espessura.
fn grupo_contorno_formato<'a>(c: &Contexto) -> Element<'a, Msg> {
    let cor = grupo_cor(tr("Contorno"), &c.contorno, crate::faixa::AlvoCor::Contorno, tr("Contorno"));
    let espessura = grupo(
        column![
            text(crate::localidade::trf("Espessura: {} pt", &[&((c.espessura * 10.0).round() / 10.0)])).size(10).no_wrap().color(COR_TEXTO_MUTED()),
            row![
                dica(pequeno(icone_menos(12.0, "#5f6368"), "", Some(Msg::EspessuraContorno((c.espessura - 0.5).max(0.0))), false), tr("Contorno mais fino")),
                dica(pequeno(icone_mais(12.0, "#5f6368"), "", Some(Msg::EspessuraContorno((c.espessura + 0.5).min(50.0))), false), tr("Contorno mais grosso")),
            ]
            .spacing(2),
        ]
        .spacing(4)
        .into(),
        tr("Espessura"),
    );
    row![cor, espessura].spacing(4).align(Align::Center).into()
}

// ------------------------------------------------------------------ peças

/// Um grupo da faixa: os itens em cima, o rótulo embaixo, uma linha fina à direita.
pub fn grupo<'a>(itens: Element<'a, Msg>, rotulo: &'static str) -> Element<'a, Msg> {
    feather_ui::componentes::grupo_faixa(itens, crate::localidade::tr_se_houver(rotulo))
}

fn dica<'a>(conteudo: impl Into<Element<'a, Msg>>, texto: &str) -> Element<'a, Msg> {
    feather_ui::formatacao::dica(conteudo, crate::localidade::tr_se_houver(texto))
}

fn grande<'a>(icone: pelicano::SvgView, rotulo: &str, msg: Option<Msg>, ativo: bool) -> Element<'a, Msg> {
    feather_ui::componentes::botao_grande(icone, crate::localidade::tr_se_houver(rotulo), msg, ativo)
}

/// Como `grande`, com a setinha de menu ao lado do rótulo (desenhada: o caractere ▾ não existe na fonte).
fn grande_menu<'a>(icone: pelicano::SvgView, rotulo: &str, msg: Option<Msg>, ativo: bool) -> Element<'a, Msg> {
    button(column![icone, row![text(crate::localidade::tr_se_houver(rotulo).to_string()).size(11).no_wrap(), icone_seta_baixo(9.0, "#5f6368")].spacing(3).align(Align::Center)].align(Align::Center).spacing(3))
        .padding([4, 8])
        .style(estilo_botao_grande(ativo))
        .on_press_maybe(msg)
        .into()
}

fn pequeno<'a>(icone: pelicano::SvgView, rotulo: &str, msg: Option<Msg>, ativo: bool) -> Element<'a, Msg> {
    feather_ui::componentes::botao_pequeno(icone, crate::localidade::tr_se_houver(rotulo), msg, ativo)
}

/// Um comando que ainda não existe: aparece apagado, com a dica do que fará.
fn em_breve_pequeno<'a>(icone: pelicano::SvgView, rotulo: &str, o_que: &str) -> Element<'a, Msg> {
    dica(pequeno(icone, rotulo, None, false), &crate::localidade::trf("Em breve: {}", &[&tr(o_que)]))
}

/// Um menu suspenso com cara de botão da faixa e um ícone em cima.
pub fn menu_com_icone<'a>(
    icone: pelicano::SvgView,
    rotulo: &'static str,
    opcoes: &'static [&'static str],
    ao_escolher: impl Fn(&'static str) -> Msg + 'a,
    largura: f32,
    ativo: bool,
) -> Element<'a, Msg> {
    column![
        icone,
        pick_list(crate::localidade::lista(opcoes), None::<&'static str>, move |v| ao_escolher(crate::localidade::de_volta(opcoes, v)))
            .placeholder(crate::localidade::tr_se_houver(rotulo))
            .size(11)
            .padding([2, 6])
            .width(Length::Fixed(largura))
            .handle_color(COR_AZUL_ACENTO())
            .style(move |t, s| {
                let mut e = estilo_menu_da_faixa(t, s);
                if ativo {
                    e.text_color = Some(COR_AZUL_ACENTO());
                }
                e
            }),
    ]
    .align(Align::Center)
    .spacing(3)
    .into()
}

/// Um menu suspenso comum (com o valor atual).
fn menu<'a>(
    atual: &'static str,
    opcoes: &'static [&'static str],
    ao_escolher: impl Fn(&'static str) -> Msg + 'a,
    largura: f32,
    ligado: bool,
) -> Element<'a, Msg> {
    let seletor = pick_list(crate::localidade::lista(opcoes), Some(tr(atual)), move |v| ao_escolher(crate::localidade::de_volta(opcoes, v))).size(11).padding([3, 8]).width(Length::Fixed(largura));
    if ligado {
        seletor.into()
    } else {
        seletor.handle_color(COR_AZUL_ACENTO()).style(|t, _| Style { text_color: Some(Color { a: 0.4, ..COR_TEXTO() }), ..estilo_menu_da_faixa(t, Status::Idle) }).into()
    }
}

/// O campo das listas suspensas da faixa (o `estilo_menu_da_faixa` do feather-ui Iced):
/// painel com borda, azul claro com o mouse em cima ou aberto.
pub(crate) fn estilo_menu_da_faixa(_: &Theme, status: Status) -> Style {
    let sobre = matches!(status, Status::Hovered | Status::Pressed);
    let fundo = if sobre { COR_AZUL_FUNDO() } else { COR_PAINEL() };
    Style::default().background(fundo).border(Border::rounded(5.0).color(if sobre { COR_FOCO(COR_AZUL_FUNDO()) } else { COR_BORDA() }, 1.0))
}

/// Um ajuste com `−` e `+` e o valor no meio.
fn passo<'a>(rotulo: &str, valor: String, menos: Msg, mais: Msg, ligado: bool) -> Element<'a, Msg> {
    // O rótulo chega traduzido; o ícone é escolhido pelo texto em português.
    let icone = match rotulo {
        r if r == tr("Duração") => Some(icone_relogio(12.0, "#5f6368")),
        r if r == tr("Avançar após") => Some(icone_avancar_auto(12.0, "#5f6368")),
        r if r == tr("Atraso") => Some(icone_ampulheta(12.0, "#5f6368")),
        _ => None,
    };
    let botao = |t: &str, m: Msg| {
        let conteudo: Element<'a, Msg> = if t == "−" { icone_menos(13.0, "#5f6368").into() } else { icone_mais(13.0, "#5f6368").into() };
        button(container(conteudo).padding([2, 0])).padding([0, 8]).style(estilo_botao_pequeno(false)).on_press_maybe(ligado.then_some(m))
    };
    column![
        match icone {
            Some(i) => Element::from(row![i, text(crate::localidade::tr_se_houver(rotulo).to_string()).size(10.5).color(COR_TEXTO_MUTED())].spacing(4).align(Align::Center)),
            None => text(crate::localidade::tr_se_houver(rotulo).to_string()).size(10.5).color(COR_TEXTO_MUTED()).into(),
        },
        row![
            botao("−", menos),
            container(text(valor).size(12)).width(Length::Fixed(58.0)).align_x(Align::Center),
            botao("+", mais),
        ]
        .align(Align::Center)
    ]
    .spacing(2)
    .into()
}

fn cor(hex: &str) -> Color {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    Color::rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn segundos(v: f32) -> String {
    format!("{v:.2} s").replace('.', ",")
}

fn direcao_de(nome: &str) -> Direcao {
    Direcao::TODOS.into_iter().find(|d| d.nome() == nome).unwrap_or_default()
}

const DIRECOES: [&str; 4] = ["Da esquerda", "Da direita", "De cima", "De baixo"];
const INICIOS: [&str; 3] = ["Ao clicar", "Com a anterior", "Após a anterior"];

// ------------------------------------------------------------------ Inserir

const TABELAS: [&str; 8] = ["2 × 2", "3 × 3", "4 × 4", "5 × 3", "6 × 4", "8 × 5", "10 × 6", "12 × 8"];
const EQUACOES: [&str; 8] = ["E = mc²", "a² + b² = c²", "x = (−b ± √(b² − 4ac)) / 2a", "∑ xᵢ / n", "∫ f(x) dx", "F = m · a", "A = π · r²", "e^(iπ) + 1 = 0"];

pub fn inserir<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let tabelas = grupo(
        menu_com_icone(icone_tabela(22.0, "#1a73e8"), tr("Tabela"), &TABELAS, |t| {
            let mut p = t.split(" × ").filter_map(|n| n.parse::<usize>().ok());
            Msg::InserirTabela(p.next().unwrap_or(3), p.next().unwrap_or(3))
        }, 80.0, false),
        tr("Tabelas"),
    );
    let imagens = {
        let mut linha = row![
            grande(icone_imagem(22.0, "#1a73e8"), tr("Imagem…"), Some(Msg::InserirImagem), false),
        ];
        if c.tipo_sel == "imagem" {
            linha = linha.push(grupo_recorte_imagem(c));
        }
        linha = linha.push(column![
            pequeno(icone_sorriso(13.0, "#5f6368"), tr("Ícones"), Some(Msg::AbrirFiguras(crate::galeria_figuras::Figuras::Icones)), false),
            pequeno(icone_formas(13.0, "#5f6368"), tr("SVG…"), Some(Msg::InserirSvg), false),
            dica(pequeno(icone_video(13.0, "#5f6368"), tr("Vídeo"), Some(Msg::InserirMidia(false)), false), tr("Um vídeo do computador dentro da apresentação; na apresentação, clique nele para tocar.")),
        ].spacing(2));
        linha = linha.push(column![
            pequeno(icone_duplicar(13.0, "#5f6368"), tr("Converter SVG"), (c.tipo_sel == "caminho").then_some(Msg::ConverterSvg), false),
            pequeno(icone_salvar(13.0, "#5f6368"), tr("Exportar SVG…"), (c.tipo_sel == "caminho" || c.tipo_sel == "icone").then_some(Msg::ExportarSvg), false),
            dica(pequeno(icone_audio(13.0, "#5f6368"), tr("Áudio"), Some(Msg::InserirMidia(true)), false), tr("Um som ou narração dentro da apresentação; na apresentação, clique nele para tocar.")),
        ].spacing(2));
        grupo(
            linha.spacing(6).align(Align::Center).into(),
            tr("Mídia"),
        )
    };
    let ilustracoes = grupo(
        row![
            crate::medido::marcar("formas", grande_menu(icone_formas(22.0, "#1a73e8"), tr("Formas"), Some(Msg::AbrirFiguras(crate::galeria_figuras::Figuras::Formas)), false)),
            crate::medido::marcar("grafico", grande_menu(icone_grafico(22.0, "#1a73e8"), tr("Gráfico"), Some(Msg::AbrirFiguras(crate::galeria_figuras::Figuras::Graficos)), false)),
            crate::medido::marcar("diagramas", grande_menu(icone_organizar(22.0, "#1a73e8"), tr("Diagramas"), Some(Msg::AbrirFiguras(crate::galeria_figuras::Figuras::Diagramas)), false)),
            column![
                dica(pequeno(feather_ui::icones::icone("sitemap", 13.0), tr("Fluxograma"), Some(Msg::Fluxograma), false), tr("Põe um fluxograma no slide. Selecione um passo e clique no + embaixo (próximo passo) ou ao lado (decisão); o texto se escreve na própria forma. Com uma caixa de texto selecionada, cada linha dela vira um passo.")),
                pequeno(icone_organizar(13.0, "#5f6368"), texto("diagrama_editar"), c.tem_selecao.then_some(Msg::DiagramaEditar), false),
            ].spacing(2),
        ]
        .spacing(6)
        .align(Align::Center)
        .into(),
        tr("Ilustrações"),
    );
    let passo = |rotulo: &'static str, menos: Msg, mais: Msg, ligado: bool| -> Element<'a, Msg> {
        let ic = if rotulo == tr("Girar") { icone_girar(13.0, "#5f6368") } else { icone_angulo(13.0, "#5f6368") };
        row![
            ic,
            text(rotulo).size(11).width(Length::Fixed(48.0)),
            button(row![icone_menos(11.0, "#5f6368"), text("15°").size(11)].spacing(2).align(Align::Center)).padding([2, 6]).style(estilo_botao_pequeno(false)).on_press_maybe(ligado.then_some(menos)),
            button(text("+15°").size(11)).padding([2, 6]).style(estilo_botao_pequeno(false)).on_press_maybe(ligado.then_some(mais)),
        ]
        .spacing(4)
        .align(Align::Center)
        .into()
    };
    let setor = c.tipo_sel == "setor";
    let girar = grupo(
        column![
            passo(tr("Girar"), Msg::GirarSelecao(-15.0), Msg::GirarSelecao(15.0), c.tem_selecao),
            passo(tr("Início"), Msg::AnguloSetor { fim: false, delta: -15.0 }, Msg::AnguloSetor { fim: false, delta: 15.0 }, setor),
            passo(tr("Fim"), Msg::AnguloSetor { fim: true, delta: -15.0 }, Msg::AnguloSetor { fim: true, delta: 15.0 }, setor),
        ]
        .spacing(2)
        .into(),
        tr("Girar e ângulos"),
    );
    let forma_com_pontas = matches!(c.tipo_sel.as_str(), "retangulo" | "retangulo_arredondado" | "triangulo" | "seta");
    let pontas: &[&str] = match c.tipo_sel.as_str() {
        "retangulo" | "retangulo_arredondado" => &["↖", "↗", "↘", "↙"],
        "triangulo" => &["▲", "◢", "◣"],
        _ => &[],
    };
    let chip = |icone: usize, rotulo: &str, ativo: bool, msg: Msg| -> Element<'a, Msg> {
        let b = button(icone_ponta(icone, 14.0, "#5f6368")).padding([3, 6]).style(estilo_botao_pequeno(ativo)).on_press_maybe(forma_com_pontas.then_some(msg));
        dica(b, rotulo)
    };
    let mut chips = row![chip(0, tr("Todas as pontas"), c.canto.is_none(), Msg::CantoSel(None))].spacing(3);
    let nomes: &[&str] = match c.tipo_sel.as_str() {
        "triangulo" => &[tr("Ponta de cima"), tr("Ponta direita"), tr("Ponta esquerda")],
        _ => &[tr("Canto superior esquerdo"), tr("Canto superior direito"), tr("Canto inferior direito"), tr("Canto inferior esquerdo")],
    };
    for (i, _) in pontas.iter().enumerate() {
        let icone = if c.tipo_sel == "triangulo" { 5 + i } else { 1 + i };
        chips = chips.push(chip(icone, nomes[i], c.canto == Some(i), Msg::CantoSel(Some(i))));
    }
    let cantos = grupo(
        column![
            chips,
            row![
                icone_arredondar(13.0, "#5f6368"),
                text(tr("Arredondar")).size(11).width(Length::Fixed(62.0)),
                button(icone_menos(13.0, "#5f6368")).padding([4, 9]).style(estilo_botao_pequeno(false)).on_press_maybe(forma_com_pontas.then_some(Msg::Arredondar(-0.08))),
                button(icone_mais(13.0, "#5f6368")).padding([4, 9]).style(estilo_botao_pequeno(false)).on_press_maybe(forma_com_pontas.then_some(Msg::Arredondar(0.08))),
            ]
            .spacing(4)
            .align(Align::Center),
        ]
        .spacing(4)
        .into(),
        tr("Pontas"),
    );
    let texto = grupo(
        row![
            grande(icone_caixa_texto(22.0, "#1a73e8"), tr("Caixa de texto"), Some(Msg::Inserir(Tipo::Texto)), false),
            column![
                pequeno(icone_wordart(13.0, "#5f6368"), tr("WordArt"), Some(Msg::InserirWordArt), false),
                pequeno(icone_calendario(13.0, "#5f6368"), tr("Data e hora"), Some(Msg::InserirDataHora), false),
                pequeno(icone_numero(13.0, "#5f6368"), tr("Nº do slide"), Some(Msg::InserirNumeroSlide), false),
            ]
            .spacing(2),
        ]
        .spacing(6)
        .align(Align::Center)
        .into(),
        tr("Texto"),
    );
    let simbolos = grupo(
        row![
            menu_com_icone(icone_equacao(22.0, "#1a73e8"), tr("Equação"), &EQUACOES, |e| Msg::InserirEquacao(e.to_string()), 84.0, false),
            crate::medido::marcar("simbolo", grande_menu(icone_simbolo(22.0, "#1a73e8"), tr("Símbolo"), Some(Msg::AbrirSimbolos), false)),
        ]
        .spacing(6)
        .align(Align::Center)
        .into(),
        tr("Símbolos"),
    );
    let links = grupo(
        column![
            pequeno(icone_link(13.0, "#5f6368"), tr("Link"), Some(Msg::LinkAbrir), false),
            pequeno(icone_comentario(13.0, "#5f6368"), tr("Comentário"), Some(Msg::ComentarioAbrir), false),
        ]
        .spacing(2)
        .into(),
        tr("Links"),
    );

    let mut abas = vec![
        g(tabelas, icone_tabela(22.0, "#1a73e8"), tr("Tabelas")),
        g(imagens, icone_imagem(22.0, "#1a73e8"), tr("Mídia")),
        g(ilustracoes, icone_formas(22.0, "#1a73e8"), tr("Ilustrações")),
        g(girar, icone_girar(22.0, "#1a73e8"), tr("Girar e ângulos")),
        g(cantos, icone_arredondar(22.0, "#1a73e8"), tr("Pontas")),
        g(texto, icone_caixa_texto(22.0, "#1a73e8"), tr("Texto")),
        g(simbolos, icone_simbolo(22.0, "#1a73e8"), tr("Símbolos")),
        g(links, icone_link(22.0, "#1a73e8"), tr("Links")),
    ];
    let selecionado = |inteiro, icone, nome| Grupo { do_selecionado: true, ..g(inteiro, icone, nome) };
    match c.tipo_sel.as_str() {
        "tabela" => {
            abas.push(selecionado(grupo(
                row![
                    column![
                        pequeno(icone_linha_mais(13.0, "#5f6368"), tr("Linha"), Some(Msg::TabelaEstrutura("linha+")), false),
                        pequeno(icone_linha_menos(13.0, "#5f6368"), tr("Linha"), Some(Msg::TabelaEstrutura("linha-")), false),
                    ]
                    .spacing(2),
                    column![
                        pequeno(icone_coluna_mais(13.0, "#5f6368"), tr("Coluna"), Some(Msg::TabelaEstrutura("coluna+")), false),
                        pequeno(icone_coluna_menos(13.0, "#5f6368"), tr("Coluna"), Some(Msg::TabelaEstrutura("coluna-")), false),
                    ]
                    .spacing(2),
                    column![
                        dica(
                            pequeno(feather_ui::icones::icone("arrows-horizontal", 13.0), tr("Distribuir"), Some(Msg::TabelaEstrutura("distribuir")), false),
                            tr("Todas as colunas com a mesma largura e todas as linhas com a mesma altura"),
                        ),
                        dica(
                            pequeno(feather_ui::icones::icone("mesclar_celulas", 13.0), tr("Mesclar"), Some(Msg::TabelaEstrutura("mesclar")), false),
                            tr("Junta numa só as células marcadas: dois cliques numa célula e Shift+clique (ou Shift+setas) até a outra ponta"),
                        ),
                        dica(
                            pequeno(feather_ui::icones::icone("desmesclar_celulas", 13.0), tr("Dividir"), Some(Msg::TabelaEstrutura("dividir")), false),
                            tr("Separa de novo as células da mesclagem em edição"),
                        ),
                    ]
                    .spacing(2),
                ]
                .spacing(8)
                .into(),
                tr("Tabela selecionada"),
            ), icone_tabela(22.0, "#1a73e8"), tr("Tabela selecionada")));
            abas.push(selecionado(grupo(
                column![
                    text(crate::localidade::trf("Bordas: {} pt", &[&(format!("{:.1}", c.espessura))])).size(11),
                    row![
                        dica(pequeno(icone_menos(12.0, "#5f6368"), "", Some(Msg::EspessuraContorno((c.espessura - 0.5).max(0.0))), false), tr("Diminuir a espessura das bordas da tabela; zero oculta as bordas")),
                        dica(pequeno(icone_mais(12.0, "#5f6368"), "", Some(Msg::EspessuraContorno((c.espessura + 0.5).min(50.0))), false), tr("Aumentar a espessura das bordas da tabela")),
                    ].spacing(4),
                ].spacing(4).into(),
                tr("Bordas da tabela"),
            ), icone_grade(22.0, "#1a73e8"), tr("Bordas da tabela")));
            // Estilos prontos: a cor do cabeçalho (as linhas alternadas seguem a mesma cor, mais clara).
            let estilo = |cor: &'static str, nome: &'static str| -> Element<'a, Msg> {
                let hex = u32::from_str_radix(if cor.is_empty() { "e8f0fe" } else { &cor[1..] }, 16).unwrap_or(0xffffff);
                let fundo = Color::rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
                let quadrado = container(Space::new(Length::Fixed(18.0), Length::Fixed(14.0))).style(move |_: &Theme| Style {
                    background: Some(Background::Color(fundo)),
                    border: Border { color: COR_BORDA(), width: 1.0, radius: [2.0; 4] },
                    ..Default::default()
                });
                dica(button(quadrado).padding(2).style(estilo_botao_pequeno(c.preenchimento == cor)).on_press(Msg::Preenchimento(cor.into())), nome)
            };
            let [faixas, primeira, totais] = c.tabela_opcoes;
            abas.push(selecionado(grupo(
                column![
                    row![
                        estilo("", tr("Azul claro (o padrão)")),
                        estilo("#1a73e8", tr("Azul")),
                        estilo("#34a853", tr("Verde")),
                        estilo("#f29900", tr("Laranja")),
                        estilo("#d93025", tr("Vermelho")),
                        estilo("#8e24aa", tr("Roxo")),
                        estilo("#3c4043", tr("Grafite")),
                    ]
                    .spacing(2),
                    row![
                        pequeno(icone_grade(12.0, "#5f6368"), tr("Alternadas"), Some(Msg::TabelaOpcoes([!faixas, primeira, totais])), faixas),
                        pequeno(icone_negrito(12.0, "#5f6368"), tr("1ª coluna"), Some(Msg::TabelaOpcoes([faixas, !primeira, totais])), primeira),
                        pequeno(icone_lista_num(12.0, "#5f6368"), tr("Totais"), Some(Msg::TabelaOpcoes([faixas, primeira, !totais])), totais),
                    ]
                    .spacing(2),
                ]
                .spacing(4)
                .into(),
                tr("Estilo da tabela"),
            ), icone_paleta(22.0, "#1a73e8"), tr("Estilo da tabela")));
        }
        "grafico" => abas.push(selecionado(grupo(
            column![
                grande(icone_dados(22.0, "#1a73e8"), tr("Editar dados…"), Some(Msg::EditarDadosGrafico), false),
                pequeno(icone_salvar(13.0, "#5f6368"), tr("Exportar gráfico SVG…"), Some(Msg::ExportarGraficoSvg), false),
            ].spacing(4).into(),
            tr("Gráfico selecionado"),
        ), icone_grafico(22.0, "#1a73e8"), tr("Gráfico selecionado"))),
        _ => {}
    }
    abas
}

// ------------------------------------------------------------------ Organizar

pub fn organizar<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    // O grupo Alinhar do FeatherPDF: ícones do feather-ui, e "Ao slide" / "À seleção" no lugar
    // de dois grupos repetidos.
    let ao_slide = c.alinhar_ao_slide;
    let botao = |icone: &str, rotulo: &str, msg: Msg, minimo: usize| {
        dica(button(feather_ui::icones::icone(icone, 18.0)).padding([2, 4]).style(estilo_botao_pequeno(false))
            .on_press_maybe((c.n_selecao >= minimo).then_some(msg)), rotulo)
    };
    let alinhar = |icone: &str, rotulo: &str, como: &'static str| {
        if ao_slide { botao(icone, rotulo, Msg::AlinharNoSlide(como), 1) } else { botao(icone, rotulo, Msg::AlinharEntreSi(como), 2) }
    };
    let modo = |icone: &str, rotulo: &str, sim: bool| {
        button(row![feather_ui::icones::icone(icone, 13.0), text(rotulo.to_string()).size(11).no_wrap()].spacing(4).align(Align::Center))
            .padding([1, 6]).style(estilo_botao_pequeno(ao_slide == sim)).on_press(Msg::AlinharAoSlide(sim))
    };
    let alinhar = grupo(
        column![
            row![
                alinhar("alinhar_esquerda", tr("Alinhar à esquerda"), "esquerda"),
                alinhar("alinhar_centro", tr("Centralizar na horizontal"), "centro"),
                alinhar("alinhar_direita", tr("Alinhar à direita"), "direita"),
                botao("arrows-horizontal", tr("Distribuir na horizontal (3 ou mais)"), Msg::Distribuir("h"), 3),
                botao("arrow-autofit-width", tr("Mesma largura (a do primeiro selecionado)"), Msg::IgualarTamanho("largura"), 2),
            ].spacing(2),
            row![
                alinhar("alinhar_topo", tr("Alinhar ao topo"), "topo"),
                alinhar("alinhar_meio", tr("Centralizar na vertical"), "meio"),
                alinhar("alinhar_base", tr("Alinhar à base"), "base"),
                botao("arrows-vertical", tr("Distribuir na vertical (3 ou mais)"), Msg::Distribuir("v"), 3),
                botao("arrow-autofit-height", tr("Mesma altura (a do primeiro selecionado)"), Msg::IgualarTamanho("altura"), 2),
            ].spacing(2),
            row![
                modo("file", tr("Ao slide"), true),
                modo("pointer", tr("À seleção"), false),
            ].spacing(2),
        ]
        .spacing(2)
        .into(),
        tr("Alinhar"),
    );
    let agrupar = grupo(
        column![
            dica(button(icone_agrupar(18.0, "#5f6368")).padding([4, 8]).style(estilo_botao_pequeno(false)).on_press_maybe((c.n_selecao >= 2).then_some(Msg::Agrupar)), tr("Agrupar duas ou mais formas selecionadas")),
            dica(button(icone_desagrupar(18.0, "#5f6368")).padding([4, 8]).style(estilo_botao_pequeno(false)).on_press_maybe((c.n_selecao >= 1).then_some(Msg::Desagrupar)), tr("Desagrupar formas")),
        ]
        .spacing(4)
        .into(),
        tr("Agrupar"),
    );
    let espelhar = grupo(
        column![
            pequeno(icone_girar(14.0, "#5f6368"), tr("Espelhar na horizontal"), c.tem_selecao.then_some(Msg::Espelhar(true)), false),
            pequeno(icone_seta_cima(14.0, "#5f6368"), tr("Espelhar na vertical"), c.tem_selecao.then_some(Msg::Espelhar(false)), false),
        ]
        .spacing(4)
        .into(),
        tr("Espelhar"),
    );
    let painel = grupo(
        grande(icone_painel(22.0, "#1a73e8"), tr("Painel de seleção"), Some(Msg::PainelSelecao), c.painel_selecao),
        tr("Itens do slide"),
    );
    vec![
        g(alinhar, icone_alinhar_esq(22.0, "#1a73e8"), tr("Alinhar")),
        g(agrupar, icone_agrupar(22.0, "#1a73e8"), tr("Agrupar")),
        g(espelhar, icone_girar(22.0, "#1a73e8"), tr("Espelhar")),
        g(painel, icone_painel(22.0, "#1a73e8"), tr("Itens do slide")),
    ]
}

/// Operações sobre as formas selecionadas, na aba contextual de formato.
fn grupo_mesclar_formas<'a>(c: &Contexto) -> Element<'a, Msg> {
    // FTS-0363–0367: comandos calculados integralmente no motor Rust.
    grupo(
        column![
            row![
                dica(button(icone_mesclar_formas(OperacaoBooleana::Uniao, 19.0, "#5f6368")).padding([5, 8]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((c.n_selecao >= 2).then_some(Msg::MesclarFormas(OperacaoBooleana::Uniao))),
                    tr("União — junta as áreas das formas selecionadas")),
                dica(button(icone_mesclar_formas(OperacaoBooleana::Intersecao, 19.0, "#5f6368")).padding([5, 8]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((c.n_selecao >= 2).then_some(Msg::MesclarFormas(OperacaoBooleana::Intersecao))),
                    tr("Interseção — mantém apenas a região comum")),
                dica(button(icone_mesclar_formas(OperacaoBooleana::Subtracao, 19.0, "#5f6368")).padding([5, 8]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((c.n_selecao >= 2).then_some(Msg::MesclarFormas(OperacaoBooleana::Subtracao))),
                    tr("Subtração — retira da primeira forma a área coberta pelas demais")),
                dica(button(icone_mesclar_formas(OperacaoBooleana::Combinacao, 19.0, "#5f6368")).padding([5, 8]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((c.n_selecao >= 2).then_some(Msg::MesclarFormas(OperacaoBooleana::Combinacao))),
                    tr("Combinação — mantém as áreas exclusivas de cada forma")),
                dica(button(icone_mesclar_formas(OperacaoBooleana::Fragmentacao, 19.0, "#5f6368")).padding([5, 8]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((c.n_selecao >= 2).then_some(Msg::MesclarFormas(OperacaoBooleana::Fragmentacao))),
                    tr("Fragmentação — separa cada região em formas editáveis")),
            ].spacing(3),
        ].spacing(4).into(),
        tr("Mesclar formas"),
    )
}

/// Mini controle reutilizável: rótulo + diminuir / valor / aumentar, sem presets.
/// Mantém os valores e limites do motor Rust.
fn imagem_ajuste_curto<'a>(
    titulo: &'static str, valor: f32, min: f32, max: f32, _passo: f32,
    diminuir: Msg, aumentar: Msg, graus: bool,
) -> Element<'a, Msg> {
    let numero = if graus {
        format!("{valor:.0}°")
    } else {
        format!("{:.0}%", valor * 100.0)
    };
    row![
        text(titulo).size(10).color(COR_TEXTO_MUTED())
            .width(Length::Fixed(63.0)),
        button(icone_menos(12.0, "#5f6368"))
            .padding([3, 4]).style(estilo_botao_pequeno(false))
            .on_press_maybe((valor > min + 0.0001).then_some(diminuir)),
        text(numero).size(10).color(COR_TEXTO())
            .width(Length::Fixed(37.0)),
        button(icone_mais(12.0, "#5f6368"))
            .padding([3, 4]).style(estilo_botao_pequeno(false))
            .on_press_maybe((valor < max - 0.0001).then_some(aumentar)),
    ].spacing(2).align(Align::Center).into()
}

fn imagem_grupo_opacidade<'a>(c: &Contexto) -> Element<'a, Msg> {
    grupo(
        column![
            text(tr("Opacidade")).size(10).color(COR_TEXTO_MUTED()),
            row![
                pelicano::text_input("0–100", c.imagem_opacidade_texto.clone())
                    .on_input(Msg::ImagemOpacidadeTexto)
                    .on_submit(Msg::ImagemOpacidadeAplicar)
                    .size(12).padding([5, 5]).width(Length::Fixed(53.0)),
                text("%").size(11).color(COR_TEXTO_MUTED()),
                dica(
                    button(icone_check(13.0, "#5f6368"))
                        .padding([4, 5]).style(estilo_botao_pequeno(false))
                        .on_press(Msg::ImagemOpacidadeAplicar),
                    tr("Aplicar porcentagem (também funciona com Enter)"),
                ),
            ].spacing(2).align(Align::Center),
        ].spacing(8).into(),
        tr("Transparência"),
    )
}

fn imagem_grupo_contorno<'a>(c: &Contexto) -> Element<'a, Msg> {
    let tem_cor = !c.contorno.trim().is_empty();
    let [r,g,b,_] = crate::seletor_cor::rgba_de(&c.contorno);
    let amostra = container(Space::new(Length::Fixed(18.0),Length::Fixed(14.0)))
        .style(move |_| Style {
            background: Some(Background::Color(if tem_cor { Color::rgb8(r,g,b) } else { COR_PAINEL() })),
            border: Border { color: COR_BORDA(), width: 1.0, radius: [3.0; 4] },
            ..Default::default()
        });
    let cor = crate::medido::marcar(
        "cor_contorno",
        dica(
            button(row![
                amostra,
                icone_seta_baixo(10.0, "#5f6368")
            ].spacing(4).align(Align::Center))
                .padding([4, 6]).style(estilo_botao_pequeno(false))
                .on_press(Msg::AbrirSeletorCor(crate::faixa::AlvoCor::Contorno)),
            tr("Escolher a cor ou remover o contorno"),
        )
    );
    grupo(
        column![
            text(tr("Cor · Espessura")).size(10).color(COR_TEXTO_MUTED()),
            row![
                cor,
                dica(
                    button(icone_menos(12.0, "#5f6368")).padding([4, 4])
                        .style(estilo_botao_pequeno(false))
                        .on_press(Msg::EspessuraContorno((c.espessura - 0.5).max(0.0))),
                    tr("Diminuir espessura"),
                ),
                text(format!("{:.1}", c.espessura)).size(10),
                dica(
                    button(icone_mais(12.0, "#5f6368")).padding([4, 4])
                        .style(estilo_botao_pequeno(false))
                        .on_press(Msg::EspessuraContorno((c.espessura + 0.5).min(50.0))),
                    tr("Aumentar espessura"),
                ),
            ].spacing(3).align(Align::Center),
        ].spacing(8).into(),
        tr("Contorno"),
    )
}

fn imagem_grupo_fundo<'a>(c: &Contexto) -> Element<'a, Msg> {
    const MODOS: [&str; 6] = [
        "Cor para alfa", "Contíguo", "Ignorar brilho (LAB)",
        "Watershed", "Por marcas", "Cor exata",
    ];
    let modo = MODOS[(c.fundo_modo as usize).min(5)];
    let tem_fundo = c.fundo_removido > 0.001;
    let tem_cor = !c.fundo_cor.is_empty();
    let [r,g,b,_] = crate::seletor_cor::rgba_de(&c.fundo_cor);
    let amostra = container(Space::new(Length::Fixed(17.0),Length::Fixed(15.0)))
        .style(move |_| Style {
            background: Some(Background::Color(if tem_cor { Color::rgb8(r,g,b) } else { COR_PAINEL() })),
            border: Border { color: COR_BORDA(), width: 1.0, radius: [3.0; 4] },
            ..Default::default()
        });
    let cor = crate::medido::marcar("cor_fundo_imagem", dica(
        button(row![amostra, icone_seta_baixo(10.0, "#5f6368")].spacing(4).align(Align::Center))
            .padding([4, 5]).style(estilo_botao_pequeno(false))
            .on_press(Msg::AbrirSeletorCor(crate::faixa::AlvoCor::Fundo)),
        tr("Escolher a cor removida do fundo"),
    ));
    let alternar = dica(
        button(row![
            icone_cortar_figura(15.0, "#0b8043"),
            text(if tem_fundo { tr("Restaurar fundo") } else { tr("Remover fundo") }).size(11),
        ].spacing(4).align(Align::Center))
            .padding([5, 7]).style(estilo_botao_pequeno(tem_fundo))
            .on_press(Msg::ImagemRemoverFundo(if tem_fundo { 0.0 } else { 0.25 })),
        tr("A transparência é calculada sem modificar a foto original"),
    );
    let menu = pick_list(crate::localidade::lista(&MODOS), Some(tr(modo)), move |m| {
        let i = MODOS.iter().position(|x| *x == crate::localidade::de_volta(&MODOS, m)).unwrap_or(0);
        Msg::ImagemModoFundo(i as u8)
    })
    .size(10).padding([3, 5]).width(Length::Fixed(146.0)).style(estilo_menu_da_faixa).handle_color(COR_AZUL_ACENTO());
    let expansor = dica(
        button(row![
            if c.imagem_fundo_detalhes {
                Element::from(icone_menos(12.0, "#5f6368"))
            } else {
                Element::from(icone_mais(12.0, "#5f6368"))
            },
            text(tr("Ajustes")).size(10),
        ].spacing(3).align(Align::Center))
            .padding([4, 6]).style(estilo_botao_pequeno(c.imagem_fundo_detalhes))
            .on_press(Msg::ImagemFundoDetalhes(!c.imagem_fundo_detalhes)),
        tr("Exibir tolerância, suavidade e bordas"),
    );
    let avancado: Element<'a, Msg> = if c.imagem_fundo_detalhes {
        let porcentagem = |nome: &'static str, atual: f32, passo: f32, suave: bool| -> Element<'a, Msg> {
            let msg = |v| if suave { Msg::ImagemSuavidadeFundo(v) } else { Msg::ImagemRemoverFundo(v) };
            imagem_ajuste_curto(nome, atual, 0.0, 1.0, passo,
                msg((atual-passo).max(0.0)),
                msg((atual+passo).min(1.0)), false)
        };
        column![
            row![
                porcentagem(tr("Tolerância"), c.fundo_removido, 0.05, false),
                porcentagem(tr("Suavidade"), c.fundo_suave, 0.05, true),
            ].spacing(9),
            row![
                imagem_ajuste_curto(
                    tr("Borda px"), c.fundo_borda, -30.0, 30.0, 1.0,
                    Msg::ImagemAjusteBorda((c.fundo_borda-1.0).max(-30.0), c.fundo_pena),
                    Msg::ImagemAjusteBorda((c.fundo_borda+1.0).min(30.0), c.fundo_pena), true
                ),
                imagem_ajuste_curto(
                    tr("Pena px"), c.fundo_pena, 0.0, 30.0, 1.0,
                    Msg::ImagemAjusteBorda(c.fundo_borda, (c.fundo_pena-1.0).max(0.0)),
                    Msg::ImagemAjusteBorda(c.fundo_borda, (c.fundo_pena+1.0).min(30.0)), true
                ),
            ].spacing(9),
        ].spacing(3).into()
    } else { Space::new(0.0, 0).into() };
    let marcas: Element<'a, Msg> = if matches!(c.fundo_modo, 3 | 4) {
        row![
            button(text(crate::localidade::trf("Manter {}", &[&c.marcas.0])).size(10))
                .padding([3, 5]).style(estilo_botao_pequeno(c.marcando == Some(true)))
                .on_press(Msg::ImagemMarcar(true)),
            button(text(crate::localidade::trf("Remover {}", &[&c.marcas.1])).size(10))
                .padding([3, 5]).style(estilo_botao_pequeno(c.marcando == Some(false)))
                .on_press(Msg::ImagemMarcar(false)),
            dica(
                button(icone_limpar(13.0, "#5f6368"))
                    .padding([3, 5]).style(estilo_botao_pequeno(false))
                    .on_press(Msg::ImagemLimparMarcas),
                tr("Limpar marcas do objeto e do fundo"),
            ),
        ].spacing(4).align(Align::Center).into()
    } else { Space::new(0.0, 0).into() };

    grupo(
        column![
            row![
                alternar,
                cor,
                dica(
                    button(icone_conta_gotas(14.0, "#5f6368"))
                        .padding([5, 6]).style(estilo_botao_pequeno(c.pegando_cor))
                        .on_press(Msg::ImagemPegarCor),
                    tr("Escolher cor com o conta-gotas no slide"),
                ),
                dica(
                    button(text(tr("Auto")).size(10)).padding([5, 5])
                        .style(estilo_botao_pequeno(!tem_cor))
                        .on_press(Msg::ImagemCorDoFundo(String::new())),
                    tr("Usar cor detectada nos cantos da imagem"),
                ),
            ].spacing(4).align(Align::Center),
            row![
                menu,
                expansor,
                dica(
                    pelicano::checkbox(tr("Refinar"), c.fundo_refino)
                        .on_toggle(Msg::ImagemRefinarBorda)
                        .size(13),
                    tr("Suavizar a transição das bordas da máscara"),
                ),
            ].spacing(5).align(Align::Center),
            avancado,
            marcas,
        ].spacing(5).into(),
        tr("Fundo"),
    )
}

fn imagem_grupo_cor<'a>(c: &Contexto) -> Element<'a, Msg> {
    const CAMPOS: [&str;6] = [
        "Brilho", "Contraste", "Nitidez", "Saturação", "Temperatura", "Matiz",
    ];
    let (campo, valor, min, max, passo, graus) = match c.imagem_ajuste_selecionado {
        "Contraste" => ("contraste", c.visual_imagem.contraste, -1.0, 1.0, 0.05, false),
        "Nitidez" => ("nitidez", c.visual_imagem.nitidez, 0.0, 1.0, 0.05, false),
        "Saturação" => ("saturacao", c.visual_imagem.saturacao, 0.0, 2.0, 0.05, false),
        "Temperatura" => ("temperatura", c.visual_imagem.temperatura, -1.0, 1.0, 0.05, false),
        "Matiz" => ("matiz", c.visual_imagem.matiz, -180.0, 180.0, 5.0, true),
        _ => ("brilho", c.visual_imagem.brilho, -1.0, 1.0, 0.05, false),
    };
    let selecionado = if CAMPOS.contains(&c.imagem_ajuste_selecionado) {
        c.imagem_ajuste_selecionado
    } else { "Brilho" };
    let lista = feather_ui::componentes::lista_tipada(
        tr("Ajuste da imagem"), crate::localidade::lista(&CAMPOS), Some(tr(selecionado)),
        |v| Msg::ImagemAjusteSelecionado(crate::localidade::de_volta(&CAMPOS, v)), 147.0,
    );
    grupo(
        column![
            lista,
            imagem_ajuste_curto(
                tr("Ajustar"), valor, min, max, passo,
                Msg::ImagemVisual(campo, (valor-passo).max(min)),
                Msg::ImagemVisual(campo, (valor+passo).min(max)), graus,
            ),
            dica(
                button(row![
                    icone_limpar(13.0, "#5f6368"),
                    text(tr("Redefinir cores")).size(10),
                ].spacing(5).align(Align::Center))
                    .padding([3, 5]).style(estilo_botao_pequeno(false))
                    .on_press(Msg::ImagemResetarVisual),
                tr("Repor ajustes cromáticos, filtros e efeitos ao padrão"),
            ),
        ].spacing(7).into(),
        tr("Cor"),
    )
}

fn imagem_grupo_efeitos<'a>(c: &Contexto) -> Element<'a, Msg> {
    const FILTROS: [&str;6] = [
        "Original", "Cinza", "Sépia", "Negativo", "Posterizar", "Solarizar",
    ];
    const EFEITOS: [&str;3] = ["Reflexo", "Brilho externo", "Perspectiva"];
    let filtro = FILTROS[c.visual_imagem.filtro.min(5) as usize];
    let (campo, valor, min, max, passo) = match c.imagem_efeito_selecionado {
        "Brilho externo" => ("brilho_externo", c.visual_imagem.brilho_externo, 0.0, 1.0, 0.1),
        "Perspectiva" => ("perspectiva", c.visual_imagem.perspectiva, -1.0, 1.0, 0.1),
        _ => ("reflexo", c.visual_imagem.reflexo, 0.0, 1.0, 0.1),
    };
    let filtro_menu = pick_list(crate::localidade::lista(&FILTROS), Some(tr(filtro)), move |selecionado| {
        let i = FILTROS.iter().position(|v| *v == crate::localidade::de_volta(&FILTROS, selecionado)).unwrap_or(0);
        Msg::ImagemVisual("filtro", i as f32)
    }).size(10).padding([3, 4]).width(Length::Fixed(113.0)).style(estilo_menu_da_faixa).handle_color(COR_AZUL_ACENTO());
    let efeito_menu = pick_list(
        crate::localidade::lista(&EFEITOS), Some(tr(if EFEITOS.contains(&c.imagem_efeito_selecionado) {
            c.imagem_efeito_selecionado
        } else { "Reflexo" })), |v| Msg::ImagemEfeitoSelecionado(crate::localidade::de_volta(&EFEITOS, v)),
    ).size(10).padding([3, 4]).width(Length::Fixed(112.0)).style(estilo_menu_da_faixa).handle_color(COR_AZUL_ACENTO());
    grupo(
        column![
            row![
                filtro_menu,
                dica(button(icone_girar(14.0, "#5f6368"))
                    .padding([4, 6]).style(estilo_botao_pequeno(c.visual_imagem.inverter_horizontal))
                    .on_press(Msg::ImagemVisual("inverter_horizontal",
                        f32::from(!c.visual_imagem.inverter_horizontal))),
                    tr("Espelhar horizontalmente")),
                dica(button(icone_seta_cima(14.0, "#5f6368"))
                    .padding([4, 6]).style(estilo_botao_pequeno(c.visual_imagem.inverter_vertical))
                    .on_press(Msg::ImagemVisual("inverter_vertical",
                        f32::from(!c.visual_imagem.inverter_vertical))),
                    tr("Espelhar verticalmente")),
                dica(button(icone_ajustar(14.0, "#5f6368"))
                    .padding([4, 6]).style(estilo_botao_pequeno(c.imagem_sombra))
                    .on_press(Msg::ImagemSombra(!c.imagem_sombra)),
                    tr("Ativar ou remover sombra")),
            ].spacing(4).align(Align::Center),
            row![
                efeito_menu,
                button(icone_menos(12.0, "#5f6368"))
                    .padding([3, 4]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((valor > min + 0.0001)
                        .then_some(Msg::ImagemVisual(campo, (valor-passo).max(min)))),
                text(format!("{:.0}%", valor*100.0)).size(10)
                    .width(Length::Fixed(36.0)),
                button(icone_mais(12.0, "#5f6368"))
                    .padding([3, 4]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((valor < max - 0.0001)
                        .then_some(Msg::ImagemVisual(campo, (valor+passo).min(max)))),
            ].spacing(3).align(Align::Center),
        ].spacing(9).into(),
        tr("Efeitos"),
    )
}

fn imagem_grupo_arquivo<'a>(c: &Contexto) -> Element<'a, Msg> {
    const REDUZIR: [&str;3] = ["Resolução", "1280 px", "800 px"];
    const COMPACTAR: [&str;3] = ["Compactar", "JPEG 85", "JPEG 60"];
    let red = pick_list(crate::localidade::lista(&REDUZIR), Some(tr("Resolução")), |v| {
        Msg::ImagemReduzir(if v == "800 px" {800} else {1280})
    }).size(10).padding([3, 5]).width(Length::Fixed(105.0)).style(estilo_menu_da_faixa).handle_color(COR_AZUL_ACENTO());
    let comp = pick_list(crate::localidade::lista(&COMPACTAR), Some(tr("Compactar")), |v| {
        Msg::ImagemComprimir(if v == "JPEG 60" {60} else {85})
    }).size(10).padding([3, 5]).width(Length::Fixed(107.0)).style(estilo_menu_da_faixa).handle_color(COR_AZUL_ACENTO());
    let alt: Element<'a, Msg> = if c.imagem_alt_expandido {
        row![
            pelicano::text_input(tr("Descrição acessível"), c.imagem_alt_texto.clone())
                .on_input(Msg::ImagemTextoAltAlterado)
                .on_submit(Msg::ImagemTextoAltAplicar)
                .size(11).padding([4, 6]).width(Length::Fixed(174.0)),
            dica(
                button(icone_check(14.0, "#5f6368"))
                    .padding([4, 6]).style(estilo_botao_pequeno(false))
                    .on_press(Msg::ImagemTextoAltAplicar),
                tr("Salvar texto alternativo"),
            ),
        ].spacing(4).align(Align::Center).into()
    } else { Space::new(0.0, 0).into() };
    grupo(
        column![
            row![
                dica(
                    button(row![
                        icone_substituir(14.0, "#5f6368"),
                        text(tr("Trocar foto")).size(10),
                    ].spacing(4).align(Align::Center))
                        .padding([4, 6]).style(estilo_botao_pequeno(false))
                        .on_press(Msg::ImagemSubstituir),
                    tr("Trocar a foto mantendo formato e efeitos"),
                ),
                dica(
                    button(row![
                        text("ALT").size(10),
                        if c.imagem_alt_expandido {
                            Element::from(icone_menos(12.0, "#5f6368"))
                        } else { Element::from(icone_mais(12.0, "#5f6368")) },
                    ].spacing(4).align(Align::Center))
                        .padding([4, 5]).style(estilo_botao_pequeno(c.imagem_alt_expandido))
                        .on_press(Msg::ImagemAltExpandir(!c.imagem_alt_expandido)),
                    tr("Editar descrição acessível da imagem"),
                ),
            ].spacing(5).align(Align::Center),
            row![red, comp].spacing(4).align(Align::Center),
            alt,
        ].spacing(7).into(),
        tr("Arquivo"),
    )
}

/// Aba de imagens compacta: tudo acessível na faixa, sem janela modal de ajustes.
pub fn imagem<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    if c.tipo_sel == "icone" { return formato_icone(c); }
    if c.tipo_sel == "wordart" { return formato_wordart(c); }
    if c.tipo_sel != "imagem" {
        let mut grupos = Vec::new();
        if c.tipo_sel=="caminho" {
            grupos.push(g(grupo_cor(tr("Preenchimento"),&c.preenchimento,crate::faixa::AlvoCor::Preenchimento,tr("Preenchimento")), icone_paleta(22.0, "#1a73e8"), tr("Preenchimento")));
            grupos.push(g(grupo_contorno_formato(c), icone_lapis(22.0, "#1a73e8"), tr("Contorno")));
        }
        if c.n_selecao > 1 { grupos.push(g(grupo_mesclar_formas(c), icone_formas(22.0, "#1a73e8"), tr("Mesclar formas"))); }
        if c.tipo_sel == "caminho" {
            grupos.push(g(grupo(column![
                pequeno(icone_duplicar(13.0, "#5f6368"), tr("Converter SVG"), Some(Msg::ConverterSvg), false),
                pequeno(icone_salvar(13.0, "#5f6368"), tr("Exportar SVG…"), Some(Msg::ExportarSvg), false),
            ].spacing(4).into(), tr("Vetores")), icone_formas(22.0, "#1a73e8"), tr("Vetores")));
        }
        return grupos;
    }

    vec![
        g(grupo_recorte_imagem(c), icone_cortar_figura(22.0, "#1a73e8"), tr("Recorte")),
        g(imagem_grupo_fundo(c), icone_fundo(22.0, "#1a73e8"), tr("Fundo")),
        g(imagem_grupo_opacidade(c), icone_ocultar(22.0, "#1a73e8"), tr("Transparência")),
        g(imagem_grupo_contorno(c), icone_lapis(22.0, "#1a73e8"), tr("Contorno")),
        g(imagem_grupo_cor(c), icone_paleta(22.0, "#1a73e8"), tr("Cor")),
        g(imagem_grupo_efeitos(c), icone_tema(22.0, "#1a73e8"), tr("Efeitos")),
        g(imagem_grupo_arquivo(c), icone_imagem(22.0, "#1a73e8"), tr("Arquivo")),
    ]
}

/// Ferramentas do texto artístico selecionado; mudanças ficam no histórico do motor.
fn formato_wordart<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    use featherslide_core::wordart::Transformacao;
    let texto = grupo(column![
        pelicano::text_input(tr("Texto do WordArt"), c.wordart_texto.clone()).on_input(Msg::WordArtTexto).size(13).width(230),
        row![
            {
                let fontes = crate::faixa::fontes_do_sistema();
                let atual = fontes.iter().copied().find(|f| f.eq_ignore_ascii_case(&c.fonte));
                pick_list(fontes, atual, |f: &str| Msg::FonteEscolhida(f.to_string())).size(12).width(170).menu_height(360.0)
            },
            pequeno(icone_menos(12.0, "#5f6368"), "", Some(Msg::DiminuirFonte), false),
            pequeno(icone_mais(12.0, "#5f6368"), "", Some(Msg::AumentarFonte), false),
        ].spacing(3),
        text(format!("{} pt", c.tamanho_fonte)).size(10),
    ].spacing(3).into(), tr("Texto e fonte"));
    let estilos = grupo(column![
        row![pequeno(icone_wordart(14.0, "#1a73e8"), tr("Sólido"), Some(Msg::WordArtEstilo(0)), false), pequeno(icone_wordart(14.0, "#1a73e8"), tr("Contornado"), Some(Msg::WordArtEstilo(1)), false)].spacing(4),
        row![pequeno(icone_wordart(14.0, "#fbbc04"), tr("Dourado"), Some(Msg::WordArtEstilo(2)), false), pequeno(icone_wordart(14.0, "#e665a0"), tr("Rosa"), Some(Msg::WordArtEstilo(3)), false)].spacing(4),
    ].spacing(4).into(), tr("Estilos"));
    let transformar = grupo(column![
        {
            const MODOS: [&str; 4] = ["Reto", "Arco", "Onda", "Inclinado"];
            pick_list(crate::localidade::lista(&MODOS), Some(tr(MODOS[Transformacao::TODOS.iter().position(|t| *t == c.wordart_modo).unwrap_or(0)])),
                move |v| Msg::WordArtTransformacao(Transformacao::TODOS[MODOS.iter().position(|m| *m == crate::localidade::de_volta(&MODOS, v)).unwrap_or(0)], 0.5)).size(12)
        },
        row![
            pequeno(icone_menos(12.0, "#5f6368"), "", Some(Msg::WordArtTransformacao(c.wordart_modo, c.wordart_intensidade - 0.1)), false),
            text(format!("{:.0}%", c.wordart_intensidade * 100.0)).size(11),
            pequeno(icone_mais(12.0, "#5f6368"), "", Some(Msg::WordArtTransformacao(c.wordart_modo, c.wordart_intensidade + 0.1)), false),
        ].spacing(4),
        pequeno(icone_wordart(12.0, "#5f6368"), tr("Sombra"), Some(Msg::WordArtSombra(!c.wordart_sombra)), c.wordart_sombra),
    ].spacing(4).into(), tr("Transformar"));
    vec![
        g(texto, icone_caixa_texto(22.0, "#1a73e8"), tr("Texto e fonte")),
        g(estilos, icone_wordart(22.0, "#1a73e8"), tr("Estilos")),
        g(grupo_cor(tr("Cor do texto"), &c.cor_texto, crate::faixa::AlvoCor::Texto, tr("Preenchimento")), icone_paleta(22.0, "#1a73e8"), tr("Preenchimento")),
        g(grupo_contorno_formato(c), icone_lapis(22.0, "#1a73e8"), tr("Contorno")),
        g(transformar, icone_transicao(22.0, "#1a73e8"), tr("Transformar")),
    ]
}

/// Controles próprios dos ícones vetoriais selecionados.
fn formato_icone<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let cor = grupo_cor(tr("Cor do ícone"), &c.preenchimento, crate::faixa::AlvoCor::Preenchimento, tr("Cor do ícone"));
    let traco = grupo(
        column![
            text(crate::localidade::trf("Espessura: {}", &[&(format!("{:.1}", c.espessura))])).size(11),
            row![
                pequeno(icone_menos(14.0, "#5f6368"), "", Some(Msg::EspessuraContorno((c.espessura - 0.25).max(0.25))), false),
                pequeno(icone_mais(14.0, "#5f6368"), "", Some(Msg::EspessuraContorno((c.espessura + 0.25).min(8.0))), false),
                pequeno(icone_voltar(14.0, "#5f6368"), tr("Padrão"), Some(Msg::EspessuraContorno(1.0)), false),
            ].spacing(4),
        ].spacing(6).into(), tr("Traço"),
    );
    let tamanho = grupo(column![
        pequeno(icone_zoom_menos(15.0, "#5f6368"), tr("Diminuir 10%"), Some(Msg::EscalarSelecao(0.9)), false),
        pequeno(icone_zoom_mais(15.0, "#5f6368"), tr("Aumentar 10%"), Some(Msg::EscalarSelecao(1.1)), false),
    ].spacing(6).into(), tr("Tamanho proporcional"));
    let desenho = grupo(row![
        grande(icone_sorriso(22.0, "#1a73e8"), tr("Trocar ícone"), Some(Msg::AbrirFiguras(crate::galeria_figuras::Figuras::TrocarIcone)), false),
        grande(icone_girar(22.0, "#1a73e8"), tr("Girar 90°"), Some(Msg::GirarSelecao(90.0)), false),
    ].spacing(6).into(), tr("Desenho"));
    vec![
        g(cor, icone_paleta(22.0, "#1a73e8"), tr("Cor do ícone")),
        g(traco, icone_lapis(22.0, "#1a73e8"), tr("Traço")),
        g(tamanho, icone_zoom_mais(22.0, "#1a73e8"), tr("Tamanho proporcional")),
        g(desenho, icone_sorriso(22.0, "#1a73e8"), tr("Desenho")),
    ]
}

/// Recorte e enquadramento empilhados. A foto é movida diretamente no palco.
pub fn grupo_recorte_imagem<'a>(c: &Contexto) -> Element<'a, Msg> {
    const BORDAS: [&str;4] = ["Esquerda", "Topo", "Direita", "Base"];
    let (borda, atual) = match c.imagem_borda_selecionada {
        "Topo" => ("topo", c.margens_imagem[1]),
        "Direita" => ("direita", c.margens_imagem[2]),
        "Base" => ("base", c.margens_imagem[3]),
        _ => ("esquerda", c.margens_imagem[0]),
    };
    let corte = dica(
        button(row![
            icone_cortar_figura(16.0, "#5f6368"),
            text(tr("Cortar como figura")).size(10),
            icone_seta_baixo(10.0, "#5f6368")
        ].spacing(4).align(Align::Center))
            .padding([4, 5]).style(estilo_botao_pequeno(false))
            .on_press(Msg::AbrirFiguras(crate::galeria_figuras::Figuras::Recorte)),
        tr("Aplicar recorte como círculo, retângulo ou outra forma"),
    );
    let enquadrar = dica(
        button(row![
            icone_enquadramento(16.0, "#5f6368"),
            text(if c.modo_recorte { tr("Concluir") } else { tr("Enquadrar") }).size(10),
        ].spacing(4).align(Align::Center))
            .padding([4, 5]).style(estilo_botao_pequeno(c.modo_recorte))
            .on_press(Msg::AlternarModoRecorte),
        tr("Arraste a foto no slide para reposicionar e use a roda para zoom"),
    );
    let bordas = pick_list(
        crate::localidade::lista(&BORDAS), Some(tr(c.imagem_borda_selecionada)),
        |v| Msg::ImagemBordaSelecionada(crate::localidade::de_volta(&BORDAS, v)),
    ).size(10).padding([2, 5]).width(Length::Fixed(89.0)).style(estilo_menu_da_faixa).handle_color(COR_AZUL_ACENTO());
    grupo(
        column![
            corte,
            enquadrar,
            row![
                dica(bordas, tr("Cortar uma margem da imagem")),
                button(icone_menos(12.0, "#5f6368"))
                    .padding([3, 3]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((atual > 0.001)
                        .then_some(Msg::ImagemCortarMargem(borda, (atual-0.05).max(0.0)))),
                text(format!("{:.0}%", atual*100.0)).size(10)
                    .width(Length::Fixed(31.0)),
                button(icone_mais(12.0, "#5f6368"))
                    .padding([3, 3]).style(estilo_botao_pequeno(false))
                    .on_press_maybe((atual < 0.45-0.001)
                        .then_some(Msg::ImagemCortarMargem(borda, (atual+0.05).min(0.45)))),
            ].spacing(2).align(Align::Center),
        ].spacing(4).into(),
        tr("Recorte"),
    )
}

// ------------------------------------------------------------------ Design

const FUNDOS: [(&str, &str); 7] = [
    ("Branco", "#ffffff"),
    ("Cinza claro", "#f1f3f4"),
    ("Creme", "#fbf4e6"),
    ("Azul claro", "#e8f0fe"),
    ("Verde claro", "#e6f4ea"),
    ("Escuro", "#202124"),
    ("Preto", "#000000"),
];

const NOMES_DE_FUNDO: [&str; 7] = ["Branco", "Cinza claro", "Creme", "Azul claro", "Verde claro", "Escuro", "Preto"];

pub fn design<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let visiveis = 7usize;
    let inicio_carrossel = c.carrossel_temas.min(TEMAS.len().saturating_sub(visiveis));
    let mut galeria = row![].spacing(5).align(Align::Center);
    galeria = galeria.push(button(icone_seta_esq(14.0, "#5f6368")).padding([14, 5]).style(estilo_botao_pequeno(false)).on_press_maybe((inicio_carrossel > 0).then_some(Msg::CarrosselTemas(-(visiveis as i32) / 2))));
    for t in TEMAS.iter().skip(inicio_carrossel).take(visiveis) {
        let atual = c.tema == t.id || (c.tema.is_empty() && t.id == "office");
        let (fundo, titulo, destaque) = (cor(t.fundo), cor(t.titulo), cor(t.destaque));
        let amostra = button(
            column![
                text(tr("Aa")).size(16).color(titulo),
                container(Space::new(Length::Fixed(26.0), 0.0)).height(Length::Fixed(4.0)).style(move |_| Style {
                    background: Some(Background::Color(destaque)),
                    border: Border { radius: [2.0; 4], ..Border::default() },
                    ..Default::default()
                }),
            ]
            .align(Align::Center)
            .spacing(3),
        )
        .padding([6, 8])
        .width(Length::Fixed(54.0))
        .style(move |_, _| Style {
            background: Some(Background::Color(fundo)),
            text_color: Some(titulo),
            border: Border { color: if atual { COR_AZUL_ACENTO() } else { COR_BORDA() }, width: if atual { 2.5 } else { 1.0 }, radius: [6.0; 4] },
            ..Default::default()
        })
        .on_press(Msg::TemaAplicar(t.id.to_string()));
        galeria = galeria.push(dica(amostra, tr(t.nome)));
    }
    galeria = galeria.push(button(icone_seta_dir(14.0, "#5f6368")).padding([14, 5]).style(estilo_botao_pequeno(false)).on_press_maybe((inicio_carrossel + visiveis < TEMAS.len()).then_some(Msg::CarrosselTemas(visiveis as i32 / 2))));
    let temas = grupo(galeria.into(), tr("Temas"));

    let mut variantes = row![].spacing(4).align(Align::Center);
    for (nome, hex) in FUNDOS {
        let ativa = c.fundo.eq_ignore_ascii_case(hex);
        let amostra = button(Space::new(Length::Fixed(18.0), Length::Fixed(18.0)))
            .padding(2)
            .style(move |_, _| Style {
                background: Some(Background::Color(cor(hex))),
                border: Border { color: if ativa { COR_AZUL_ACENTO() } else { COR_BORDA() }, width: if ativa { 2.5 } else { 1.0 }, radius: [14.0; 4] },
                ..Default::default()
            })
            .on_press(Msg::FundoSlide(hex.to_string()));
        variantes = variantes.push(dica(amostra, nome));
    }
    let variantes = grupo(variantes.into(), tr("Variantes"));

    let tamanho = grupo(
        column![
            pequeno(icone_painel(13.0, "#5f6368"), tr("Widescreen 16:9"), Some(Msg::Proporcao(Proporcao::Larga)), c.proporcao == Proporcao::Larga),
            pequeno(icone_normal(13.0, "#5f6368"), tr("Padrão 4:3"), Some(Msg::Proporcao(Proporcao::Padrao)), c.proporcao == Proporcao::Padrao),
        ]
        .spacing(2)
        .into(),
        tr("Tamanho do slide"),
    );

    let personalizar = grupo(
        row![
            menu_com_icone(icone_fundo(22.0, "#1a73e8"), tr("Formatar fundo"), &NOMES_DE_FUNDO, |n| {
                let hex = FUNDOS.iter().find(|(nome, _)| *nome == n).map_or("#ffffff", |(_, h)| h);
                Msg::FundoSlide(hex.to_string())
            }, 100.0, false),
            column![
                pequeno(icone_duplicar(13.0, "#5f6368"), tr("Fundo em todos"), Some(Msg::FundoTodos(if c.fundo.is_empty() { "#ffffff".into() } else { c.fundo.clone() })), false),
                pequeno(icone_cancelar(13.0, "#5f6368"), tr("Limpar fundo"), Some(Msg::FundoSlide(String::new())), false),
            ]
            .spacing(2),
            column![
                dica(pequeno(icone_selecionar(13.0, "#5f6368"), tr("Editar formas do fundo"), Some(Msg::FundoLiberar), false), tr("Solta as formas do fundo do layout (bolinhas, barras…) para selecionar, mover e apagar")),
                dica(pequeno(icone_organizar(13.0, "#5f6368"), tr("Enviar seleção ao fundo"), c.tem_selecao.then_some(Msg::SelecaoParaFundo), false), tr("O elemento fica atrás de tudo e deixa de ser selecionável")),
            ]
            .spacing(2),
        ]
        .spacing(8)
        .align(Align::Center)
        .into(),
        tr("Personalizar"),
    );
    let configurar = grupo(grande(icone_painel(22.0, "#1a73e8"), tr("Configurar slide…"), Some(Msg::ConfiguracaoSlide), false), tr("Tamanho e fundo"));
    let substituir = crate::menu_fonte::MenuFonte::Substituir;
    let fontes = grupo(crate::menu_fonte::botao(substituir, c.menu_fonte == Some(substituir), true), tr("Substituir fonte"));
    vec![
        g(temas, icone_tema(22.0, "#1a73e8"), tr("Temas")),
        g(variantes, icone_paleta(22.0, "#1a73e8"), tr("Variantes")),
        g(tamanho, icone_painel(22.0, "#1a73e8"), tr("Tamanho do slide")),
        g(fontes, icone_letras("typography", 22.0, "#1a73e8"), tr("Substituir fonte")),
        g(personalizar, icone_fundo(22.0, "#1a73e8"), tr("Personalizar")),
        g(configurar, icone_painel(22.0, "#1a73e8"), tr("Tamanho e fundo")),
    ]
}

// ------------------------------------------------------------------ Transições

pub fn transicoes<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let t = &c.transicao;
    // Catorze efeitos em três fileiras de botões pequenos (grandes, passavam da janela de 1280 px).
    let mut colunas = row![].spacing(2);
    for trio in TipoTransicao::TODOS.chunks(3) {
        let mut coluna = column![].spacing(2);
        for &tipo in trio {
            let icone = if tipo == TipoTransicao::Nenhuma { icone_cancelar(13.0, "#1a73e8") } else { icone_transicao(13.0, "#1a73e8") };
            coluna = coluna.push(pelicano::mouse_area(pequeno(icone, tr(tipo.nome()), Some(Msg::TransicaoTipo(tipo)), t.tipo == tipo))
                .on_enter(Msg::PreviaTransicao(tipo)).on_exit(Msg::PreviaEncerrar));
        }
        colunas = colunas.push(coluna);
    }
    let efeito = grupo(colunas.into(), tr("Transição para este slide"));
    let ligado = t.tipo.tem_direcao();
    let opcoes = grupo(
        column![
            text(tr("Direção")).size(10.5).color(COR_TEXTO_MUTED()),
            menu(t.direcao.nome(), &DIRECOES, |n| Msg::TransicaoDirecao(direcao_de(n)), 120.0, ligado),
        ]
        .spacing(2)
        .into(),
        tr("Opções de efeito"),
    );
    let apos = if t.apos <= 0.0 { tr("Ao clicar").to_string() } else { segundos(t.apos) };
    let intervalo = grupo(
        row![
            passo(tr("Duração"), segundos(t.duracao), Msg::TransicaoDuracao(-0.1), Msg::TransicaoDuracao(0.1), t.tipo != TipoTransicao::Nenhuma),
            passo(tr("Avançar após"), apos, Msg::TransicaoApos(-1.0), Msg::TransicaoApos(1.0), true),
        ]
        .spacing(12)
        .into(),
        tr("Intervalo"),
    );
    let aplicar = grupo(
        row![
            grande(icone_duplicar(20.0, "#1a73e8"), tr("Aplicar a todos"), Some(Msg::TransicaoTodos), false),
            grande(icone_executar(20.0, "#1a73e8"), tr("Visualizar"), Some(Msg::ApresentarDoAtual), false),
        ]
        .spacing(4)
        .into(),
        tr("Aplicar"),
    );
    vec![
        g(efeito, icone_transicao(22.0, "#1a73e8"), tr("Transição para este slide")),
        g(opcoes, icone_ajustar(22.0, "#1a73e8"), tr("Opções de efeito")),
        g(intervalo, icone_relogio(22.0, "#1a73e8"), tr("Intervalo")),
        g(aplicar, icone_duplicar(22.0, "#1a73e8"), tr("Aplicar")),
    ]
}

// ------------------------------------------------------------------ Animações

pub fn animacoes<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let ligado = c.tem_selecao;
    let a = c.animacao.clone().unwrap_or_default();
    // 19 efeitos não cabem em uma única faixa horizontal. Manter os
    // três mais frequentes como atalhos e oferecer TODOS no menu compacto.
    let mut favoritos = row![].spacing(3).align(Align::Center);
    for tipo in [TipoAnimacao::Aparecer, TipoAnimacao::Esmaecer, TipoAnimacao::Zoom] {
        let botao = grande(icone_animacao(20.0, "#1a73e8"), tr(tipo.nome()),
            ligado.then_some(Msg::AnimTipo(tipo)), c.animacao.is_some() && a.tipo == tipo);
        favoritos = favoritos.push(if ligado {
            Element::from(pelicano::mouse_area(botao)
                .on_enter(Msg::PreviaAnimacao(tipo)).on_exit(Msg::PreviaEncerrar))
        } else { botao });
    }
    let nomes: &'static [&'static str] = {
        static NOMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
        NOMES.get_or_init(|| TipoAnimacao::TODOS.iter().map(|t| t.nome()).collect())
    };
    let seletor = pick_list(crate::localidade::lista(nomes), Some(tr(a.tipo.nome())), move |v| {
        let pt = crate::localidade::de_volta(nomes, v);
        Msg::AnimTipo(TipoAnimacao::TODOS.into_iter().find(|t| t.nome() == pt).unwrap_or_default())
    })
        .size(12).padding([5, 8]).width(Length::Fixed(170.0));
    let animacao = grupo(column![
        favoritos,
        row![
            text(tr("Efeito")).size(11).color(COR_TEXTO_MUTED()),
            seletor,
        ].spacing(6).align(Align::Center)
    ].spacing(3).into(), tr("Entrada, ênfase e saída"));
    let opcoes = grupo(
        column![
            text(tr("Direção")).size(10.5).color(COR_TEXTO_MUTED()),
            menu(a.direcao.nome(), &DIRECOES, |n| Msg::AnimDirecao(direcao_de(n)), 120.0, ligado && a.tipo.tem_direcao()),
            row![
                dica(pequeno(icone_descer(13.0, "#5f6368"), tr("Saída"), (ligado && a.tipo != TipoAnimacao::Nenhuma).then_some(Msg::AnimSaida), a.saida), tr("O efeito toca ao contrário e o elemento sai do slide.")),
                dica(pequeno(crate::icones::icone_lista(13.0, "#5f6368"), tr("Por parágrafo"), (ligado && a.tipo != TipoAnimacao::Nenhuma).then_some(Msg::AnimParagrafo), a.por_paragrafo), tr("Num texto, cada parágrafo entra num clique (os marcadores um a um).")),
            ].spacing(2),
        ]
        .spacing(2)
        .into(),
        tr("Opções de efeito"),
    );
    let inicio = INICIOS.iter().copied().find(|n| *n == a.inicio.nome()).unwrap_or("Ao clicar");
    let ligado_efeito = ligado && a.tipo != TipoAnimacao::Nenhuma;
    let intervalo = grupo(
        row![
            column![
                text(tr("Iniciar")).size(10.5).color(COR_TEXTO_MUTED()),
                menu(inicio, &INICIOS, |n| Msg::AnimInicio(InicioAnimacao::TODOS.into_iter().find(|i| i.nome() == n).unwrap_or_default()), 130.0, ligado_efeito),
            ]
            .spacing(2),
            passo(tr("Duração"), segundos(a.duracao), Msg::AnimDuracao(-0.1), Msg::AnimDuracao(0.1), ligado_efeito),
            passo(tr("Atraso"), segundos(a.atraso), Msg::AnimAtraso(-0.1), Msg::AnimAtraso(0.1), ligado_efeito),
        ]
        .spacing(12)
        .into(),
        tr("Intervalo"),
    );
    let ordem = grupo(
        column![
            pequeno(icone_subir(13.0, "#5f6368"), tr("Mover para antes"), ligado_efeito.then_some(Msg::AnimOrdem(-1)), false),
            pequeno(icone_descer(13.0, "#5f6368"), tr("Mover para depois"), ligado_efeito.then_some(Msg::AnimOrdem(1)), false),
        ]
        .spacing(2)
        .into(),
        tr("Ordem"),
    );
    let avancado = grupo(
        row![
            grande(icone_lista(20.0, "#1a73e8"), tr("Painel de animação"), Some(Msg::AbrirPainelAnimacao), false),
            grande(icone_executar(20.0, "#1a73e8"), tr("Visualizar"), Some(Msg::ApresentarDoAtual), false),
        ]
        .spacing(4)
        .into(),
        tr("Avançado"),
    );
    vec![
        g(animacao, icone_animacao(22.0, "#1a73e8"), tr("Entrada, ênfase e saída")),
        g(opcoes, icone_ajustar(22.0, "#1a73e8"), tr("Opções de efeito")),
        g(intervalo, icone_relogio(22.0, "#1a73e8"), tr("Intervalo")),
        g(ordem, icone_subir(22.0, "#1a73e8"), tr("Ordem")),
        g(avancado, icone_executar(22.0, "#1a73e8"), tr("Avançado")),
    ]
}

// ------------------------------------------------------------------ Apresentação

pub fn apresentacao<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let iniciar = grupo(
        row![
            grande(icone_apresentar(24.0, "#1a73e8"), tr("Do começo (F5)"), Some(Msg::Apresentar), false),
            grande(icone_apresentar(24.0, "#5f6368"), tr("Do slide atual"), Some(Msg::ApresentarDoAtual), false),
        ]
        .spacing(4)
        .into(),
        tr("Iniciar apresentação"),
    );
    let configurar = grupo(
        column![
            pequeno(icone_ocultar(13.0, "#5f6368"), tr("Ocultar slide"), Some(Msg::OcultarSlide), c.slide_oculto),
            pequeno(icone_repetir(13.0, "#5f6368"), tr("Repetir até Esc"), Some(Msg::Repetir), c.repetir),
            pequeno(icone_lista(13.0, "#5f6368"), tr("Apresentações personalizadas"), Some(Msg::PersonalizadasAbrir), false),
        ]
        .spacing(2)
        .into(),
        tr("Configurar"),
    );
    let monitores = grupo(
        row![
            grande(icone_monitor(22.0, "#5f6368"), tr("Modo do apresentador"), Some(Msg::ApresentarComNotas), false),
        ]
        .into(),
        tr("Monitores"),
    );
    let ensaio = grupo(
        column![
            dica(pequeno(icone_relogio(13.0, "#5f6368"), tr("Ensaiar intervalos"), Some(Msg::Ensaiar), false), tr("Apresenta do começo e mede quanto tempo cada slide fica na tela; ao sair (Esc), os tempos viram o avanço automático (Ctrl+Z desfaz).")),
            em_breve_pequeno(icone_gravar(13.0, "#5f6368"), tr("Gravar apresentação"), tr("gravar tela, voz e ponteiro")),
        ]
        .spacing(2)
        .into(),
        tr("Ensaio"),
    );
    vec![
        g(iniciar, icone_executar(22.0, "#1a73e8"), tr("Iniciar apresentação")),
        g(configurar, icone_repetir(22.0, "#1a73e8"), tr("Configurar")),
        g(monitores, icone_monitor(22.0, "#1a73e8"), tr("Monitores")),
        g(ensaio, icone_relogio(22.0, "#1a73e8"), tr("Ensaio")),
    ]
}

// ------------------------------------------------------------------ Exibir

pub fn revisao<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let texto = grupo(
        row![
            grande(icone_ortografia(22.0, "#1a73e8"), tr("Ortografia"), Some(Msg::OrtografiaAbrir), false),
            column![
                pequeno(icone_ortografia(13.0, "#5f6368"), tr("Sublinhar erros"), Some(Msg::OrtografiaAuto), c.ortografia_automatica),
                pequeno(icone_ortografia(13.0, "#1a73e8"), tr("Sublinhar gramática"), Some(Msg::GramaticaAuto), c.gramatica_automatica),
            ]
            .spacing(2),
        ]
        .spacing(6)
        .align(Align::Center)
        .into(),
        tr("Revisão de texto"),
    );
    let comentarios = grupo(
        row![
            grande(icone_comentario(22.0, "#1a73e8"), tr("Comentários"), Some(Msg::ComentarioAbrir), false),
            column![pequeno(icone_comentario(13.0, "#5f6368"), tr("Excluir todos"), Some(Msg::ComentariosExcluirTodos), false)].spacing(2),
        ]
        .spacing(6)
        .align(Align::Center)
        .into(),
        tr("Comentários"),
    );
    use crate::ferramentas_texto::Modo;
    let ferramentas = grupo(row![
        column![
            pequeno(icone_ortografia(13.0, "#5f6368"), crate::localidade::texto("dicionario"), Some(Msg::FerramentasTexto(Modo::Dicionario)), false),
            pequeno(icone_ortografia(13.0, "#5f6368"), crate::localidade::texto("sinonimos"), Some(Msg::FerramentasTexto(Modo::Sinonimos)), false),
            pequeno(icone_ortografia(13.0, "#5f6368"), crate::localidade::texto("autocorrecao"), Some(Msg::FerramentasTexto(Modo::Autocorrecao)), false),
        ].spacing(2),
        column![
            pequeno(icone_ortografia(13.0, "#5f6368"), crate::localidade::texto("idioma_curto"), Some(Msg::FerramentasTexto(Modo::Idioma)), false),
            pequeno(icone_ortografia(13.0, "#5f6368"), crate::localidade::texto("traducao_curta"), Some(Msg::FerramentasTexto(Modo::Traducao)), false),
            pequeno(icone_ortografia(13.0, "#5f6368"), crate::localidade::texto("contar"), Some(Msg::FerramentasTexto(Modo::Contagem)), false),
        ].spacing(2),
    ].spacing(8).into(), crate::localidade::texto("grupo"));
    let acessivel = crate::menu_fonte::MenuFonte::Acessibilidade;
    let acessibilidade = grupo(
        crate::medido::marcar("menu_acessibilidade", grande(icone_letras("accessible", 22.0, "#1a73e8"), tr("Acessibilidade"), Some(Msg::AbrirMenuFonte(acessivel)), c.menu_fonte == Some(acessivel))),
        tr("Acessibilidade"),
    );
    vec![
        g(texto, icone_ortografia(22.0, "#1a73e8"), tr("Revisão de texto")),
        g(ferramentas, icone_buscar(22.0, "#1a73e8"), crate::localidade::texto("grupo")),
        g(comentarios, icone_comentario(22.0, "#1a73e8"), tr("Comentários")),
        g(acessibilidade, icone_letras("accessible", 22.0, "#1a73e8"), tr("Acessibilidade")),
    ]
}

pub fn exibir<'a>(c: &Contexto) -> Vec<Grupo<'a>> {
    let modos = grupo(
        row![
            grande(icone_normal(22.0, "#1a73e8"), tr("Normal"), Some(Msg::ExibirNormal), !c.classificacao),
            grande(icone_classificacao(22.0, "#1a73e8"), tr("Classificação"), Some(Msg::Classificacao), c.classificacao),
            dica(grande(icone_apresentar(22.0, "#5f6368"), tr("Modo de leitura"), Some(Msg::ModoLeitura), false), tr("Apresenta na própria janela, sem tela cheia: bom para mostrar numa reunião por vídeo. Esc sai.")),
            dica(grande(icone_lista(22.0, "#5f6368"), tr("Tópicos"), Some(Msg::Topicos), false), tr("Estrutura de tópicos: a apresentação como texto, um título por linha e o corpo com Tab.")),
            dica(grande(feather_ui::icones::icone("layout-sidebar", 22.0), tr("Slide mestre"), Some(Msg::SlideMestre), c.no_mestre), tr("O que estiver no slide mestre (logotipo, faixa, marca d'água) aparece atrás de todos os slides.")),
        ]
        .spacing(4)
        .into(),
        tr("Modos de exibição"),
    );
    let mostrar = grupo(
        row![
            column![
                pequeno(icone_painel(13.0, "#5f6368"), tr("Painel de slides"), Some(Msg::MostrarPainel), c.mostrar_painel),
                pequeno(icone_notas_painel(13.0, "#5f6368"), tr("Anotações"), Some(Msg::MostrarNotas), c.mostrar_notas),
            ]
            .spacing(2),
            column![
                pequeno(icone_grade(13.0, "#5f6368"), tr("Grade"), Some(Msg::Grade), c.grade),
                pequeno(icone_guias(13.0, "#5f6368"), tr("Guias"), Some(Msg::Guias), c.guias),
            ]
            .spacing(2),
            column![pequeno(icone_regua(13.0, "#5f6368"), tr("Régua"), Some(Msg::Regua), c.regua)].spacing(2),
        ]
        .spacing(10)
        .into(),
        tr("Mostrar"),
    );
    let zoom = grupo(
        row![
            grande(icone_zoom_menos(20.0, "#1a73e8"), tr("Menos"), Some(Msg::ZoomMenos), false),
            column![
                text(format!("{:.0} %", c.zoom * 100.0)).size(15),
                button(text("100 %").size(11)).padding([2, 8]).style(estilo_botao_pequeno(false)).on_press(Msg::ZoomReset),
            ]
            .align(Align::Center)
            .spacing(4),
            grande(icone_zoom_mais(20.0, "#1a73e8"), tr("Mais"), Some(Msg::ZoomMais), false),
            grande(icone_ajustar(20.0, "#1a73e8"), tr("Ajustar"), Some(Msg::ZoomReset), false),
        ]
        .spacing(4)
        .align(Align::Center)
        .into(),
        tr("Zoom"),
    );
    vec![
        g(modos, icone_normal(22.0, "#1a73e8"), tr("Modos de exibição")),
        g(mostrar, icone_grade(22.0, "#1a73e8"), tr("Mostrar")),
        g(zoom, icone_zoom_mais(22.0, "#1a73e8"), tr("Zoom")),
    ]
}
