//! Compressão/reescalonamento explícitos, separados dos efeitos visuais do documento.
//! Evita perder o arquivo original até o usuário confirmar. Ctrl+Z restaura os bytes.
use crate::localidade::tr;
use std::io::Cursor;

/// Retorna data:image/ com bytes recompostos para a mesma imagem.
/// Com alfa mantém PNG; imagens opacas viram JPEG com qualidade solicitada.
pub fn recomprimir(origem: &str, lado: Option<u32>, qualidade: u8) -> Result<String, String> {
    let (mime, bytes) = featherslide_io::base64::de_data_url(origem)
        .ok_or(tr("Imagem inválida: não é uma URL data:image."))?;
    if !mime.starts_with("image/") || bytes.len() > 64 * 1024 * 1024 {
        return Err(tr("Formato inválido ou imagem maior que 64 MB.").into());
    }
    let mut imagem = image::load_from_memory(&bytes).map_err(|e| crate::localidade::trf("Não consegui abrir a imagem: {}", &[&e]))?;
    let (w,h) = (imagem.width(), imagem.height());
    if w == 0 || h == 0 || u64::from(w)*u64::from(h) > 80_000_000 {
        return Err(tr("A imagem excede o limite seguro de pixels.").into());
    }
    if let Some(limite) = lado {
        if limite < 32 || limite > 8192 { return Err(tr("Resolução solicitada inválida.").into()); }
        if w.max(h) > limite {
            imagem = imagem.resize(limite, limite, image::imageops::FilterType::Lanczos3);
        }
    }
    let rgba = imagem.to_rgba8();
    let alfa = rgba.pixels().any(|p| p.0[3] != 255);
    let mut out = Vec::new();
    let tipo = if alfa {
        image::DynamicImage::ImageRgba8(rgba).write_to(&mut Cursor::new(&mut out),
            image::ImageFormat::Png).map_err(|e| crate::localidade::trf("Erro ao recomprimir PNG: {}", &[&e]))?;
        "image/png"
    } else {
        let rgb = imagem.to_rgb8();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, qualidade.clamp(20,100));
        enc.encode_image(&image::DynamicImage::ImageRgb8(rgb))
            .map_err(|e| crate::localidade::trf("Erro ao recomprimir JPEG: {}", &[&e]))?;
        "image/jpeg"
    };
    Ok(featherslide_io::base64::para_data_url(tipo, &out))
}

/// [`do_arquivo`] lendo o arquivo, com a mensagem para a barra de status quando não dá.
pub fn ler(caminho: &std::path::Path) -> Result<(&'static str, Vec<u8>, u32, u32), String> {
    std::fs::read(caminho).ok().and_then(do_arquivo)
        .ok_or_else(|| tr("Não consegui abrir essa imagem: formato desconhecido, arquivo estragado ou grande demais.").to_string())
}

/// Os bytes de uma imagem do disco prontos para o slide: o tipo pelo conteúdo (não pela extensão),
/// em pé e com no máximo `LIMITE_PIXELS_RASTER` (acima disso o desenho não a mostrava: a foto de
/// 48 MP de um celular entrava em branco). Devolve `(tipo, bytes, largura, altura)`.
pub fn do_arquivo(bytes: Vec<u8>) -> Option<(&'static str, Vec<u8>, u32, u32)> {
    use featherslide_io::imagem_compartilhada::LIMITE_PIXELS_RASTER;
    if bytes.len() > 64 * 1024 * 1024 {
        return None;
    }
    // O tamanho vem do cabeçalho, antes de abrir: um JPEG de 65000 × 65000 pedia 12 GB.
    let (w, h) = image::ImageReader::new(Cursor::new(&bytes)).with_guessed_format().ok()?.into_dimensions().ok()?;
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 80_000_000 {
        return None;
    }
    let mut bytes = em_pe(bytes);
    let mut imagem = image::load_from_memory(&bytes).ok()?;
    if u64::from(imagem.width()) * u64::from(imagem.height()) > LIMITE_PIXELS_RASTER {
        let f = (LIMITE_PIXELS_RASTER as f64 / (f64::from(imagem.width()) * f64::from(imagem.height()))).sqrt();
        let (nw, nh) = ((f64::from(imagem.width()) * f).floor() as u32, (f64::from(imagem.height()) * f).floor() as u32);
        imagem = imagem.resize_exact(nw.max(1), nh.max(1), image::imageops::FilterType::Lanczos3);
        let mut out = Vec::new();
        if imagem.color().has_alpha() {
            imagem.write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
        } else {
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode_image(&imagem.to_rgb8()).ok()?;
        }
        bytes = out;
    }
    let tipo = match image::guess_format(&bytes).ok()? {
        image::ImageFormat::Jpeg => "image/jpeg",
        image::ImageFormat::Gif => "image/gif",
        image::ImageFormat::WebP => "image/webp",
        image::ImageFormat::Bmp => "image/bmp",
        _ => "image/png",
    };
    Some((tipo, bytes, imagem.width(), imagem.height()))
}

