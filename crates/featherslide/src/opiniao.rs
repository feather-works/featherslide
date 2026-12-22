//! "Enviar opinião…": o diálogo da suíte (`feather_ui::opiniao`) por cima da janela. O app só abre o
//! rascunho no e-mail ou no navegador; nada é enviado daqui.
use crate::app::{FeatherSlideApp, Mensagem};
use crate::localidade::{tr, trf};
use feather_ui::opiniao::{self, Acao, Opiniao};
use pelicano::Task;

impl FeatherSlideApp {
    pub(crate) fn abrir_opiniao(&mut self) {
        self.opiniao_aviso.clear();
        self.opiniao = Some(Opiniao::nova("FeatherSlide", env!("CARGO_PKG_VERSION"), "featherslide"));
    }

    /// Ao iniciar: conta as aberturas que chegam à tela inicial (sem arquivo) e, na décima, pergunta uma vez só.
    pub(crate) fn talvez_perguntar_opiniao(&mut self) {
        if !self.em_tela_inicio || self.config.aberturas >= opiniao::ABERTURA_DA_PERGUNTA || std::env::var_os("FEATHERSLIDE_CAPTURAR").is_some() {
            return;
        }
        if opiniao::ao_abrir(&mut self.config.aberturas) {
            self.abrir_opiniao();
        }
        self.config.gravar();
    }

