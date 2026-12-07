//! Leitura e decodificação de fontes embutidas de apresentações `.pptx`.
//!
//! O PowerPoint e o Google Apresentações podem embutir fontes no arquivo:
//! - `.fntdata` em formato Embedded OpenType (EOT), comprimido com MicroType Express (MTX);
//! - `.odttf` ofuscado com a GUID do nome da parte ou do atributo `fontKey` (ECMA-376);
//! - Fontes TTF/OTF puras.

use std::collections::HashMap;

use featherslide_core::modelo::FonteEmbutida;

use crate::pacote::Pacote;
use crate::xml::No;

/// Lê as fontes embutidas em `ppt/presentation.xml` (`<p:embeddedFontLst>`).
pub(super) fn ler_fontes(pres: &No, pac: &mut Pacote, rels: &HashMap<String, String>) -> Vec<FonteEmbutida> {
    let Some(lista) = pres.filho("p:embeddedFontLst") else { return Vec::new() };
    let mut fontes = Vec::new();
    for ef in lista.filhos("p:embeddedFont") {
        let Some(nome) = ef.filho("p:font").and_then(|f| f.attr("typeface")).filter(|n| !n.is_empty()) else { continue };
        let regular = ler_variante(ef, "p:regular", pac, rels);
        let negrito = ler_variante(ef, "p:bold", pac, rels);
        let italico = ler_variante(ef, "p:italic", pac, rels);
        let negrito_italico = ler_variante(ef, "p:boldItalic", pac, rels);
        if regular.is_some() || negrito.is_some() || italico.is_some() || negrito_italico.is_some() {
            fontes.push(FonteEmbutida {
                nome: nome.to_string(),
                regular: regular.map(Into::into),
                negrito: negrito.map(Into::into),
                italico: italico.map(Into::into),
                negrito_italico: negrito_italico.map(Into::into),
            });
        }
    }
    fontes
}

/// Lê e decodifica os bytes de uma variante de fonte.
fn ler_variante(ef: &No, tag: &str, pac: &mut Pacote, rels: &HashMap<String, String>) -> Option<Vec<u8>> {
    let no = ef.filho(tag)?;
    let r_id = no.attr("r:id")?;
    let alvo = rels.get(r_id)?;
    if !pac.tem(alvo) {
        return None;
    }
    let bytes = pac.parte(alvo).ok()?;
    let font_key = no.attr("fontKey");
    decodificar_fonte(&bytes, alvo, font_key)
}

/// É um formato de fonte TrueType ou OpenType válido?
fn e_ttf(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    matches!(&bytes[..4], [0x00, 0x01, 0x00, 0x00] | b"true" | b"OTTO" | b"typ1")
}

/// Decodifica os bytes da fonte: puro, EOT (MicroType Express) ou ofuscado por GUID.
pub(crate) fn decodificar_fonte(bytes: &[u8], caminho: &str, font_key: Option<&str>) -> Option<Vec<u8>> {
    if bytes.len() < 4 {
        return None;
    }
    if e_ttf(bytes) {
        return Some(bytes.to_vec());
    }
    if let Some(ttf) = decodificar_eot(bytes) {
        return Some(ttf);
    }
    if let Some(ttf) = desofuscar_guid(bytes, caminho, font_key) {
        return Some(ttf);
    }
    None
}

/// Decodifica fonte EOT (Embedded OpenType) para TTF padrão.
fn decodificar_eot(bytes: &[u8]) -> Option<Vec<u8>> {
    match eot_parse::eot_to_ttf(bytes) {
        Ok((_, ttf)) if e_ttf(&ttf) => Some(ttf),
        _ => None,
    }
}

/// Desofusca fonte protegida com XOR de GUID (ECMA-376 Parte 2).
fn desofuscar_guid(bytes: &[u8], caminho: &str, font_key: Option<&str>) -> Option<Vec<u8>> {
    if bytes.len() < 32 {
        return None;
    }
    let chave = font_key.and_then(extrair_guid).or_else(|| extrair_guid(caminho))?;
    // O padrão ECMA-376 inverte a ordem dos bytes da GUID.
    let chave_invertida = {
        let mut inv = [0u8; 16];
        for i in 0..16 {
            inv[i] = chave[15 - i];
        }
        inv
    };
    for k in [&chave_invertida, &chave] {
        let mut saida = bytes.to_vec();
        for i in 0..32 {
            saida[i] ^= k[i % 16];
        }
        if e_ttf(&saida) {
            return Some(saida);
        }
    }
    None
}