/// A foto do celular guarda "deitada" + a orientação no EXIF; quem desenha os bytes não olha o EXIF
/// e a foto entra de lado. Com orientação, gira os pixels e regrava o JPEG; sem, devolve os bytes intactos.
// shortcut: só JPEG (é onde a câmera grava a orientação); PNG/WebP com EXIF seguem como estão.
fn em_pe(bytes: Vec<u8>) -> Vec<u8> {
    use image::ImageDecoder;
    if image::guess_format(&bytes).ok() != Some(image::ImageFormat::Jpeg) {
        return bytes;
    }
    let girada = (|| {
        let mut dec = image::codecs::jpeg::JpegDecoder::new(Cursor::new(&bytes)).ok()?;
        let o = dec.orientation().ok().filter(|o| *o != image::metadata::Orientation::NoTransforms)?;
        let mut img = image::DynamicImage::from_decoder(dec).ok()?;
        img.apply_orientation(o);
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode_image(&img.to_rgb8()).ok()?;
        Some(out)
    })();
    girada.unwrap_or(bytes)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn reducao_real_e_jpeg_com_qualidade_limitada() {
        let im = image::RgbaImage::from_pixel(100,80,image::Rgba([120,210,40,255]));
        let mut buf=Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(im).write_to(&mut buf,image::ImageFormat::Png).unwrap();
        let dado=featherslide_io::base64::para_data_url("image/png",&buf.into_inner());
        let comprimida=recomprimir(&dado,Some(40),70).unwrap();
        let (_,v)=featherslide_io::base64::de_data_url(&comprimida).unwrap();
        let foto=image::load_from_memory(&v).unwrap();
        assert_eq!((foto.width(), foto.height()), (40, 32));
        assert!(comprimida.starts_with("data:image/jpeg;"));
    }
    #[test]
    fn mantem_transparencia_por_png() {
        let im = image::RgbaImage::from_pixel(50,20,image::Rgba([255,0,0,55]));
        let mut buf=Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(im).write_to(&mut buf,image::ImageFormat::Png).unwrap();
        let dado=featherslide_io::base64::para_data_url("image/png",&buf.into_inner());
        let out=recomprimir(&dado,None,60).unwrap();
        assert!(out.starts_with("data:image/png;"));
    }

    #[test]
    fn foto_grande_encolhe_e_webp_entra() {
        let mut png = Vec::new();
        image::RgbImage::from_pixel(7000, 6000, image::Rgb([30, 60, 90]))
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let (tipo, bytes, w, h) = do_arquivo(png).unwrap();
        assert_eq!(tipo, "image/jpeg");
        assert!(u64::from(w) * u64::from(h) <= featherslide_io::imagem_compartilhada::LIMITE_PIXELS_RASTER, "{w}×{h}");
        assert!(featherslide_io::imagem_compartilhada::decodificar_raster(&bytes, 1024).is_some(), "o desenho mostra a foto");
        let mut webp = Vec::new();
        image::RgbaImage::from_pixel(4, 3, image::Rgba([1, 2, 3, 255]))
            .write_to(&mut Cursor::new(&mut webp), image::ImageFormat::WebP).unwrap();
        assert_eq!(do_arquivo(webp).map(|(t, _, w, h)| (t, w, h)), Some(("image/webp", 4, 3)));
    }

    #[test]
    fn foto_com_orientacao_no_exif_entra_em_pe() {
        let mut jpeg = Vec::new();
        image::RgbImage::from_pixel(2, 1, image::Rgb([200, 10, 10]))
            .write_to(&mut std::io::Cursor::new(&mut jpeg), image::ImageFormat::Jpeg).unwrap();
        let sem_exif = jpeg.clone();
        let tiff: &[u8] = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let mut app1 = vec![0xFF, 0xE1];
        app1.extend_from_slice(&((tiff.len() + 2) as u16).to_be_bytes());
        app1.extend_from_slice(tiff);
        jpeg.splice(2..2, app1);
        let foto = image::load_from_memory(&super::em_pe(jpeg)).unwrap();
        assert_eq!((foto.width(), foto.height()), (1, 2));
        assert_eq!(super::em_pe(sem_exif.clone()), sem_exif, "sem orientação, os bytes não mudam");
    }
}
