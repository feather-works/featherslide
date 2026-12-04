//! Um XML lido em árvore, pequeno de propósito: o `.pptx` e o `.odp` precisam de herança
//! (o slide pergunta ao layout, o layout ao mestre) e de procurar nós por caminho, o que
//! num leitor por eventos vira uma bagunça de estados. Os arquivos de um slide têm poucos
//! kB, então a árvore cabe folgada. Os nomes ficam com o prefixo como estão no arquivo
//! (`a:off`, `draw:frame`): os dois formatos usam sempre os mesmos prefixos.

use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

/// Um elemento: nome, atributos, filhos e o texto que está direto dentro dele. Os pedaços de
/// texto também entram em `filhos`, na ordem do arquivo, como nós de nome [`TEXTO`] — o ODF
/// mistura texto e marcas no mesmo parágrafo (`Olá <text:span>ODP</text:span> mundo`).
/// O nome dos nós que são só um pedaço de texto.
pub const TEXTO: &str = "#texto";

const PROFUNDIDADE_MAXIMA: usize = 256;

#[derive(Clone, Debug, Default)]
pub struct No {
    pub nome: String,
    pub attrs: Vec<(String, String)>,
    pub filhos: Vec<No>,
    pub texto: String,
}

impl No {
    /// O valor do atributo `nome`.
    pub fn attr(&self, nome: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == nome).map(|(_, v)| v.as_str())
    }

    /// O atributo como número.
    pub fn num(&self, nome: &str) -> Option<f64> {
        self.attr(nome).and_then(|v| v.trim().parse().ok())
    }

    /// O primeiro filho com esse nome.
    pub fn filho(&self, nome: &str) -> Option<&No> {
        self.filhos.iter().find(|f| f.nome == nome)
    }

    /// Todos os filhos com esse nome.
    pub fn filhos<'a>(&'a self, nome: &'a str) -> impl Iterator<Item = &'a No> + 'a {
        self.filhos.iter().filter(move |f| f.nome == nome)
    }

    /// Desce pelo caminho de nomes (`["p:spPr", "a:xfrm", "a:off"]`).
    pub fn caminho(&self, nomes: &[&str]) -> Option<&No> {
        nomes.iter().try_fold(self, |no, n| no.filho(n))
    }

    /// O primeiro descendente (em qualquer profundidade) com esse nome.
    pub fn busca(&self, nome: &str) -> Option<&No> {
        self.filhos.iter().find_map(|f| if f.nome == nome { Some(f) } else { f.busca(nome) })
    }

    /// Todos os descendentes com esse nome, na ordem do arquivo.
    pub fn todos<'a>(&'a self, nome: &str, saida: &mut Vec<&'a No>) {
        for f in &self.filhos {
            if f.nome == nome {
                saida.push(f);
            }
            f.todos(nome, saida);
        }
    }
}

fn referencia(r: &BytesRef) -> String {
    match r.resolve_char_ref() {
        Ok(Some(c)) => c.to_string(),
        _ => match r.as_ref() {
            "amp" => "&".into(),
            "lt" => "<".into(),
            "gt" => ">".into(),
            "quot" => "\"".into(),
            "apos" => "'".into(),
            _ => String::new(),
        },
    }
}

/// O prefixo com que o código procura cada namespace (vazio = sem prefixo). Arquivos gerados por
/// outras ferramentas (o ElementTree do Python grava `ns0:`, `ns1:`…) usam outros nomes para os mesmos
/// namespaces; o leitor troca pelo daqui.
const PREFIXOS: &[(&str, &str)] = &[
    ("http://schemas.openxmlformats.org/presentationml/2006/main", "p"),
    ("http://schemas.openxmlformats.org/drawingml/2006/main", "a"),
    ("http://schemas.openxmlformats.org/officeDocument/2006/relationships", "r"),
    ("http://schemas.openxmlformats.org/drawingml/2006/chart", "c"),
    ("http://schemas.openxmlformats.org/markup-compatibility/2006", "mc"),
    ("http://schemas.microsoft.com/office/powerpoint/2010/main", "p14"),
    ("http://schemas.microsoft.com/office/powerpoint/2018/8/main", "p188"),
    ("http://schemas.openxmlformats.org/package/2006/relationships", ""),
    ("http://schemas.openxmlformats.org/package/2006/content-types", ""),
    ("http://schemas.openxmlformats.org/package/2006/metadata/core-properties", "cp"),
    ("http://schemas.openxmlformats.org/officeDocument/2006/extended-properties", ""),
    ("http://schemas.openxmlformats.org/officeDocument/2006/custom-properties", ""),
    ("http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes", "vt"),
    ("http://purl.org/dc/elements/1.1/", "dc"),
    ("http://purl.org/dc/terms/", "dcterms"),
    ("urn:oasis:names:tc:opendocument:xmlns:office:1.0", "office"),
    ("urn:oasis:names:tc:opendocument:xmlns:style:1.0", "style"),
    ("urn:oasis:names:tc:opendocument:xmlns:text:1.0", "text"),
    ("urn:oasis:names:tc:opendocument:xmlns:drawing:1.0", "draw"),
    ("urn:oasis:names:tc:opendocument:xmlns:table:1.0", "table"),
    ("urn:oasis:names:tc:opendocument:xmlns:presentation:1.0", "presentation"),
    ("urn:oasis:names:tc:opendocument:xmlns:animation:1.0", "anim"),
    ("urn:oasis:names:tc:opendocument:xmlns:meta:1.0", "meta"),
    ("urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0", "fo"),
    ("urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0", "svg"),
    ("urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0", "smil"),
    ("http://openoffice.org/2009/office", "officeooo"),
];