    pub(crate) fn tratar_opiniao(&mut self, m: opiniao::Msg) -> Task<Mensagem> {
        let Some(o) = self.opiniao.as_mut() else { return Task::none() };
        match o.atualizar(m) {
            Acao::Nada => {}
            Acao::Fechar => self.opiniao = None,
            Acao::Copiar(t) => {
                self.opiniao_aviso = tr("Texto copiado").into();
                return Task::write_clipboard(t);
            }
            Acao::Abrir(url) => {
                let r = if cfg!(test) { Ok(()) } else { crate::app::abrir_endereco(&url).map(|_| ()) };
                self.opiniao_aviso = match r {
                    Ok(()) => tr("Rascunho aberto: confira e envie por lá. Se nada abriu, use Copiar texto.").into(),
                    Err(e) => trf("Não consegui abrir o rascunho: {}. Use Copiar texto.", &[&e]),
                };
            }
        }
        Task::none()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use pelicano::{Event, Key, Modifiers, NamedKey};

    /// Sem a configuração da pessoa, que mudaria a tela e a contagem.
    fn app() -> FeatherSlideApp {
        let mut app = FeatherSlideApp::default();
        app.config = Default::default();
        app
    }

    #[test]
    fn pergunta_uma_vez_na_decima_abertura_da_tela_inicial() {
        let mut app = app();
        for _ in 0..20 { app.talvez_perguntar_opiniao(); }
        assert_eq!(app.config.aberturas, 0, "com arquivo aberto não conta");
        app.em_tela_inicio = true;
        for n in 1..=30 {
            app.opiniao = None;
            app.talvez_perguntar_opiniao();
            assert_eq!(app.opiniao.is_some(), n == 10, "abertura {n}");
        }
    }

    #[test]
    fn abre_avisa_segura_as_teclas_e_o_esc_fecha() {
        let mut app = app();
        let _ = app.update(Mensagem::OpiniaoAbrir);
        let _ = app.view(pelicano::WindowId::MAIN);
        let _ = app.update(Mensagem::Opiniao(opiniao::Msg::Nota(2)));
        let _ = app.update(Mensagem::Opiniao(opiniao::Msg::Copiar));
        assert_eq!(app.opiniao_aviso, tr("Texto copiado"));
        let _ = app.update(Mensagem::Opiniao(opiniao::Msg::Email));
        assert_eq!(app.opiniao_aviso, tr("Rascunho aberto: confira e envie por lá. Se nada abriu, use Copiar texto."));
        let tecla = |k| Mensagem::Teclado(Event::Key { key: Key::Named(k), text: None, modifiers: Modifiers::default(), pressed: true });
        let _ = app.update(tecla(NamedKey::F5));
        assert!(app.opiniao.is_some() && !app.em_apresentacao, "F5 não começa a apresentação por baixo");
        let _ = app.update(tecla(NamedKey::Escape));
        assert!(app.opiniao.is_none());
    }

    #[test]
    fn anotacoes_de_varias_linhas_acompanham_o_slide_e_o_desfazer() {
        let mut app = app();
        let _ = app.update(Mensagem::Tique);
        app.notas_campo.set_text("Abertura\nFalar do prazo");
        let _ = app.update(Mensagem::NotasMudou);
        assert_eq!(app.sessao.slide().notas, "Abertura\nFalar do prazo");
        app.sessao.slide_novo("").unwrap();
        let _ = app.update(Mensagem::Tique);
        assert_eq!(app.notas_campo.text(), "", "o slide novo não mostra as notas do outro");
        let _ = app.sessao.desfazer();
        let _ = app.update(Mensagem::Tique);
        assert_eq!(app.notas_campo.text(), "Abertura\nFalar do prazo");
        let _ = app.sessao.desfazer();
        let _ = app.update(Mensagem::Tique);
        assert_eq!(app.notas_campo.text(), "");
    }

    /// Com eventos de verdade: a tecla só cai nas anotações depois do clique nelas, e o clique no palco a devolve.
    #[test]
    fn teclas_do_palco_nao_caem_nas_anotacoes() {
        use pelicano::{layout, MemoryClipboard, MouseButton, Point, Renderer, Size, States};
        let mut app = app();
        app.janelas.principal = Some(pelicano::WindowId::MAIN);
        let (tam, tema) = (Size::new(1280., 800.), pelicano::App::theme(&app));
        app.tamanho_janela = tam;
        let _ = app.update(Mensagem::Tique);
        let (mut r, mut estados, mut mem) = (Renderer::new(), States::default(), MemoryClipboard::default());
        let mut evento = |app: &mut FeatherSlideApp, ev: Event, onde: Point| {
            let mut msgs = Vec::new();
            {
                let v = app.view(pelicano::WindowId::MAIN);
                let n = layout(&v, tam, &mut r, &estados, &tema);
                pelicano::capture(&v, tam, 1.0, &tema, &mut r, None);
                let mut cx = pelicano::EventCx { renderer: &mut r, states: &mut estados, cursor: Some(onde), messages: &mut msgs, window: &mut Vec::new(), redraw: false, clipboard: &mut mem };
                pelicano::dispatch(&v, &n, &ev, &mut cx);
            }
            for m in msgs { let _ = app.update(m); }
        };
        let letra = |t: &str| Event::Key { key: Key::Character(t.into()), text: Some(t.into()), modifiers: Modifiers::default(), pressed: true };
        let (notas, palco) = (Point::new(600., 720.), Point::new(700., 400.));
        evento(&mut app, letra("x"), palco);
        assert_eq!(app.sessao.slide().notas, "", "sem clicar nas anotações, nada é escrito nelas");
        evento(&mut app, Event::MousePressed(MouseButton::Left), notas);
        evento(&mut app, Event::MouseReleased(MouseButton::Left), notas);
        evento(&mut app, letra("a"), notas);
        evento(&mut app, Event::Key { key: Key::Named(NamedKey::Enter), text: None, modifiers: Modifiers::default(), pressed: true }, notas);
        evento(&mut app, letra("b"), notas);
        assert_eq!(app.sessao.slide().notas, "a\nb");
        evento(&mut app, Event::MousePressed(MouseButton::Left), palco);
        evento(&mut app, Event::MouseReleased(MouseButton::Left), palco);
        evento(&mut app, letra("c"), palco);
        assert_eq!(app.sessao.slide().notas, "a\nb");
    }

    #[test]
    fn textos_da_biblioteca_traduzidos() {
        for idioma in ["en-US", "es-ES"] {
            crate::localidade::definir_na_thread(idioma);
            for t in opiniao::TEXTOS { assert_ne!(tr(t), *t, "{t} sem tradução em {idioma}"); }
        }
        crate::localidade::definir_na_thread("pt-BR");
    }
}