/// Extrai os 16 bytes de uma GUID a partir de texto contendo 32 caracteres hexadecimais.
fn extrair_guid(texto: &str) -> Option<[u8; 16]> {
    let hex: Vec<u8> = texto.bytes().filter(|b| b.is_ascii_hexdigit()).collect();
    if hex.len() < 32 {
        return None;
    }
    // Pega os primeiros 32 caracteres hexadecimais
    let mut chave = [0u8; 16];
    for i in 0..16 {
        let h1 = char::from(hex[i * 2]).to_digit(16)? as u8;
        let h2 = char::from(hex[i * 2 + 1]).to_digit(16)? as u8;
        chave[i] = (h1 << 4) | h2;
    }
    Some(chave)
}

/// Uma tabela da fonte (`OS/2`, `head`) pelo diretório do TTF.
fn tabela<'a>(ttf: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let n = u16::from_be_bytes(ttf.get(4..6)?.try_into().ok()?) as usize;
    (0..n).find_map(|i| {
        let r = ttf.get(12 + 16 * i..28 + 16 * i)?;
        if &r[..4] != tag {
            return None;
        }
        let (ini, tam) = (u32::from_be_bytes(r[8..12].try_into().ok()?) as usize, u32::from_be_bytes(r[12..16].try_into().ok()?) as usize);
        ttf.get(ini..ini.checked_add(tam)?)
    })
}

/// A fonte como `.fntdata` do PowerPoint: EOT 2.1 sem compressão (o que o `decodificar_eot` lê e o LibreOffice abre).
/// `None` se não é TTF/OTF ou se a licença não deixa embutir (`fsType` com o bit "restrita").
pub(super) fn para_eot(ttf: &[u8], familia: &str, estilo: &str, negrito: bool, italico: bool) -> Option<Vec<u8>> {
    if !e_ttf(ttf) {
        return None;
    }
    let os2 = tabela(ttf, b"OS/2").filter(|t| t.len() >= 86)?;
    let u16_em = |i: usize| u16::from_be_bytes([os2[i], os2[i + 1]]);
    let u32_em = |t: &[u8], i: usize| u32::from_be_bytes([t[i], t[i + 1], t[i + 2], t[i + 3]]);
    let fs_type = u16_em(8);
    if fs_type & 0x000F == 0x0002 {
        return None;
    }
    let ajuste = tabela(ttf, b"head").filter(|t| t.len() >= 12).map_or(0, |t| u32_em(t, 8));
    let mut h: Vec<u8> = Vec::new();
    h.extend(0u32.to_le_bytes()); // EOTSize, no fim
    h.extend((ttf.len() as u32).to_le_bytes());
    h.extend(0x0002_0001u32.to_le_bytes());
    h.extend(0u32.to_le_bytes()); // Flags: sem compressão nem XOR
    h.extend(&os2[32..42]); // PANOSE
    h.push(1); // Charset padrão
    h.push(u8::from(italico || u16_em(62) & 1 == 1));
    h.extend(u32::from(if negrito { u16_em(4).max(700) } else { u16_em(4) }).to_le_bytes());
    h.extend(fs_type.to_le_bytes());
    h.extend(0x504Cu16.to_le_bytes());
    for i in [42, 46, 50, 54] {
        h.extend(u32_em(os2, i).to_le_bytes());
    }
    for i in [78, 82] {
        h.extend(u32_em(os2, i).to_le_bytes());
    }
    h.extend(ajuste.to_le_bytes());
    h.extend([0u8; 16]); // Reserved1..4
    let nomes = [familia.to_string(), estilo.to_string(), "Version 1.0".to_string(), format!("{familia} {estilo}"), String::new()];
    for nome in nomes {
        let utf16: Vec<u8> = nome.encode_utf16().flat_map(u16::to_le_bytes).collect();
        h.extend(0u16.to_le_bytes()); // Padding
        h.extend((utf16.len() as u16).to_le_bytes());
        h.extend(utf16);
    }
    h.extend(ttf);
    let total = h.len() as u32;
    h[..4].copy_from_slice(&total.to_le_bytes());
    Some(h)
}