/// Os prefixos do arquivo que não são os nossos: prefixo do arquivo → o nosso; `None` = o sem prefixo.
/// shortcut: a troca vale do ponto em que o `xmlns` aparece até o fim do arquivo, sem escopo por elemento;
/// basta para os arquivos reais (declaram tudo na raiz).
type Trocas = Vec<(Option<String>, &'static str)>;

fn aprender(e: &BytesStart, trocas: &mut Trocas) {
    for a in e.attributes().flatten() {
        let chave = a.key.as_ref();
        let prefixo = match chave {
            "xmlns" => None,
            k if k.starts_with("xmlns:") => Some(k[6..].to_string()),
            _ => continue,
        };
        let uri: &str = &a.value;
        let Some(&(_, nosso)) = PREFIXOS.iter().find(|(u, _)| *u == uri) else { continue };
        trocas.retain(|(p, _)| *p != prefixo);
        if prefixo.as_deref().unwrap_or("") != nosso {
            trocas.push((prefixo, nosso));
        }
    }
}

fn nome_nosso(nome: &str, trocas: &Trocas, elemento: bool) -> String {
    let (prefixo, local) = match nome.split_once(':') {
        Some(("xmlns", _)) => return nome.to_string(),
        Some((p, l)) => (Some(p), l),
        // Atributo sem prefixo não tem namespace; só o elemento herda o padrão.
        None if !elemento => return nome.to_string(),
        None => (None, nome),
    };
    match trocas.iter().find(|(p, _)| p.as_deref() == prefixo) {
        Some((_, "")) => local.to_string(),
        Some((_, nosso)) => format!("{nosso}:{local}"),
        None => nome.to_string(),
    }
}

fn abrir(e: &BytesStart, trocas: &mut Trocas) -> No {
    aprender(e, trocas);
    let attrs = e
        .attributes()
        .flatten()
        .map(|a| (nome_nosso(a.key.as_ref(), trocas, false), a.normalized_value(XmlVersion::Implicit1_0).map(|v| v.into_owned()).unwrap_or_default()))
        .collect();
    No { nome: nome_nosso(e.name().as_ref(), trocas, true), attrs, filhos: Vec::new(), texto: String::new() }
}

/// Junta texto ao nó: no `texto` dele e como pedaço na ordem dos filhos (emendando pedaços vizinhos).
fn por_texto(no: &mut No, t: &str) {
    if t.is_empty() {
        return;
    }
    no.texto.push_str(t);
    match no.filhos.last_mut() {
        Some(f) if f.nome == TEXTO => f.texto.push_str(t),
        _ => no.filhos.push(No { nome: TEXTO.into(), texto: t.to_string(), ..No::default() }),
    }
}

/// Lê o XML inteiro em árvore. Erro em português, nunca pânico.
pub fn ler(bytes: &[u8], nome: &str) -> Result<No, String> {
    let mut leitor = Reader::from_reader(bytes);
    let mut pilha: Vec<No> = vec![No::default()];
    let mut trocas = Trocas::new();
    loop {
        let ev = leitor.read_event().map_err(|e| format!("{nome}: XML ilegível ({e})"))?;
        match ev {
            // Arquivo de verdade não passa de algumas dezenas de níveis; um aninhamento enorme
            // estouraria a pilha nas buscas recursivas (e ao soltar a árvore), fechando o app.
            Event::Start(_) if pilha.len() > PROFUNDIDADE_MAXIMA => {
                return Err(format!("{nome}: XML aninhado demais (mais de {PROFUNDIDADE_MAXIMA} níveis)"));
            }
            Event::Start(e) => pilha.push(abrir(&e, &mut trocas)),
            Event::Empty(e) => {
                let no = abrir(&e, &mut trocas);
                pilha.last_mut().expect("a raiz nunca sai").filhos.push(no);
            }
            Event::End(_) => {
                if pilha.len() > 1 {
                    let no = pilha.pop().expect("conferido acima");
                    pilha.last_mut().expect("a raiz nunca sai").filhos.push(no);
                }
            }
            Event::Text(t) => por_texto(pilha.last_mut().expect("a raiz nunca sai"), &t.xml10_content()),
            Event::GeneralRef(r) => por_texto(pilha.last_mut().expect("a raiz nunca sai"), &referencia(&r)),
            Event::CData(c) => por_texto(pilha.last_mut().expect("a raiz nunca sai"), c.as_ref()),
            Event::Eof => break,
            _ => {}
        }
    }
    while pilha.len() > 1 {
        let no = pilha.pop().expect("conferido acima");
        pilha.last_mut().expect("a raiz nunca sai").filhos.push(no);
    }
    // Fora do elemento raiz só sobra espaço em branco — o Google Apresentações grava um `\r`
    // logo depois do `<?xml …?>`, que não pode passar por raiz.
    let raiz = pilha.pop().unwrap_or_default();
    raiz.filhos.into_iter().find(|f| f.nome != TEXTO).ok_or_else(|| format!("{nome}: XML vazio"))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_atributos_filhos_e_texto_com_entidades() {
        let no = ler(br#"<a:p x="1"><a:r><a:t>caf&#233; &amp; ch&aacute;</a:t></a:r><a:br/></a:p>"#, "t").unwrap();
        assert_eq!(no.nome, "a:p");
        assert_eq!(no.num("x"), Some(1.0));
        assert_eq!(no.caminho(&["a:r", "a:t"]).unwrap().texto, "café & ch");
        assert!(no.filho("a:br").is_some());
    }

    #[test]
    fn prefixos_de_outras_ferramentas_viram_os_nossos() {
        let xml = br#"<ns0:presentation xmlns:ns0="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:ns1="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><ns0:sldIdLst><ns0:sldId id="256" ns1:id="rId7"/></ns0:sldIdLst></ns0:presentation>"#;
        let no = ler(xml, "t").unwrap();
        assert_eq!(no.nome, "p:presentation");
        assert_eq!(no.caminho(&["p:sldIdLst", "p:sldId"]).unwrap().attr("r:id"), Some("rId7"));
        // Namespace padrão: o elemento sem prefixo ganha o nosso; nas ligações, o nosso é sem prefixo.
        let padrao = ler(br#"<sld xmlns="http://schemas.openxmlformats.org/presentationml/2006/main"><cSld/></sld>"#, "t").unwrap();
        assert!(padrao.nome == "p:sld" && padrao.filho("p:cSld").is_some());
        let rels = ler(br#"<ns0:Relationships xmlns:ns0="http://schemas.openxmlformats.org/package/2006/relationships"><ns0:Relationship Id="rId1"/></ns0:Relationships>"#, "t").unwrap();
        assert_eq!(rels.filho("Relationship").unwrap().attr("Id"), Some("rId1"));
    }

    #[test]
    fn espaco_antes_da_raiz_nao_vira_raiz() {
        let no = ler(b"<?xml version=\"1.0\"?>\r\n<p:presentation><p:sldIdLst/></p:presentation>", "t").unwrap();
        assert_eq!(no.nome, "p:presentation");
        assert!(no.filho("p:sldIdLst").is_some());
        assert!(ler(b"<?xml version=\"1.0\"?>\r\n", "so espaco").is_err());
    }

    #[test]
    fn aninhamento_enorme_da_erro_sem_estourar_a_pilha() {
        let xml = format!("{}{}", "<a>".repeat(200_000), "</a>".repeat(200_000));
        assert!(ler(xml.as_bytes(), "fundo").unwrap_err().contains("aninhado"));
        let raso = format!("{}{}", "<a>".repeat(100), "</a>".repeat(100));
        assert!(ler(raso.as_bytes(), "raso").is_ok());
    }

    #[test]
    fn xml_quebrado_da_erro_nao_panico() {
        assert!(ler(b"", "vazio").is_err());
        let _ = ler(b"<a><b></a>", "torto");
    }
}
