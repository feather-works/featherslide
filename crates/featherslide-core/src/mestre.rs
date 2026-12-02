//! O slide mestre: elementos que aparecem atrás dos de todos os slides (o logotipo, a faixa da
//! empresa). Abrir o mestre põe o editor nele: `slide()` passa a ser o mestre e tudo o que edita
//! um slide (inserir, formatar, mover, desfazer) vale para ele. A lista de slides não muda
//! enquanto ele está aberto.

use crate::modelo::{Slide, Transicao};
use crate::sessao::Sessao;

/// O layout que marca o mestre (o `.fsdz` o grava como uma linha a mais de slides).
pub const LAYOUT_MESTRE: &str = "__mestre__";

impl Sessao {
    /// Põe o editor no slide mestre (cria um vazio na primeira vez).
    pub fn mestre_abrir(&mut self) {
        if self.ap.mestre.is_none() {
            let id = self.ap.novo_id();
            self.ap.mestre = Some(Slide {
                id, layout: LAYOUT_MESTRE.into(), fundo: String::new(), fundo_config: Default::default(), ocultar_mestre: false,
                elementos: Vec::new(), notas: String::new(), oculto: false, transicao: Transicao::default(), secao: String::new(), comentarios: Vec::new(),
            });
        }
        self.no_mestre = true;
        self.selecao.clear();
        self.versao += 1;
        self.mudou_todos_sem_sujar();
    }

    /// Volta o editor aos slides.
    pub fn mestre_fechar(&mut self) {
        self.no_mestre = false;
        self.selecao.clear();
        self.versao += 1;
        self.mudou_todos_sem_sujar();
    }

    /// O editor está no slide mestre?
    pub fn no_mestre(&self) -> bool {
        self.no_mestre
    }

    /// O slide atual muda de desenho (mostra o mestre ou volta ao slide) sem o documento mudar.
    fn mudou_todos_sem_sujar(&mut self) {
        let id = self.ap.slides[self.atual].id;
        *self.versoes.entry(id).or_insert(0) += 1;
    }
}

#[cfg(test)]
mod testes {
    use crate::modelo::Tipo;
    use crate::sessao::Sessao;

    #[test]
    fn o_que_vai_no_mestre_aparece_em_todos_os_slides_e_desfaz() {
        let mut s = Sessao::default();
        s.slide_novo("titulo_e_conteudo").unwrap();
        let antes = s.quadro(0, None, false).unwrap().unwrap().elementos.len();
        s.mestre_abrir();
        assert!(s.no_mestre() && s.slide().elementos.is_empty());
        s.elemento_inserir(Tipo::Retangulo, Some([10.0, 10.0, 50.0, 20.0]), None).unwrap();
        assert!(s.slide_novo("titulo").is_err(), "a lista não muda com o mestre aberto");
        assert_eq!(s.quadro(1, None, true).unwrap().unwrap().elementos.len(), 1, "o palco mostra só o mestre");
        let apresentando = s.quadro(1, None, false).unwrap().unwrap().elementos;
        s.mestre_fechar();
        assert_eq!(s.quadro(1, None, false).unwrap().unwrap().elementos, apresentando, "apresentação e PDF já viam o slide com o mestre");
        for i in 0..2 {
            let q = s.quadro(i, None, false).unwrap().unwrap();
            assert_eq!(q.elementos[0].tipo, "retangulo", "o mestre fica atrás no slide {i}");
        }
        assert_eq!(s.quadro(0, None, false).unwrap().unwrap().elementos.len(), antes + 1);
        // No slide, o elemento do mestre não se seleciona.
        assert!(s.selecionar_no_ponto(20.0, 15.0, false).is_none());
        s.slide_ir(0).unwrap();
        s.slide_mut().ocultar_mestre = true;
        assert_eq!(s.quadro(0, None, false).unwrap().unwrap().elementos.len(), antes);
        s.slide_mut().ocultar_mestre = false;
        let m = s.desfazer().unwrap();
        assert_eq!(m.slides, vec![0, 1], "desfazer o mestre refaz todas as miniaturas");
        assert!(s.apresentacao().mestre.as_ref().unwrap().elementos.is_empty());
    }

    #[test]
    fn com_o_mestre_aberto_localizar_e_substituir_agem_nele() {
        let mut s = Sessao::default();
        let id = s.slide().elementos[0].id;
        s.texto_definir(id, "Empresa no slide").unwrap();
        s.mestre_abrir();
        s.elemento_inserir(Tipo::Texto, None, None).unwrap();
        let mid = s.selecao[0];
        s.texto_definir(mid, "Empresa no rodapé").unwrap();
        let r = s.busca_definir("Empresa", Default::default());
        assert_eq!((r.total, r.elemento), (1, Some(mid)), "só o texto do mestre");
        s.busca_substituir_tudo("Firma").unwrap();
        assert_eq!(s.slide().elementos.iter().find(|e| e.id == mid).unwrap().texto, "Firma no rodapé");
        s.mestre_fechar();
        assert_eq!(s.slide().elementos[0].texto, "Empresa no slide", "o slide não muda");
        assert_eq!(s.busca_definir("Empresa", Default::default()).total, 1);
    }

    #[test]
    fn desfazer_ate_antes_do_mestre_volta_aos_slides() {
        let mut s = Sessao::default();
        s.elemento_inserir(Tipo::Retangulo, None, None).unwrap();
        s.mestre_abrir();
        s.desfazer().unwrap();
        assert!(!s.no_mestre(), "sem mestre, o editor não fica nele");
        let n = s.slide().elementos.len();
        s.elemento_inserir(Tipo::Elipse, None, None).unwrap();
        assert_eq!(s.slide().elementos.len(), n + 1);
    }

    #[test]
    fn com_o_mestre_aberto_comandos_de_slide_nao_mexem_no_slide_escondido() {
        let mut s = Sessao::default();
        s.mestre_abrir();
        let antes = s.apresentacao().slides.clone();
        assert!(s.slide_fundo("#ff0000", false).is_err());
        assert!(s.slide_ocultar().is_err());
        assert_eq!(s.apresentacao().slides, antes);
    }
}
