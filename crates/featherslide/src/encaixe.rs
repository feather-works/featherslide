//! Os grupos da faixa lado a lado, sem rolagem: o que não cabe na largura vira um botão com o nome dele
//! e uma setinha, que abre o grupo por baixo da faixa (como no PowerPoint e no FeatherCAD).

use std::cell::RefCell;

use pelicano::{button, column, container, mouse_area, opaque, row, stack, text, vertical_rule, Space};
use pelicano::{Align, Border, Captured, DrawCx, Element, Event, EventCx, LayoutCx, Length, Limits, Node, Padding, Point, Rect, Size, Style, SvgView, Widget};

use crate::app::Mensagem;
use crate::faixa::FaixaMensagem;
use crate::tema::*;

pub struct Grupo<'a> {
    pub inteiro: Element<'a, FaixaMensagem>,
    pub nome: &'static str,
    pub icone: SvgView,
    /// O grupo do elemento selecionado: é recolhido só depois dos outros.
    pub do_selecionado: bool,
}

pub fn g<'a>(inteiro: Element<'a, FaixaMensagem>, icone: SvgView, nome: &'static str) -> Grupo<'a> {
    Grupo { inteiro, nome, icone, do_selecionado: false }
}

/// Os nomes com que cada botão recolhido anota onde ficou (`medido`).
const LUGARES: [&str; 12] = ["grupo0", "grupo1", "grupo2", "grupo3", "grupo4", "grupo5", "grupo6", "grupo7", "grupo8", "grupo9", "grupo10", "grupo11"];

fn recolhido<'a>(i: usize, icone: SvgView, nome: &'static str) -> Element<'a, FaixaMensagem> {
    let rotulo = row![text(nome).size(11).no_wrap(), crate::icones::icone_seta_baixo(9.0, "#5f6368")].spacing(3).align(Align::Center);
    let abrir = button(column![icone, rotulo].spacing(3).align(Align::Center)).padding([4, 8]).style(estilo_botao_grande(false)).on_press(FaixaMensagem::GrupoAbrir(Some(i)));
    let abrir = crate::medido::marcar(LUGARES[i.min(LUGARES.len() - 1)], abrir);
    row![container(abrir).height(Length::FILL).align_y(Align::Center).padding([0, 2]), vertical_rule(1.0).color(COR_BORDA())].into()
}

struct Encaixe<'a> {
    /// (inteiro, recolhido, do selecionado)
    grupos: Vec<(Element<'a, FaixaMensagem>, Element<'a, FaixaMensagem>, bool)>,
    recolhidos: RefCell<Vec<bool>>,
    altura: f32,
    espaco: f32,
}

pub fn encaixar<'a>(grupos: Vec<Grupo<'a>>, altura: f32, espaco: f32) -> Element<'a, FaixaMensagem> {
    let grupos = grupos.into_iter().enumerate().map(|(i, x)| (x.inteiro, recolhido(i, x.icone, x.nome), x.do_selecionado)).collect();
    Element::new(Encaixe { grupos, recolhidos: RefCell::default(), altura, espaco })
}

impl Encaixe<'_> {
    fn a_vista(&self) -> Vec<&dyn Widget<FaixaMensagem>> {
        self.grupos.iter().zip(&*self.recolhidos.borrow()).map(|((i, r, _), recolhido)| if *recolhido { r.widget() } else { i.widget() }).collect()
    }
}