/// As fontes do documento para o `.pptx`: o `p:embeddedFontLst` do `presentation.xml`, com as partes
/// `ppt/fonts/fontN.fntdata` e as ligações delas. Vazio se não há fonte que se possa embutir.
pub(super) fn gravar(fontes: &[FonteEmbutida], rels: &mut Vec<(String, &'static str, String)>, partes: &mut Vec<(String, Vec<u8>)>) -> String {
    const R_FONTE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/font";
    let mut lista = String::new();
    for f in fontes {
        let mut item = String::new();
        let variantes = [("p:regular", "Regular", &f.regular, false, false), ("p:bold", "Bold", &f.negrito, true, false), ("p:italic", "Italic", &f.italico, false, true), ("p:boldItalic", "Bold Italic", &f.negrito_italico, true, true)];
        for (tag, estilo, bytes, negrito, italico) in variantes {
            let Some(eot) = bytes.as_deref().and_then(|b| para_eot(b, &f.nome, estilo, negrito, italico)) else { continue };
            let n = partes.iter().filter(|(nome, _)| nome.starts_with("ppt/fonts/")).count() + 1;
            let rid = format!("rId{}", rels.len() + 1);
            rels.push((rid.clone(), R_FONTE, format!("fonts/font{n}.fntdata")));
            partes.push((format!("ppt/fonts/font{n}.fntdata"), eot));
            item += &format!(r#"<{tag} r:id="{rid}"/>"#);
        }
        if !item.is_empty() {
            lista += &format!(r#"<p:embeddedFont><p:font typeface="{}"/>{item}</p:embeddedFont>"#, super::gravar::esc(&f.nome));
        }
    }
    if lista.is_empty() {
        lista
    } else {
        format!("<p:embeddedFontLst>{lista}</p:embeddedFontLst>")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ttf_puro_retorna_os_mesmos_bytes() {
        let mut ttf = vec![0x00, 0x01, 0x00, 0x00];
        ttf.extend(vec![0xAA; 100]);
        let dec = decodificar_fonte(&ttf, "fontes/minha.ttf", None);
        assert_eq!(dec, Some(ttf));
    }

    /// A fonte gravada como `.fntdata` volta igual pelo leitor; licença "restrita" não se embute.
    #[test]
    fn eot_gravado_volta_como_o_ttf() {
        let ttf = include_bytes!("../../../../assets/fontes/LiberationSans-Bold.ttf");
        let eot = para_eot(ttf, "Liberation Sans", "Bold", true, false).unwrap();
        assert_eq!(decodificar_fonte(&eot, "ppt/fonts/font1.fntdata", None).as_deref(), Some(&ttf[..]));
        assert_eq!(u32::from_le_bytes(eot[..4].try_into().unwrap()) as usize, eot.len());
        let mut restrita = ttf.to_vec();
        let os2 = (0..u16::from_be_bytes([ttf[4], ttf[5]]) as usize).map(|i| 12 + 16 * i).find(|&r| &ttf[r..r + 4] == b"OS/2").unwrap();
        let ini = u32::from_be_bytes(ttf[os2 + 8..os2 + 12].try_into().unwrap()) as usize;
        restrita[ini + 8..ini + 10].copy_from_slice(&2u16.to_be_bytes());
        assert!(para_eot(&restrita, "X", "Regular", false, false).is_none());
    }

    #[test]
    fn desofusca_guid_ecma376() {
        let mut original = vec![0x00, 0x01, 0x00, 0x00];
        original.extend(vec![0x42; 60]);
        let guid_str = "{ba81b498-583e-42a0-838d-ae3f418751ab}";
        let chave = extrair_guid(guid_str).expect("guid valida");
        let mut chave_inv = [0u8; 16];
        for i in 0..16 {
            chave_inv[i] = chave[15 - i];
        }
        let mut ofuscado = original.clone();
        for i in 0..32 {
            ofuscado[i] ^= chave_inv[i % 16];
        }
        assert!(!e_ttf(&ofuscado));
        let dec = decodificar_fonte(&ofuscado, "fonts/qualquer.odttf", Some(guid_str));
        assert_eq!(dec, Some(original));
    }
}
