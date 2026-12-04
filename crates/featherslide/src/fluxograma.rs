//! O painel do fluxograma (Inserir → Fluxograma): escreve-se um passo por linha e o slide se
//! desenha enquanto se digita (`Sessao::fluxograma_previa`). Inserir deixa o desenho como um
//! passo do desfazer; Cancelar (ou Esc) volta o slide ao que era.
use crate::app::Mensagem;
use crate::localidade::tr;
use crate::tema::*;
use pelicano::column;
use pelicano::*;

#[derive(Clone, Debug)]
pub enum Msg {
    Mudou,
    Deitado(bool),
    Exemplo,
    Inserir,
    Cancelar,
}

pub struct Estado {
    pub texto: Content,
    pub deitado: bool,
    /// O grupo do desenho no slide (depois da primeira prévia, ou o do fluxograma reaberto).
    pub grupo: Option<u32>,
    /// A caixa de texto convertida (sai do slide quando o fluxograma entra).
    pub substituir: Option<u64>,
    /// Onde desenhar, calculado ao abrir; `area_deitado` vale ao trocar de sentido (outra proporção).
    pub area: [f32; 4],
    pub deitado_ao_abrir: bool,
    pub area_livre: [f32; 4],
    /// O texto da última prévia: só redesenha quando muda.
    pub desenhado: String,
    pub erro: String,
}

/// O exemplo do botão "Exemplo" (e do painel vazio).
pub fn exemplo() -> String {
    tr("Início\nReceber pedido\nTem estoque?\n  Sim: Separar produto\n  Não: Pedir ao fornecedor\n       Esperar entrega -> Tem estoque?\nEnviar\nFim").to_string()
}

pub fn view(e: &Estado) -> Element<'_, Mensagem> {
    let sentido = |rotulo: &str, deitado: bool| {
        button(text(rotulo.to_string()).size(11))
            .padding([3, 8])
            .style(estilo_botao_pequeno(e.deitado == deitado))
            .on_press(Mensagem::Fluxograma(Msg::Deitado(deitado)))
    };
    let ajuda = column![
        text(tr("Um passo por linha. O slide se desenha enquanto você escreve.")).size(11),
        text(tr("Pergunta? vira decisão; as linhas mais para dentro abaixo dela são os caminhos (Sim: … / Não: …).")).size(11),
        text(tr("-> Nome no fim da linha volta (ou pula) para o passo com esse nome.")).size(11),
        text(tr("Início e Fim viram terminadores; /texto/ é entrada ou saída; [texto] é documento.")).size(11),
    ]
    .spacing(4);
    let erro: Element<'_, Mensagem> = if e.erro.is_empty() {
        Space::new(0.0, 0.0).into()
    } else {
        text(e.erro.clone()).size(11).color(Color::rgb8(0xd9, 0x30, 0x25)).into()
    };
    let painel = column![
        row![text(tr("Fluxograma")).size(16).width(Length::FILL), button(text(tr("Exemplo")).size(11)).padding([3, 8]).style(estilo_botao_secundario).on_press(Mensagem::Fluxograma(Msg::Exemplo))].align(Align::Center),
        container(text_editor(&e.texto).size(13.0).wrap(true).id("featherslide.fluxograma").on_change(Mensagem::Fluxograma(Msg::Mudou)))
            .height(Length::Fixed(300.0))
            .width(Length::FILL),
        erro,
        row![text(tr("Sentido")).size(11).color(COR_TEXTO_MUTED()), sentido(tr("De cima para baixo"), false), sentido(tr("Da esquerda para a direita"), true)].spacing(6).align(Align::Center),
        container(ajuda).padding(8).style(|_| Style { background: Some(Background::Color(COR_FUNDO_JANELA())), text_color: Some(COR_TEXTO_MUTED()), border: Border { color: COR_BORDA(), width: 1.0, radius: [6.0; 4] }, ..Style::default() }),
        row![
            button(text(tr("Cancelar")).size(12)).padding([6, 12]).style(estilo_botao_secundario).on_press(Mensagem::Fluxograma(Msg::Cancelar)),
            Space::new(Length::FILL, 0.0),
            button(text(tr("Inserir")).size(12)).padding([6, 14]).style(estilo_botao_primario).on_press_maybe(e.grupo.is_some().then_some(Mensagem::Fluxograma(Msg::Inserir))),
        ],
    ]
    .spacing(10);
    container(painel)
        .width(Length::Fixed(330.0))
        .height(Length::FILL)
        .padding(12)
        .style(|_| Style { background: Some(Background::Color(COR_PAINEL())), text_color: Some(COR_TEXTO()), border: Border { color: COR_BORDA(), width: 1.0, radius: [0.0; 4] }, ..Style::default() })
        .into()
}

/// O erro do leitor na língua da interface (o do salto leva o nome do passo no meio).
fn traduzir_erro(erro: &str) -> String {
    match erro.strip_prefix("Não achei o passo \"").and_then(|r| r.split_once("\" (do")) {
        Some((alvo, _)) => crate::localidade::trf("Não achei o passo \"{}\" (do \"-> {}\").", &[&alvo, &alvo]),
        None => crate::localidade::tr_se_houver(erro).to_string(),
    }
}

