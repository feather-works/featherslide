//! Imprimir (Ctrl+P): escolhe a impressora, as cópias e o que imprimir; o PDF do motor
//! (`featherslide-io::pdf`) vai para o CUPS (`lp`) no Linux e no macOS. No Windows não há `lp`:
//! o PDF abre no leitor do sistema, de onde se imprime. Tudo local, nada sai da máquina.

use crate::localidade::tr;
use std::path::Path;
use std::process::Command;

use pelicano::*;
use pelicano::column;

use crate::app::Mensagem;
use crate::tema::*;

#[derive(Debug, Clone)]
pub enum ImprMsg {
    Impressora(usize),
    /// "Salvar como PDF": em vez da impressora, grava um arquivo.
    Pdf,
    Copias(i32),
    SoAtual(bool),
    /// Só os slides marcados no painel (aparece com dois ou mais marcados).
    Selecionados,
    /// Imprimir também os slides ocultos.
    Ocultos(bool),
    /// `None` = os slides, um por página; senão folheto ou anotações em A4.
    Modo(Option<featherslide_core::folhetos::Modo>),
    Confirmar,
    Cancelar,
}

pub struct Impressao {
    pub impressoras: Vec<String>,
    pub escolhida: usize,
    /// Salvar como PDF no lugar de imprimir (sempre disponível; já vem marcado quando não há impressora).
    pub pdf: bool,
    pub copias: u32,
    pub so_atual: bool,
    pub selecionados: bool,
    pub ocultos: bool,
    pub modo: Option<featherslide_core::folhetos::Modo>,
    pub enviando: bool,
}

impl Impressao {
    pub fn nova() -> Self {
        let (impressoras, escolhida) = listar();
        let pdf = impressoras.is_empty();
        Self { impressoras, escolhida, pdf, copias: 1, so_atual: false, selecionados: false, ocultos: false, modo: None, enviando: false }
    }

    /// A impressora escolhida; `None` se for "Salvar como PDF".
    pub fn impressora(&self) -> Option<&str> {
        if self.pdf {
            return None;
        }
        self.impressoras.get(self.escolhida).map(String::as_str)
    }
}

/// As impressoras do sistema e o índice da padrão. Vazio onde não há CUPS (Windows).
fn listar() -> (Vec<String>, usize) {
    if cfg!(target_os = "windows") {
        return (Vec::new(), 0);
    }
    let saida = |args: &[&str]| Command::new("lpstat").args(args).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let nomes: Vec<String> = saida(&["-e"]).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    let padrao = saida(&["-d"]).rsplit(':').next().map(|s| s.trim().to_string()).unwrap_or_default();
    let indice = nomes.iter().position(|n| *n == padrao).unwrap_or(0);
    (nomes, indice)
}

/// Manda o PDF para a impressora. Devolve a mensagem para a barra de status.
pub fn enviar(arquivo: &Path, impressora: Option<&str>, copias: u32) -> Result<String, String> {
    if cfg!(target_os = "windows") {
        Command::new("rundll32").arg("url.dll,FileProtocolHandler").arg(arquivo).spawn().map_err(|e| e.to_string())?;
        return Ok(tr("PDF aberto no leitor do sistema: imprima por lá (Ctrl+P).").into());
    }
    let impressora = impressora.ok_or(tr("Nenhuma impressora encontrada. Dá para exportar como PDF e imprimir de outro lugar."))?;
    let saida = Command::new("lp").arg("-d").arg(impressora).arg("-n").arg(copias.to_string()).args(["-o", "fit-to-page"]).arg(arquivo).output().map_err(|e| crate::localidade::trf("Não consegui chamar o lp: {}", &[&e]))?;
    if saida.status.success() {
        Ok(crate::localidade::trf("Enviado para a impressora {}.", &[&impressora]))
    } else {
        Err(crate::localidade::trf("A impressora recusou: {}", &[&(String::from_utf8_lossy(&saida.stderr).trim())]))
    }
}

fn botao<'a>(rotulo: &str, msg: Option<ImprMsg>, primario: bool) -> Element<'a, ImprMsg> {
    let b = button(text(rotulo.to_string()).size(12.5)).padding([5, 12]).on_press_maybe(msg);
    if primario { b.style(estilo_botao_primario).into() } else { b.style(estilo_botao_secundario).into() }
}

fn opcao<'a>(rotulo: &str, ativa: bool, msg: ImprMsg) -> Element<'a, ImprMsg> {
    button(text(rotulo.to_string()).size(12.5)).padding([5, 11]).style(estilo_botao_pequeno(ativa)).on_press(msg).into()
}

