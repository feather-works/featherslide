//! Vídeo e áudio no slide. O arquivo vai inteiro para dentro da apresentação (o `data:` fica em
//! `Elemento::imagem`, que é compartilhado: o desfazer não copia os bytes) e o slide mostra um
//! cartão com ▶ e o nome. Na apresentação, clicar no cartão toca no reprodutor do sistema.
// shortcut: não há reprodutor embutido (pediria um decodificador como o ffmpeg); tocar dentro do slide quando o pelicano tiver vídeo.

use crate::dados::Primitiva;
use crate::modelo::{Elemento, Tipo};
use crate::sessao::{Mudanca, Sessao};

/// O maior arquivo aceito (o `.fsdz` lê partes de até 512 MB).
pub const TAMANHO_MAXIMO: usize = 300 * 1024 * 1024;

/// O tipo (`video/mp4`…) pela extensão do arquivo; `None` se não for vídeo nem áudio conhecido.
pub fn tipo_pela_extensao(nome: &str) -> Option<&'static str> {
    Some(match nome.rsplit('.').next()?.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "ogv" => "video/ogg",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "m4a" => "audio/mp4",
        "flac" => "audio/flac",
        "opus" => "audio/opus",
        _ => return None,
    })
}

/// A extensão para gravar os bytes do tipo dado (o reprodutor do sistema escolhe por ela).
pub fn extensao(tipo: &str) -> Option<&'static str> {
    Some(match tipo {
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/x-matroska" => "mkv",
        "video/quicktime" => "mov",
        "video/x-msvideo" => "avi",
        "video/ogg" => "ogv",
        "audio/mpeg" => "mp3",
        "audio/wav" => "wav",
        "audio/ogg" => "ogg",
        "audio/mp4" => "m4a",
        "audio/flac" => "flac",
        "audio/opus" => "opus",
        _ => return None,
    })
}

/// É áudio (cartão menor, com nota musical)?
pub fn e_audio(e: &Elemento) -> bool {
    e.imagem.starts_with("data:audio/")
}

/// O cartão do slide: fundo escuro, o símbolo e o nome do arquivo.
pub fn primitivas(e: &Elemento) -> Vec<Primitiva> {
    let (x, y, w, h) = (e.x.min(e.x + e.largura), e.y.min(e.y + e.altura), e.largura.abs(), e.altura.abs());
    let mut p = vec![Primitiva::Ret { x, y, w, h, preenchimento: "#202124".into(), contorno: "#5f6368".into(), espessura: 1.0 }];
    let lado = (w.min(h) * 0.35).max(8.0);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0 - if h > 60.0 { 8.0 } else { 0.0 });
    if e_audio(e) {
        p.push(Primitiva::Texto { x: cx, y: cy, tamanho: lado, cor: "#ffffff".into(), negrito: false, alinh: "c", texto: "♪".into() });
    } else {
        p.push(Primitiva::Setor { cx, cy, r: lado * 0.75, de: 0.0, ate: 359.99, preenchimento: "#ffffff33".into(), contorno: String::new(), espessura: 0.0 });
        p.push(Primitiva::Poligono { pontos: vec![[cx - lado * 0.25, cy - lado * 0.35], [cx + lado * 0.4, cy], [cx - lado * 0.25, cy + lado * 0.35]], preenchimento: "#ffffff".into() });
    }
    if h > 60.0 && !e.texto_alternativo.is_empty() {
        let nome = crate::medida::quebrar(&e.texto_alternativo, 11.0, false, (w - 16.0).max(11.0)).into_iter().next().unwrap_or_default();
        p.push(Primitiva::Texto { x: cx, y: y + h - 14.0, tamanho: 11.0, cor: "#e8eaed".into(), negrito: false, alinh: "c", texto: nome });
    }
    p
}

impl Sessao {
    /// Põe no slide atual o vídeo ou áudio `data_url` (de `tipo_pela_extensao`), com o nome do arquivo.
    pub fn midia_inserir(&mut self, data_url: String, nome: &str) -> Result<Mudanca, String> {
        if !(data_url.starts_with("data:video/") || data_url.starts_with("data:audio/")) {
            return Err("Esse arquivo não é vídeo nem áudio.".into());
        }
        let audio = data_url.starts_with("data:audio/");
        let nome = nome.to_string();
        self.editar(move |s| {
            let (sl, sa) = s.ap.tamanho();
            let (w, h) = if audio { (120.0, 120.0) } else { (480.0_f32.min(sl - 40.0), 270.0_f32.min(sa - 40.0)) };
            let id = s.ap.novo_id();
            let e = Elemento { id, tipo: Tipo::Midia, x: (sl - w) / 2.0, y: (sa - h) / 2.0, largura: w, altura: h, imagem: data_url.into(), texto_alternativo: nome, ..Elemento::default() };
            s.slide_mut().elementos.push(e);
            s.selecao = vec![id];
            Ok((vec![s.atual], false))
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn video_vira_cartao_com_play_e_audio_com_nota() {
        let mut s = Sessao::default();
        s.midia_inserir("data:video/mp4;base64,AAAA".into(), "aula.mp4").unwrap();
        let q = s.quadro(0, None, false).unwrap().unwrap();
        let v = q.elementos.last().unwrap();
        assert_eq!(v.tipo, "midia");
        assert!(v.imagem.is_empty(), "o desenho não leva os bytes do vídeo");
        assert!(v.primitivas.iter().any(|p| matches!(p, Primitiva::Poligono { .. })));
        assert!(v.primitivas.iter().any(|p| matches!(p, Primitiva::Texto { texto, .. } if texto == "aula.mp4")));
        s.midia_inserir("data:audio/mpeg;base64,AAAA".into(), "som.mp3").unwrap();
        assert!(s.quadro(0, None, false).unwrap().unwrap().elementos.last().unwrap().primitivas.iter().any(|p| matches!(p, Primitiva::Texto { texto, .. } if texto == "♪")));
        assert!(s.midia_inserir("data:image/png;base64,AAAA".into(), "x.png").is_err());
        assert_eq!(tipo_pela_extensao("Filme.MKV"), Some("video/x-matroska"));
        assert_eq!(extensao("audio/mpeg"), Some("mp3"));
    }
}
