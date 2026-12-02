fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ap = featherslide_io::documentos::ler(std::path::Path::new(&a[1])).unwrap();
    let s = featherslide_core::sessao::Sessao::nova(ap);
    let q: Vec<_> = (0..s.apresentacao().slides.len()).filter_map(|i| s.quadro(i, None, false).ok().flatten()).collect();
    let img = |e: &featherslide_core::quadro::ElementoDesenhado| {
        let (_, b) = featherslide_io::base64::de_data_url(&e.imagem)?;
        featherslide_io::imagem_compartilhada::decodificar_raster(&b, 2048).map(|i| (i.width(), i.height(), i.into_raw()))
    };
    std::fs::write(&a[2], featherslide_io::pdf::exportar("t", &q, &img)).unwrap();
}