/// A caixa por cima do editor.
pub fn sobrepor<'a>(base: Element<'a, Mensagem>, i: &'a Impressao, tem_oculto: bool, marcados: usize, largura_janela: f32) -> Element<'a, Mensagem> {
    let fundo = mouse_area(Space::new(Length::FILL, Length::FILL));
    let largura = 380.0;
    let mut impressoras = column![].spacing(3);
    impressoras = impressoras.push(opcao(tr("Salvar como PDF"), i.pdf, ImprMsg::Pdf));
    for (n, nome) in i.impressoras.iter().enumerate() {
        impressoras = impressoras.push(opcao(nome, !i.pdf && n == i.escolhida, ImprMsg::Impressora(n)));
    }
    if i.impressoras.is_empty() {
        impressoras = impressoras.push(text(tr("Nenhuma impressora encontrada neste computador.")).size(11.5).color(COR_TEXTO_MUTED()));
    }
    let pode_enviar = !i.enviando;
    let mut quais = row![opcao(tr("Todos os slides"), !i.so_atual && !(i.selecionados && marcados > 1), ImprMsg::SoAtual(false)), opcao(tr("Só o slide atual"), i.so_atual, ImprMsg::SoAtual(true))].spacing(4);
    if marcados > 1 {
        quais = quais.push(opcao(tr("Slides selecionados"), i.selecionados && !i.so_atual, ImprMsg::Selecionados));
    }
    let ocultos: Element<'a, ImprMsg> = if tem_oculto && !i.so_atual {
        opcao(tr("Incluir slides ocultos"), i.ocultos, ImprMsg::Ocultos(!i.ocultos)).into()
    } else {
        Space::new(0.0, 0.0).into()
    };
    let corpo = column![
        text(tr("Imprimir")).size(14),
        text(tr("Impressora")).size(11).color(COR_TEXTO_MUTED()),
        impressoras,
        text(tr("O que imprimir")).size(11).color(COR_TEXTO_MUTED()),
        quais,
        ocultos,
        text(tr("Layout da página")).size(11).color(COR_TEXTO_MUTED()),
        {
            use featherslide_core::folhetos::Modo;
            let m = |rotulo: &str, modo: Option<Modo>| opcao(rotulo, i.modo == modo, ImprMsg::Modo(modo));
            column![
                row![m(tr("Slides"), None), m(tr("Anotações"), Some(Modo::Anotacoes))].spacing(4),
                row![
                    text(tr("Folheto:")).size(12),
                    m("2", Some(Modo::Folheto(2))), m("3", Some(Modo::Folheto(3))), m("4", Some(Modo::Folheto(4))),
                    m("6", Some(Modo::Folheto(6))), m("9", Some(Modo::Folheto(9))),
                ].spacing(4).align(Align::Center),
            ].spacing(4)
        },
        row![
            text(if i.pdf { "" } else { tr("Cópias") }).size(12.5),
            botao("-", (!i.pdf).then_some(ImprMsg::Copias(-1)), false),
            text(if i.pdf { String::new() } else { i.copias.to_string() }).size(13),
            botao("+", (!i.pdf).then_some(ImprMsg::Copias(1)), false),
            Space::new(Length::FILL, Length::Shrink),
            botao(tr("Cancelar"), Some(ImprMsg::Cancelar), false),
            botao(if i.enviando { tr("Enviando…") } else if i.pdf { tr("Salvar PDF…") } else { tr("Imprimir") }, pode_enviar.then_some(ImprMsg::Confirmar), true),
        ]
        .spacing(8)
        .align(Align::Center),
    ]
    .spacing(8);
    let caixa = container(corpo)
        .width(Length::Fixed(largura))
        .padding(14)
        .style(|_| Style {
            background: Some(Background::Color(COR_PAINEL())),
            text_color: Some(COR_TEXTO()),
            border: Border { color: COR_BORDA(), width: 1.0, radius: [8.0; 4] },
            shadow: Some(Shadow { color: Color::rgb8(0, 0, 0).alpha(0.3), offset: Point::new(0.0, 6.0), blur: 18.0 }),
            ..Default::default()
        });
    let esquerda = ((largura_janela - largura) / 2.0).max(8.0);
    let painel = container(Element::from(caixa).map(Mensagem::Imprimir)).padding(Padding { top: 150.0, left: esquerda, right: 0.0, bottom: 0.0 });
    stack![base, fundo, painel].into()
}
