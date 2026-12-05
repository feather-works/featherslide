//! O fluxograma montado direto no slide: Inserir → Fluxograma põe um fluxograma pequeno (ou converte a
//! caixa de texto selecionada, uma linha por passo) e os "+" do palco em volta do passo selecionado
//! acrescentam o próximo passo ou uma decisão, já ligados por seta. O texto de cada passo se edita na
//! própria forma; Excluir tira o passo e refaz as setas (`Sessao::selecao_excluir`).
use crate::localidade::tr;

impl crate::app::FeatherSlideApp {
    /// Inserir → Fluxograma: converte a caixa de texto selecionada ou põe Início → Passo → Fim.
    pub(crate) fn inserir_fluxograma(&mut self) {
        self.editando_id = None;
        let substituir = self.sessao.texto_para_fluxograma().and_then(|t| Some((t, *self.sessao.estado().selecao.first()?)));
        let (texto, substituir) = match substituir {
            Some((t, id)) => (t, Some(id)),
            None => (tr("Início\nPasso\nFim").to_string(), None),
        };
        let area = self.sessao.fluxograma_area(None, substituir);
        match self.sessao.fluxograma_previa(&texto, false, None, substituir, area) {
            Ok(_) => {
                self.sessao.confirmar_previa();
                self.status = tr("Fluxograma inserido. Selecione um passo e clique no + embaixo (próximo passo) ou ao lado (decisão).").into();
            }
            Err(e) => {
                let _ = self.sessao.fluxograma_cancelar();
                self.status = crate::localidade::tr_se_houver(&e).to_string();
            }
        }
    }

    /// Clicou no "+" do diagrama selecionado: o item novo entra no fim, já em edição com o texto marcado.
    pub(crate) fn diagrama_mais(&mut self) {
        self.editando_id = None;
        match self.sessao.diagrama_acrescentar(tr("Novo item")) {
            Ok(novo) => self.editar_texto_novo(novo),
            Err(e) => self.status = crate::localidade::tr_se_houver(&e).to_string(),
        }
    }

    /// Para a foto `diagrama_mais`: acrescenta um item e deixa o diagrama inteiro selecionado (o "+" à vista).
    pub(crate) fn diagrama_mais_captura(&mut self) {
        self.sessao.selecionar_tudo();
        self.diagrama_mais();
        self.editando_id = None;
        self.sessao.selecionar_tudo();
    }

    /// Entra na edição do texto da forma `novo` com tudo marcado (escrever troca o texto).
    fn editar_texto_novo(&mut self, novo: u64) {
        self.texto_edicao = self.sessao.slide().elementos.iter().find(|e| e.id == novo).map(|e| e.texto.clone()).unwrap_or_default();
        self.editando_id = Some(novo);
        self.ancora_edicao = Some(0);
        self.cursor_edicao = self.texto_edicao.len();
    }

    /// Clicou num "+" do passo `id`: o passo novo entra ligado e já em edição, com o texto marcado
    /// (escrever troca o "Novo passo").
    pub(crate) fn fluxo_mais(&mut self, id: u64, decisao: bool) {
        self.editando_id = None;
        match self.sessao.fluxograma_acrescentar(id, decisao, (tr("Novo passo"), tr("Nova decisão?"), tr("Não"))) {
            Ok(novo) => self.editar_texto_novo(novo),
            Err(e) => self.status = crate::localidade::tr_se_houver(&e).to_string(),
        }
    }
}

#[cfg(test)]
mod testes {
    use crate::app::FeatherSlideApp;

    #[test]
    fn mais_do_diagrama_acrescenta_item_em_edicao() {
        let mut app = FeatherSlideApp::default();
        app.em_tela_inicio = false;
        let _ = app.sessao.slide_novo("em_branco");
        app.sessao.diagrama_inserir(featherslide_core::diagramas::Categoria::Processos).unwrap();
        app.sessao.selecionar_tudo();
        assert!(app.sessao.diagrama_mais_visivel());
        let _ = app.update(crate::app::Mensagem::Palco(crate::palco::PalcoMensagem::DiagramaMais));
        let novo = app.editando_id.expect("o item novo já em edição");
        assert_eq!(app.sessao.slide().elementos.iter().find(|e| e.id == novo).unwrap().texto, "Novo item");
    }

    #[test]
    fn insere_no_slide_e_o_mais_acrescenta_um_passo_em_edicao() {
        let mut app = FeatherSlideApp::default();
        app.em_tela_inicio = false;
        let _ = app.sessao.slide_novo("em_branco");
        app.inserir_fluxograma();
        let passo = app.sessao.slide().elementos.iter().find(|e| e.texto == "Passo").expect("o fluxograma inicial").id;
        assert!(app.sessao.selecionar_por_id(passo));
        assert_eq!(app.sessao.fluxograma_passo_selecionado().map(|p| p.0), Some(passo), "os + aparecem");
        app.fluxo_mais(passo, true);
        let novo = app.editando_id.expect("a decisão nova já em edição");
        let e = app.sessao.slide().elementos.iter().find(|e| e.id == novo).unwrap();
        assert_eq!(e.texto, "Nova decisão?");
        assert_eq!(e.tipo, featherslide_core::modelo::Tipo::Losango);
        app.sessao.desfazer().unwrap();
        assert!(!app.sessao.slide().elementos.iter().any(|e| e.texto == "Nova decisão?"), "um Ctrl+Z tira o passo novo");
        // Botão direito → Virar: o passo selecionado fica deitado.
        let passo = app.sessao.slide().elementos.iter().find(|e| e.texto == "Passo").unwrap().id;
        assert!(app.sessao.selecionar_por_id(passo));
        let _ = app.update(crate::app::Mensagem::Faixa(crate::faixa::FaixaMensagem::FluxogramaVirar));
        assert_eq!(app.sessao.fluxograma_passo_selecionado().map(|p| p.1), Some(true));
        // Botão direito → Voltar para: Início (um laço), num passo do desfazer.
        let passo = app.sessao.slide().elementos.iter().find(|e| e.texto == "Passo").unwrap().id;
        assert!(app.sessao.selecionar_por_id(passo));
        assert_eq!(app.sessao.fluxograma_voltas(passo), vec![(0, "Início".to_string())]);
        let setas = |app: &FeatherSlideApp| app.sessao.slide().elementos.iter().filter(|e| e.dados.contains("#CON ")).count();
        let antes = setas(&app);
        let _ = app.update(crate::app::Mensagem::Faixa(crate::faixa::FaixaMensagem::FluxogramaVoltar(0)));
        assert_eq!(setas(&app), antes, "a seta do passo troca de destino (Passo → Início)");
        assert!(app.sessao.fluxograma_voltas(app.sessao.estado().selecao[0]).len() == 1);
        // Botão direito → Selecionar o fluxograma inteiro: todas as formas e setas do desenho.
        let _ = app.update(crate::app::Mensagem::Faixa(crate::faixa::FaixaMensagem::FluxogramaSelecionarTudo));
        let grupo = app.sessao.slide().elementos.iter().find(|e| e.texto == "Passo").unwrap().grupo;
        let todos = app.sessao.slide().elementos.iter().filter(|e| e.grupo == grupo).count();
        assert!(todos > 3 && app.sessao.estado().selecao.len() == todos);
    }
}
