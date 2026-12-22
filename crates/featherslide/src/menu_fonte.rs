//! Os menus suspensos do grupo Fonte (Maiúsculas e minúsculas, Espaçamento entre
//! letras): um botão com ícone na faixa abre, logo embaixo dele, uma lista com a
//! prévia de cada opção, no mesmo padrão flutuante do seletor de cor.
use crate::localidade::tr;
use pelicano::{button, column, container, mouse_area, row, text, Space};
use pelicano::{Align, Background, Border, Color, Element, Length, Point, Shadow, Style};

use featherslide_core::texto_formato::Caixa;

use crate::app::Mensagem;
use crate::faixa::FaixaMensagem;
use crate::icones::{icone_check, icone_letras, icone_seta_baixo, icone_sublinhado_duplo, icone_tachado_duplo};
use crate::tema::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuFonte {
    Caixa,
    Espacamento,
    /// Sublinhado e tachado duplos.
    Tracos,
    /// Entrelinha, colunas, espaço entre parágrafos e recuos (grupo Parágrafo).
    Paragrafo,
    /// Design → Substituir fonte: troca uma família em todos os slides.
    Substituir,
    /// Revisão → Acessibilidade: a lista de avisos.
    Acessibilidade,
}

impl MenuFonte {
    fn ancora(self) -> &'static str {
        match self {
            MenuFonte::Caixa => "menu_caixa",
            MenuFonte::Espacamento => "menu_espacamento",
            MenuFonte::Tracos => "menu_tracos",
            MenuFonte::Paragrafo => "menu_paragrafo",
            MenuFonte::Substituir => "menu_substituir_fonte",
            MenuFonte::Acessibilidade => "menu_acessibilidade",
        }
    }
}

/// Os níveis do espaçamento entre letras, em pontos.
pub const ESPACAMENTOS: [(&str, f32); 5] = [
    ("Muito justo", -2.0),
    ("Justo", -1.0),
    ("Normal", 0.0),
    ("Amplo", 2.0),
    ("Muito amplo", 4.0),
];

fn icone_da_caixa(c: Caixa) -> &'static str {
    match c {
        Caixa::Frase => "letter-case",
        Caixa::Minusculas => "letter-case-lower",
        Caixa::Maiusculas => "letter-case-upper",
        Caixa::CadaPalavra => "letter-case",
        Caixa::Alternar => "letter-case-toggle",
    }
}

/// O botão da faixa: ícone + seta, azul quando o menu está aberto.
pub fn botao<'a>(menu: MenuFonte, aberto: bool, ligado: bool) -> Element<'a, FaixaMensagem> {
    let cor = if aberto { "#1a73e8" } else { "#5f6368" };
    let (icone, dica) = match menu {
        MenuFonte::Caixa => (icone_letras("letter-case", 15.0, cor), tr("Maiúsculas e minúsculas")),
        MenuFonte::Espacamento => (icone_letras("letter-spacing", 15.0, cor), tr("Espaçamento entre letras")),
        MenuFonte::Tracos => (icone_sublinhado_duplo(14.0, cor), tr("Sublinhado e tachado duplos")),
        MenuFonte::Paragrafo => (icone_letras("line-height", 15.0, cor), tr("Espaçamento e recuo do parágrafo")),
        MenuFonte::Substituir => (icone_letras("typography", 15.0, cor), tr("Trocar uma fonte em todos os slides")),
        MenuFonte::Acessibilidade => (icone_letras("accessible", 15.0, cor), tr("Verificar acessibilidade")),
    };
    let b = button(
        row![icone, icone_seta_baixo(9.0, "#5f6368")]
            .spacing(2)
            .align(Align::Center),
    )
    .padding([3, 5])
    .style(estilo_botao_pequeno(aberto))
    .on_press_maybe(ligado.then_some(FaixaMensagem::AbrirMenuFonte(menu)));
    crate::medido::marcar(menu.ancora(), feather_ui::formatacao::dica(b, dica))
}

/// Uma linha do menu: ícone (ou espaço), a prévia e a marca da opção atual.
fn item<'a>(icone: Option<Element<'a, FaixaMensagem>>, rotulo: String, atual: bool, msg: FaixaMensagem) -> Element<'a, FaixaMensagem> {
    let icone = icone.unwrap_or_else(|| Space::new(16.0, 0.0).into());
    let marca: Element<'a, FaixaMensagem> = if atual { icone_check(14.0, "#1a73e8").into() } else { Space::new(14.0, 0.0).into() };
    button(row![icone, text(rotulo).size(13), Space::new(Length::FILL, 0.0), marca].spacing(10).align(Align::Center))
        .width(Length::FILL)
        .padding([6, 10])
        .style(estilo_botao_pequeno(false))
        .on_press(msg)
        .into()
}