impl crate::app::FeatherSlideApp {
    /// Abre o painel: com um fluxograma selecionado, para editá-lo; com uma caixa de texto, para
    /// convertê-la; sem nada, com o exemplo.
    pub(crate) fn abrir_fluxograma(&mut self) -> Task<Mensagem> {
        self.editando_id = None;
        let (texto, deitado, grupo, substituir) = if let Some((t, d, g)) = self.sessao.fluxograma_da_selecao() {
            (t, d, Some(g), None)
        } else if let Some(t) = self.sessao.texto_para_fluxograma() {
            (t, false, None, self.sessao.estado().selecao.first().copied())
        } else {
            (exemplo(), false, None, None)
        };
        let area = self.sessao.fluxograma_area(grupo, substituir);
        let area_livre = self.sessao.fluxograma_area(None, None);
        self.fluxograma = Some(Estado { texto: Content::with_text(&texto), deitado, grupo, substituir, area, deitado_ao_abrir: deitado, area_livre, desenhado: String::new(), erro: String::new() });
        self.atualizar_fluxograma();
        Task::focus("featherslide.fluxograma")
    }

    fn atualizar_fluxograma(&mut self) {
        let Some(e) = &mut self.fluxograma else { return };
        let texto = e.texto.text();
        if texto == e.desenhado {
            return;
        }
        // Trocou o sentido de um desenho que já existia: a área dele tem a proporção errada.
        let area = if e.deitado == e.deitado_ao_abrir { e.area } else { e.area_livre };
        match self.sessao.fluxograma_previa(&texto, e.deitado, e.grupo, e.substituir, area) {
            Ok(g) => {
                e.grupo = Some(g);
                e.erro.clear();
                e.desenhado = texto;
            }
            // O desenho anterior fica no slide; o painel diz o que falta.
            Err(erro) => e.erro = traduzir_erro(&erro),
        }
    }

    pub(crate) fn tratar_fluxograma(&mut self, msg: Msg) -> Task<Mensagem> {
        match msg {
            Msg::Mudou => self.atualizar_fluxograma(),
            Msg::Deitado(d) => {
                if let Some(e) = &mut self.fluxograma {
                    e.deitado = d;
                    e.desenhado.clear();
                }
                self.atualizar_fluxograma();
            }
            Msg::Exemplo => {
                if let Some(e) = &mut self.fluxograma {
                    e.texto.set_text(&exemplo());
                }
                self.atualizar_fluxograma();
            }
            Msg::Inserir => {
                self.sessao.confirmar_previa();
                self.fluxograma = None;
                self.status = tr("Fluxograma inserido. Para mudar, selecione-o e clique em Fluxograma de novo. Ctrl+Z desfaz.").into();
            }
            Msg::Cancelar => self.fechar_fluxograma(),
        }
        Task::none()
    }

    /// Fecha sem inserir: o slide volta ao que era antes do painel.
    pub(crate) fn fechar_fluxograma(&mut self) {
        if self.fluxograma.take().is_some_and(|e| e.grupo.is_some()) {
            self.sessao.fluxograma_cancelar();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::app::FeatherSlideApp;

    #[test]
    fn desenha_enquanto_escreve_insere_e_cancela() {
        let mut app = FeatherSlideApp::default();
        app.em_tela_inicio = false;
        let antes = app.sessao.slide().elementos.len();
        let _ = app.abrir_fluxograma();
        let n = app.sessao.slide().elementos.len();
        assert!(n > antes + 8, "o exemplo já aparece no slide");
        app.fluxograma.as_mut().unwrap().texto.set_text("A\nB -> Nada");
        let _ = app.tratar_fluxograma(Msg::Mudou);
        assert!(!app.fluxograma.as_ref().unwrap().erro.is_empty(), "o erro aparece no painel");
        assert!(app.fluxograma.as_ref().unwrap().erro.contains("\"Nada\""), "o nome do passo passa pela tradução");
        assert_eq!(app.sessao.slide().elementos.len(), n, "o desenho anterior fica");
        let _ = app.tratar_fluxograma(Msg::Cancelar);
        assert_eq!(app.sessao.slide().elementos.len(), antes, "cancelar devolve o slide");
        let _ = app.abrir_fluxograma();
        let _ = app.tratar_fluxograma(Msg::Deitado(true));
        let _ = app.tratar_fluxograma(Msg::Inserir);
        assert!(app.fluxograma.is_none());
        // Selecionado, reabre com o mesmo texto e sentido.
        let _ = app.abrir_fluxograma();
        let e = app.fluxograma.as_ref().unwrap();
        assert!(e.deitado && e.texto.text() == exemplo() && e.grupo.is_some());
        let _ = app.tratar_fluxograma(Msg::Cancelar);
        app.sessao.desfazer().unwrap();
        assert_eq!(app.sessao.slide().elementos.len(), antes, "um Ctrl+Z tira o fluxograma");
    }
}