impl Widget<FaixaMensagem> for Encaixe<'_> {
    fn size(&self) -> (Length, Length) {
        (Length::FILL, Length::Fixed(self.altura))
    }
    fn layout(&self, cx: &mut LayoutCx, l: Limits) -> Node {
        let livre = Limits::new(Size::new(f32::INFINITY, self.altura));
        let mut nos: Vec<Node> = self.grupos.iter().enumerate().map(|(i, p)| cx.child(i * 2, &p.0, livre)).collect();
        let mut recolhidos = vec![false; nos.len()];
        let mut largura = nos.iter().map(|n| n.size().width).sum::<f32>() + self.espaco * nos.len().saturating_sub(1) as f32;
        // Da direita para a esquerda; os do elemento selecionado por último.
        let ordem = [false, true].into_iter().flat_map(|s| (0..self.grupos.len()).rev().filter(move |i| self.grupos[*i].2 == s));
        for i in ordem {
            if largura <= l.max.width {
                break;
            }
            let no = cx.child(i * 2 + 1, &self.grupos[i].1, livre);
            let ganho = nos[i].size().width - no.size().width;
            // Grupo de um botão só não ganha nada recolhido.
            if ganho > 0.0 {
                largura -= ganho;
                nos[i] = no;
                recolhidos[i] = true;
            }
        }
        // Recolher um grupo largo pode sobrar lugar: volta a abrir, da esquerda, o que ainda couber.
        for i in 0..nos.len() {
            if recolhidos[i] {
                let no = cx.child(i * 2, &self.grupos[i].0, livre);
                let falta = no.size().width - nos[i].size().width;
                if largura + falta <= l.max.width {
                    largura += falta;
                    nos[i] = no;
                    recolhidos[i] = false;
                }
            }
        }
        let mut x = 0.0;
        for n in &mut nos {
            n.place(Point::new(x, 0.0));
            x += n.size().width + self.espaco;
        }
        *self.recolhidos.borrow_mut() = recolhidos;
        Node { rect: Rect::new(Point::ORIGIN, Size::new(l.max.width, self.altura)), key: cx.key(), children: nos, ..Default::default() }
    }
    fn draw(&self, n: &Node, cx: &mut DrawCx) {
        for (w, no) in self.a_vista().into_iter().zip(&n.children) {
            w.draw(no, cx);
        }
    }
    fn event(&self, n: &Node, ev: &Event, cx: &mut EventCx<FaixaMensagem>) -> Captured {
        if self.a_vista().into_iter().zip(&n.children).any(|(w, no)| w.event(no, ev, cx) == Captured::Yes) { Captured::Yes } else { Captured::No }
    }
}

/// O grupo recolhido `i` por cima da tela, embaixo do botão dele. Clicar fora fecha.
pub fn abrir<'a>(base: Element<'a, Mensagem>, grupo: Element<'a, Mensagem>, i: usize, janela: Size) -> Element<'a, Mensagem> {
    let Some(lugar) = LUGARES.get(i).and_then(|n| crate::medido::posicao(n)) else { return base };
    let caixa = container(grupo).style(|_| Style::default().background(COR_PAINEL_FAIXA()).border(Border::rounded(6.0).color(COR_BORDA(), 1.0)));
    // Na metade direita alinha pela direita do botão, para não sair da janela.
    let direita = lugar.x + lugar.width / 2.0 > janela.width / 2.0;
    let (left, right) = if direita { (0.0, (janela.width - lugar.x - lugar.width).max(0.0)) } else { (lugar.x, 0.0) };
    let solto = container(opaque(caixa)).width(Length::FILL).align_x(if direita { Align::End } else { Align::Start })
        .padding(Padding { top: lugar.y + lugar.height + 4.0, left, right, bottom: 0.0 });
    let fundo = mouse_area(Space::new(Length::FILL, Length::FILL)).on_press(Mensagem::Faixa(FaixaMensagem::GrupoAbrir(None)));
    stack![base, fundo, solto].into()
}

/// Mensagens que abrem outra janela ou põem algo no slide: o grupo aberto sai da frente. As de
/// ajuste (mais, menos, cor, efeito) deixam o grupo aberto para o próximo clique.
pub fn fecha_o_grupo(m: &FaixaMensagem) -> bool {
    use FaixaMensagem as F;
    matches!(m, F::TrocarAba(_) | F::AbrirFiguras(_) | F::AbrirSimbolos | F::AbrirMenuFonte(_) | F::AbrirGaleria(_) | F::AbrirSeletorCor(_)
        | F::LinkAbrir | F::ComentarioAbrir | F::OrtografiaAbrir | F::FerramentasTexto(_) | F::ConfiguracaoSlide | F::PainelSelecao | F::PersonalizadasAbrir | F::Topicos
        | F::Inserir(_) | F::InserirImagem | F::InserirMidia(_) | F::InserirSvg | F::InserirTabela(..) | F::InserirEquacao(_) | F::InserirWordArt | F::InserirDataHora
        | F::InserirNumeroSlide | F::Fluxograma | F::DiagramaEditar | F::EditarDadosGrafico | F::ExportarSvg | F::ExportarGraficoSvg | F::ImagemSubstituir
        | F::Apresentar | F::ApresentarDoAtual | F::ApresentarComNotas | F::Ensaiar | F::ModoLeitura | F::Localizar | F::Substituir)
}