fn secao<'a>(titulo: &str) -> Element<'a, FaixaMensagem> {
    container(text(titulo.to_string()).size(11).color(COR_TEXTO_MUTED())).padding(pelicano::Padding { top: 6.0, right: 10.0, bottom: 2.0, left: 10.0 }).into()
}

/// As opções do menu Parágrafo: entrelinha, colunas, espaço entre parágrafos e recuos (prontos).
fn itens_paragrafo<'a>(f: Option<&featherslide_core::sessao::Formato>) -> Vec<Element<'a, FaixaMensagem>> {
    use featherslide_core::Formatacao as F;
    let entrelinha = f.map_or(1.2, |f| f.entrelinha);
    let colunas = f.map_or(1, |f| f.colunas);
    let par = f.map_or_else(Default::default, |f| f.paragrafo);
    let mut v = vec![secao(tr("Espaçamento entre linhas"))];
    // A entrelinha guardada é 1,2 × o "simples" do PowerPoint (o mesmo fator do .pptx).
    let base = featherslide_core::quadro::ENTRELINHA;
    for m in [1.0, 1.15, 1.5, 2.0] {
        v.push(item(None, format!("{m}"), (entrelinha - m * base).abs() < 0.01, FaixaMensagem::FormatarDoMenu(F::Entrelinha(m * base))));
    }
    v.push(secao(tr("Colunas")));
    for c in [1u8, 2] {
        v.push(item(None, crate::localidade::trf("{} coluna(s)", &[&c]), colunas == c, FaixaMensagem::FormatarDoMenu(F::Colunas(c))));
    }
    v.push(secao(tr("Espaço entre parágrafos")));
    for pt in [0.0, 6.0, 12.0, 18.0] {
        let novo = featherslide_core::modelo::Paragrafo { antes: pt / 2.0, depois: pt / 2.0, ..par };
        v.push(item(None, format!("{pt} pt"), (par.antes + par.depois - pt).abs() < 0.01, FaixaMensagem::FormatarDoMenu(F::Paragrafo(novo))));
    }
    v.push(secao(tr("Recuo")));
    let recuos = [
        (tr("Nenhum"), 0.0, 0.0),
        (tr("Primeira linha (1,27 cm)"), 0.0, 36.0),
        (tr("Deslocado (1,27 cm)"), 36.0, -36.0),
        (tr("Todo o parágrafo (1,27 cm)"), 36.0, 0.0),
    ];
    for (nome, recuo, primeira) in recuos {
        let novo = featherslide_core::modelo::Paragrafo { recuo, primeira_linha: primeira, ..par };
        let atual = (par.recuo - recuo).abs() < 0.01 && (par.primeira_linha - primeira).abs() < 0.01;
        v.push(item(None, nome.to_string(), atual, FaixaMensagem::FormatarDoMenu(F::Paragrafo(novo))));
    }
    v
}

/// As opções de Substituir fonte: as fontes usadas (marca a que vai sair) e as que podem entrar.
fn itens_substituir<'a>(usadas: &[String], de: &str) -> Vec<Element<'a, FaixaMensagem>> {
    let mut v = vec![secao(tr("Trocar a fonte"))];
    if usadas.is_empty() {
        v.push(secao(tr("Nenhuma caixa escolheu uma fonte.")));
        return v;
    }
    for f in usadas {
        v.push(item(None, f.clone(), f.eq_ignore_ascii_case(de), FaixaMensagem::FonteSubstituirDe(f.clone())));
    }
    v.push(secao(tr("Por")));
    // Todas as fontes do PC: a lista rola numa altura fixa.
    let por: Vec<Element<'a, FaixaMensagem>> = crate::faixa::fontes_do_sistema()
        .iter()
        .filter(|f| !f.eq_ignore_ascii_case(de))
        .map(|f| item(None, (*f).to_string(), false, FaixaMensagem::FonteSubstituirPor((*f).to_string())))
        .collect();
    v.push(
        container(pelicano::scrollable(column(por).spacing(1)).scrollbar_width(8).scrollbar_track(COR_TRILHO_ROLAGEM()).scrollbar_color(COR_POLEGAR_ROLAGEM()))
            .height(Length::Fixed(300.0))
            .into(),
    );
    v
}

/// Os avisos de acessibilidade: cada um leva ao slide (e seleciona o elemento). No máximo 12; o resto é contado.
fn itens_acessibilidade<'a>(avisos: &[featherslide_core::acessibilidade::Aviso]) -> Vec<Element<'a, FaixaMensagem>> {
    use featherslide_core::acessibilidade::Problema;
    use crate::localidade::trf;
    if avisos.is_empty() {
        return vec![secao(tr("Nada a corrigir."))];
    }
    let mut v: Vec<Element<'a, FaixaMensagem>> = avisos
        .iter()
        .take(12)
        .map(|a| {
            let o_que = match a.problema {
                Problema::SemTitulo => tr("slide sem título").to_string(),
                Problema::SemTextoAlternativo => tr("imagem sem texto alternativo").to_string(),
                Problema::Contraste(r) => trf("texto com pouco contraste ({}:1)", &[&format!("{r:.1}")]),
            };
            let rotulo = trf("Slide {}: {}", &[&(a.slide + 1), &o_que]);
            item(None, rotulo, false, FaixaMensagem::AcessibilidadeIr(a.slide, a.elemento))
        })
        .collect();
    if avisos.len() > 12 {
        v.push(secao(&trf("e mais {}", &[&(avisos.len() - 12)])));
    }
    v
}

/// `substituir`: as fontes usadas no documento e a escolhida para sair (menu Substituir fonte).
#[allow(clippy::too_many_arguments)]
pub fn sobrepor<'a>(base: Element<'a, Mensagem>, menu: MenuFonte, espacamento_atual: f32, duplos: (bool, bool), formato: Option<&featherslide_core::sessao::Formato>, substituir: (&[String], &str), avisos: &[featherslide_core::acessibilidade::Aviso], janela: pelicano::Size) -> Element<'a, Mensagem> {
    let largura: f32 = if menu == MenuFonte::Acessibilidade { 360.0 } else { 250.0 };
    let (esquerda, topo) = crate::medido::ancora(menu.ancora(), largura, janela.width, (420.0, 128.0));
    let (titulo, itens): (&str, Vec<Element<'a, FaixaMensagem>>) = match menu {
        MenuFonte::Caixa => (
            tr("Maiúsculas e minúsculas"),
            Caixa::TODAS
                .iter()
                .map(|&c| {
                    let rotulo = match c {
                        Caixa::Frase => tr("Primeira letra da frase.").to_string(),
                        _ => c.rotulo().to_string(),
                    };
                    item(Some(icone_letras(icone_da_caixa(c), 16.0, "#5f6368").into()), rotulo, false, FaixaMensagem::Caixa(c))
                })
                .collect(),
        ),
        MenuFonte::Espacamento => (
            tr("Espaçamento entre letras"),
            ESPACAMENTOS
                .iter()
                .map(|&(nome, pt)| {
                    let valor = if pt == 0.0 { "0 pt".to_string() } else { format!("{pt:+} pt") };
                    item(None, format!("{}  ({valor})", tr(nome)), (espacamento_atual - pt).abs() < 0.01, FaixaMensagem::EspacamentoLetras(pt))
                })
                .collect(),
        ),
        MenuFonte::Paragrafo => (tr("Parágrafo"), itens_paragrafo(formato)),
        MenuFonte::Substituir => (tr("Substituir fonte"), itens_substituir(substituir.0, substituir.1)),
        MenuFonte::Acessibilidade => (tr("Verificar acessibilidade"), itens_acessibilidade(avisos)),
        MenuFonte::Tracos => (
            tr("Traço duplo"),
            vec![
                item(Some(icone_sublinhado_duplo(16.0, "#5f6368").into()), tr("Sublinhado duplo").into(), duplos.0, FaixaMensagem::SublinhadoDuplo),
                item(Some(icone_tachado_duplo(16.0, "#5f6368").into()), tr("Tachado duplo").into(), duplos.1, FaixaMensagem::TachadoDuplo),
            ],
        ),
    };
    let conteudo = column![text(titulo).size(11).color(COR_TEXTO_MUTED())].push(column(itens).spacing(1)).spacing(6)
        .padding(pelicano::Padding { right: if menu == MenuFonte::Paragrafo { 12.0 } else { 0.0 }, ..Default::default() });
    let painel = container(pelicano::scrollable(Element::from(conteudo).map(Mensagem::Faixa)).height(Length::Shrink).scrollbar_width(10).scrollbar_track(COR_TRILHO_ROLAGEM()).scrollbar_color(COR_POLEGAR_ROLAGEM()))
        .max_height((janela.height - topo - 12.0).max(120.0))
        .padding(8)
        .width(Length::Fixed(largura))
        .style(|_| Style {
            background: Some(Background::Color(COR_PAINEL())),
            text_color: Some(COR_TEXTO()),
            border: Border { color: COR_BORDA(), width: 1.0, radius: [10.0; 4] },
            shadow: Some(Shadow { color: Color::rgb8(0, 0, 0).alpha(0.3), offset: Point::new(0.0, 6.0), blur: 18.0 }), ..Style::default() });
    let sobreposto = container(painel).padding(pelicano::Padding { top: topo, left: esquerda, right: 0.0, bottom: 0.0 });
    let fundo = mouse_area(Space::new(Length::FILL, Length::FILL)).on_press(Mensagem::Faixa(FaixaMensagem::FecharMenuFonte));
    pelicano::stack![base, fundo, sobreposto].into()
}
