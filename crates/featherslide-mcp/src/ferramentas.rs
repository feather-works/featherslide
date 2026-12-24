//! Implementação e despacho das ferramentas do servidor MCP.
//! Toda ferramenta chama diretamente os métodos do `featherslide-core` e `featherslide-io`.

use std::path::PathBuf;

use base64::Engine;
use featherslide_core::modelo::{Alinhamento, Apresentacao, Proporcao, Tipo, Vertical};
use featherslide_core::sessao::Sessao;
use featherslide_core::Formatacao;
use serde_json::{json, Value};

use crate::agente::Agente;
use crate::fonte::Fonte;
use crate::renderizar::renderizar_png;

pub type Conteudo = Vec<Value>;

fn texto(v: &Value) -> Conteudo {
    vec![json!({ "type": "text", "text": serde_json::to_string_pretty(v).unwrap_or_default() })]
}

/// Só arquivo comum e de até 1 GB: `/dev/zero` ou um FIFO prendiam o servidor (e, ao vivo, o app).
fn ler_arquivo(caminho: &str) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(caminho).map_err(|e| format!("Não foi possível ler \"{caminho}\": {e}"))?;
    if !meta.is_file() || meta.len() > 1 << 30 {
        return Err(format!("\"{caminho}\" não é um arquivo de apresentação (ou passa de 1 GB)."));
    }
    std::fs::read(caminho).map_err(|e| format!("Não foi possível ler \"{caminho}\": {e}"))
}

/// No modo ao vivo, trocar a sessão jogaria fora o que a pessoa tem na tela (sem Ctrl+Z).
fn sem_trocar_ao_vivo(ag: &Agente) -> Result<(), String> {
    if ag.ao_vivo {
        return Err("No modo ao vivo o agente não troca o documento aberto na janela; peça à pessoa para abrir ou criar o arquivo no FeatherSlide.".into());
    }
    Ok(())
}

/// Confere os argumentos contra o esquema da ferramenta antes de mexer em qualquer coisa: nome errado
/// ("bold", "cor_texto") ou tipo errado ("tamanho": "24") davam "ok" sem fazer nada.
fn conferir_argumentos(nome: &str, args: &Value) -> Result<(), String> {
    let Some(esquema) = crate::esquemas::todas().into_iter().find(|f| f["name"] == nome) else {
        return Ok(()); // ferramenta desconhecida: o despacho responde
    };
    let props = &esquema["inputSchema"]["properties"];
    let aceitos = || props.as_object().map(|o| o.keys().map(|k| format!("`{k}`")).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    let vazio = serde_json::Map::new();
    let args = match args {
        Value::Object(o) => o,
        Value::Null => &vazio,
        _ => return Err("Os argumentos precisam ser um objeto JSON.".into()),
    };
    for (k, v) in args {
        let Some(tipo) = props.get(k).and_then(|p| p["type"].as_str()) else {
            return Err(format!("Argumento desconhecido `{k}` em `{nome}`. Aceitos: {}.", aceitos()));
        };
        let certo = match tipo {
            _ if v.is_null() => true, // nulo = não informado
            "string" => v.is_string(),
            "number" => v.is_number(),
            "integer" => v.is_u64(),
            "boolean" => v.is_boolean(),
            "array" => v.is_array(),
            _ => true,
        };
        if !certo {
            let esperado = match tipo { "string" => "um texto", "number" => "um número", "integer" => "um inteiro de 0 para cima", "array" => "uma lista", _ => "true ou false" };
            return Err(format!("O argumento `{k}` de `{nome}` precisa ser {esperado} (veio {v})."));
        }
    }
    for obrigatorio in esquema["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        if args.get(obrigatorio).map_or(true, Value::is_null) {
            return Err(format!("Faltou o argumento `{obrigatorio}` em `{nome}`."));
        }
    }
    Ok(())
}

/// Cor que a tela, o PDF e o `.pptx` sabem pintar: `#rrggbb` ou `#rrggbbaa` (vazia = sem tinta).
fn conferir_cor(campo: &str, cor: &str) -> Result<(), String> {
    let hex = cor.strip_prefix('#').unwrap_or("-");
    if cor.is_empty() || (matches!(hex.len(), 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Ok(());
    }
    Err(format!("Cor inválida em `{campo}`: \"{cor}\". Use '#rrggbb' ou '#rrggbbaa' (ex: '#1e88e5')."))
}

/// Acima disto cada desenho decodificaria gigabytes (o app encolhe a partir de 40 MP; aqui recusa).
const MEGAPIXELS_MAX: u64 = 40_000_000;

/// Recusa imagem que não abre ou que passa de 40 MP, só pelo cabeçalho (sem decodificar).
fn conferir_dimensoes(bytes: &[u8]) -> Result<(), String> {
    let leitor = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|e| e.to_string())?;
    let (w, h) = leitor.into_dimensions().map_err(|e| format!("A imagem não abre: {e}"))?;
    if u64::from(w) * u64::from(h) > MEGAPIXELS_MAX {
        return Err(format!("A imagem tem {w}×{h} px; o limite é 40 megapixels. Reduza antes de inserir."));
    }
    Ok(())
}

/// `imagem` aceita uma data URL ou o caminho de um arquivo de imagem (a IA costuma ter o arquivo, não a data URL).
fn imagem_do_pedido(imagem: &str) -> Result<String, String> {
    if imagem.starts_with("data:") {
        return match featherslide_io::base64::de_data_url(imagem) {
            // SVG não tem tamanho em pixels: segue como antes.
            Some((tipo, _)) if tipo == "image/svg+xml" => Ok(imagem.into()),
            Some((tipo, bytes)) if tipo.starts_with("image/") => conferir_dimensoes(&bytes).map(|()| imagem.into()),
            _ => Err("A data URL da imagem não é válida: use 'data:image/png;base64,...'.".into()),
        };
    }
    let meta = std::fs::metadata(imagem).map_err(|e| format!("Não foi possível ler a imagem \"{imagem}\": {e}"))?;
    if !meta.is_file() || meta.len() > 50 << 20 {
        return Err(format!("\"{imagem}\" não é um arquivo de imagem (ou passa de 50 MB)."));
    }
    let bytes = std::fs::read(imagem).map_err(|e| format!("Não foi possível ler a imagem \"{imagem}\": {e}"))?;
    use image::ImageFormat as F;
    let formato = image::guess_format(&bytes).ok().filter(|f| matches!(f, F::Png | F::Jpeg | F::WebP | F::Bmp | F::Gif));
    let formato = formato.ok_or_else(|| format!("\"{imagem}\" não é PNG, JPEG, WebP, BMP nem GIF."))?;
    conferir_dimensoes(&bytes)?;
    Ok(featherslide_io::base64::para_data_url(formato.to_mime_type(), &bytes))
}

/// Vai ao slide que tem o elemento `id` e seleciona só ele: numa peça de diagrama o agente mexe na peça,
/// não no grupo todo (o clique na tela pega o grupo; o #id do agente é exato).
fn ir_ao_elemento(ag: &mut Agente, id: u64) -> Result<(), String> {
    if ag.sessao.selecionar_so(id) {
        return Ok(());
    }
    let idx = ag.sessao.apresentacao().slides.iter().position(|sl| sl.elementos.iter().any(|e| e.id == id));
    let idx = idx.ok_or_else(|| format!("Elemento #{id} não encontrado na apresentação (slide_resumo com `slide` lista os IDs)."))?;
    ag.sessao.slide_ir(idx)?;
    ag.sessao.selecionar_so(id);
    Ok(())
}

fn navegar_slide(s: &mut Sessao, opt_slide: Option<usize>) -> Result<(), String> {
    if let Some(num) = opt_slide {
        if num == 0 {
            return Err("O número do slide deve ser 1 ou maior.".into());
        }
        s.slide_ir(num - 1)?;
    }
    Ok(())
}

// ------------------------------------------------------------------ Ferramentas de Arquivo

fn slide_abrir(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    sem_trocar_ao_vivo(ag)?;
    let caminho = args.get("caminho").and_then(Value::as_str).ok_or("Faltou o argumento `caminho`.")?;
    let ext = std::path::Path::new(caminho).extension().map(|e| e.to_string_lossy().to_lowercase());
    if matches!(ext.as_deref(), Some("pptx" | "odp")) {
        return slide_importar(ag, args);
    }
    let bytes = ler_arquivo(caminho)?;
    let ap = featherslide_io::fsdz::ler(&bytes)?;
    ag.sessao = Sessao::nova(ap);
    ag.arquivo = Some(PathBuf::from(caminho));
    let est = ag.sessao.estado();
    Ok(texto(&json!({
        "ok": true,
        "arquivo": caminho,
        "titulo": est.titulo,
        "total_slides": est.slides.len(),
        "proporcao": est.proporcao,
    })))
}

fn slide_novo(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    sem_trocar_ao_vivo(ag)?;
    let prop = match args.get("proporcao").and_then(Value::as_str) {
        Some("4:3") => Proporcao::Padrao,
        _ => Proporcao::Larga,
    };
    let ap = Apresentacao {
        mestre: None,
        titulo: String::new(),
        autor: String::new(),
        proporcao: prop,
        dimensoes: [0.0; 2],
        slides: Vec::new(),
        proximo_id: 1,
        fontes: Vec::new(),
        tema: String::new(),
        modelo: String::new(),
        metadados: featherslide_core::metadados::Metadados::novo(),
        rodape: Default::default(),
    };
    ag.sessao = Sessao::nova(ap);
    ag.arquivo = None;
    let est = ag.sessao.estado();
    Ok(texto(&json!({
        "ok": true,
        "total_slides": est.slides.len(),
        "proporcao": est.proporcao,
    })))
}

fn slide_salvar(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let caminho = args
        .get("caminho")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .or_else(|| ag.arquivo.clone())
        .ok_or("Informe o caminho para salvar o arquivo .fsdz.")?;
    if let Some(ext) = caminho.extension().and_then(|e| e.to_str()).filter(|e| ["pptx", "ppt", "odp", "pdf"].contains(&e.to_ascii_lowercase().as_str())) {
        return Err(format!("slide_salvar grava só .fsdz, e o arquivo .{ext} não abriria. Salve em .fsdz e exporte pelo aplicativo."));
    }
    let sobrescrever = args.get("sobrescrever").and_then(Value::as_bool).unwrap_or(false);
    if caminho.exists() && !caminho.is_file() {
        return Err(format!("\"{}\" não é um arquivo.", caminho.display()));
    }
    if caminho.exists() && !sobrescrever && ag.arquivo.as_deref() != Some(caminho.as_path()) {
        return Err(format!("O arquivo \"{}\" já existe. Use sobrescrever: true para substituir.", caminho.display()));
    }
    if let Some(pai) = caminho.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(pai).map_err(|e| format!("Não foi possível criar a pasta: {e}"))?;
    }
    // Com histórico, como o Ctrl+S: sobrescrever pelo agente ainda deixa a versão anterior em `.versoes`.
    let tamanho = match ag.salvar {
        Some(salvar) => {
            salvar(ag.sessao.apresentacao(), &caminho)?;
            std::fs::metadata(&caminho).map_or(0, |m| m.len() as usize)
        }
        None => featherslide_io::documentos::salvar(ag.sessao.apresentacao(), &caminho)?,
    };
    ag.sessao.marcar_gravado();
    ag.arquivo = Some(caminho.clone());
    Ok(texto(&json!({ "ok": true, "arquivo": caminho.display().to_string(), "bytes": tamanho })))
}

fn slide_importar(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    sem_trocar_ao_vivo(ag)?;
    let caminho = args.get("caminho").and_then(Value::as_str).ok_or("Faltou o argumento `caminho`.")?;
    let bytes = ler_arquivo(caminho)?;
    let ap = if caminho.to_lowercase().ends_with(".pptx") {
        featherslide_io::pptx::ler(&bytes)?
    } else if caminho.to_lowercase().ends_with(".odp") {
        featherslide_io::odp::ler(&bytes)?
    } else {
        return Err("Extensão não suportada. Use um arquivo .pptx ou .odp.".into());
    };
    ag.sessao = Sessao::nova(ap);
    ag.arquivo = None;
    let est = ag.sessao.estado();
    Ok(texto(&json!({
        "ok": true,
        "importado_de": caminho,
        "titulo": est.titulo,
        "total_slides": est.slides.len(),
        "proporcao": est.proporcao,
    })))
}

// ------------------------------------------------------------------ Consulta e Visualização

fn slide_resumo(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let ap = ag.sessao.apresentacao();
    if let Some(num) = args.get("slide").and_then(Value::as_u64) {
        let i = (num as usize).checked_sub(1).ok_or("O número do slide deve ser 1 ou maior.")?;
        let s = ap.slides.get(i).ok_or_else(|| format!("Slide {num} não existe."))?;
        return Ok(texto(&json!({
            "slide": num,
            "id": s.id,
            "layout": s.layout,
            "fundo": s.fundo,
            "oculto": s.oculto,
            "notas": s.notas,
            "total_elementos": s.elementos.len(),
            "elementos": s.elementos.iter().map(|e| json!({
                "id": e.id,
                "tipo": e.tipo.nome(),
                "x": e.x,
                "y": e.y,
                "largura": e.largura,
                "altura": e.altura,
                "rotacao": e.rotacao,
                "texto": e.texto,
                "dados": match e.tipo {
                    Tipo::Tabela => json!(featherslide_core::dados::ler_tabela(e)),
                    Tipo::Grafico => {
                        let g = featherslide_core::dados::ler_grafico(e);
                        json!({ "tipo": g.tipo, "titulo": g.titulo, "linhas": g.grade })
                    }
                    _ => Value::Null,
                },
                "preenchimento": e.preenchimento,
                "contorno": e.contorno,
                "espessura": e.espessura,
                "estilo": {
                    "fonte": e.estilo.fonte,
                    "tamanho": e.estilo.tamanho,
                    "cor": e.estilo.cor,
                    "negrito": e.estilo.negrito,
                    "italico": e.estilo.italico,
                    "sublinhado": e.estilo.sublinhado,
                }
            })).collect::<Vec<_>>(),
        })));
    }

    let est = ag.sessao.estado();
    let lista_slides: Vec<Value> = ap.slides.iter().enumerate().map(|(idx, s)| {
        let preview = s.elementos.iter().find(|e| !e.texto.is_empty()).map(|e| e.texto.as_str()).unwrap_or("");
        json!({
            "slide": idx + 1,
            "id": s.id,
            "layout": s.layout,
            "elementos": s.elementos.len(),
            "texto_principal": preview,
            "tem_notas": !s.notas.is_empty(),
            "oculto": s.oculto,
        })
    }).collect();

    Ok(texto(&json!({
        "arquivo": ag.arquivo.as_ref().map(|p| p.display().to_string()),
        "titulo": est.titulo,
        "proporcao": est.proporcao,
        "total_slides": est.slides.len(),
        "slide_atual": est.atual + 1,
        "sujo": est.sujo,
        "slides": lista_slides,
        "layouts_disponiveis": featherslide_core::layouts::LAYOUTS,
    })))
}

fn slide_ver(ag: &mut Agente, fonte: &Fonte, args: &Value) -> Result<Conteudo, String> {
    if let Some(num) = args.get("slide").and_then(Value::as_u64) {
        navegar_slide(&mut ag.sessao, Some(num as usize))?;
    }
    let i = ag.sessao.atual();
    let quadro = ag.sessao.quadro(i, None, false)?.ok_or("Não foi possível gerar quadro do slide.")?;
    let larg = args.get("largura_px").and_then(Value::as_u64).unwrap_or(1000) as u32;
    let rotulos = args.get("rotulos").and_then(Value::as_bool).unwrap_or(true);
    let bytes_png = renderizar_png(&quadro, larg, rotulos, fonte)?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes_png);
    // O tamanho de verdade, do cabeçalho do PNG (o pedido passa por limites).
    let px = |k: usize| bytes_png.get(k..k + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let legenda = format!("Slide {}/{} ({}×{} px). {}", i + 1, ag.sessao.apresentacao().slides.len(), px(16), px(20), if rotulos { "Rótulos #id indicam o ID de cada elemento." } else { "" });

    Ok(vec![
        json!({
            "type": "image",
            "data": b64,
            "mimeType": "image/png"
        }),
        json!({
            "type": "text",
            "text": legenda
        }),
    ])
}

// ------------------------------------------------------------------ Manipulação de Slides

fn slide_inserir(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    if let Some(depois) = args.get("depois_de").and_then(Value::as_u64) {
        navegar_slide(&mut ag.sessao, Some(depois as usize))?;
    }
    let layout = args.get("layout").and_then(Value::as_str).unwrap_or("titulo_conteudo");
    if !featherslide_core::layouts::LAYOUTS.contains(&layout) {
        return Err(format!("Layout desconhecido: \"{layout}\". Use um destes: {}.", featherslide_core::layouts::LAYOUTS.join(", ")));
    }
    let mud = ag.sessao.slide_novo(layout)?;
    let atual = ag.sessao.atual() + 1;
    Ok(texto(&json!({ "ok": true, "slide": atual, "layout": layout, "versao": mud.versao })))
}

fn slide_duplicar(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    let mud = ag.sessao.slide_duplicar()?;
    let atual = ag.sessao.atual() + 1;
    Ok(texto(&json!({ "ok": true, "slide_duplicado": atual, "versao": mud.versao })))
}

fn slide_excluir(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    let mud = ag.sessao.slide_excluir()?;
    let total = ag.sessao.apresentacao().slides.len();
    Ok(texto(&json!({ "ok": true, "total_restante": total, "versao": mud.versao })))
}

fn slide_mover(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let de = args.get("de").and_then(Value::as_u64).ok_or("Faltou o argumento `de`.")? as usize;
    let para = args.get("para").and_then(Value::as_u64).ok_or("Faltou o argumento `para`.")? as usize;
    if de == 0 || para == 0 {
        return Err("Os índices 'de' e 'para' devem ser 1 ou maiores.".into());
    }
    let mud = ag.sessao.slide_mover(de - 1, para - 1)?;
    Ok(texto(&json!({ "ok": true, "de": de, "para": para, "versao": mud.versao })))
}

fn slide_layout(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    let layout = args.get("layout").and_then(Value::as_str).ok_or("Faltou o argumento `layout`.")?;
    let mud = ag.sessao.slide_layout(layout)?;
    Ok(texto(&json!({ "ok": true, "slide": ag.sessao.atual() + 1, "layout": layout, "versao": mud.versao })))
}

fn slide_fundo(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    let cor = args.get("cor").and_then(Value::as_str).ok_or("Faltou o argumento `cor`.")?;
    conferir_cor("cor", cor)?;
    let todos = args.get("todos").and_then(Value::as_bool).unwrap_or(false);
    let mud = ag.sessao.slide_fundo(cor, todos)?;
    Ok(texto(&json!({ "ok": true, "cor": cor, "todos": todos, "versao": mud.versao })))
}

fn slide_notas(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    let notas = args.get("notas").and_then(Value::as_str).ok_or("Faltou o argumento `notas`.")?;
    let mud = ag.sessao.notas_definir(notas)?;
    Ok(texto(&json!({ "ok": true, "slide": ag.sessao.atual() + 1, "versao": mud.versao })))
}

// ------------------------------------------------------------------ Elementos

/// Lê e confere a formatação pedida antes de mexer no slide: valor errado ("center", "azul") é erro,
/// não um "ok" que ignora o pedido.
fn formatos_pedidos(args: &Value) -> Result<Vec<Formatacao>, String> {
    let txt = |k: &str| args.get(k).and_then(Value::as_str);
    let num = |k: &str| args.get(k).and_then(Value::as_f64).map(|v| v as f32);
    let mut f = Vec::new();
    if let Some(v) = txt("fonte") {
        f.push(Formatacao::Fonte(v.into()));
    }
    if let Some(v) = num("tamanho") {
        f.push(Formatacao::Tamanho(v));
    }
    for campo in ["cor", "preenchimento", "contorno"] {
        if let Some(c) = txt(campo) {
            conferir_cor(campo, c)?;
            f.push(match campo {
                "cor" => Formatacao::CorDoTexto(c.into()),
                "preenchimento" => Formatacao::Preenchimento(c.into()),
                _ => Formatacao::Contorno(c.into()),
            });
        }
    }
    if let Some(v) = num("espessura") {
        f.push(Formatacao::Espessura(v));
    }
    if let Some(a) = txt("alinhamento") {
        f.push(Formatacao::Alinhar(match a {
            "esquerda" => Alinhamento::Esquerda,
            "centro" => Alinhamento::Centro,
            "direita" => Alinhamento::Direita,
            "justificado" => Alinhamento::Justificado,
            _ => return Err(format!("Alinhamento desconhecido: \"{a}\". Use 'esquerda', 'centro', 'direita' ou 'justificado'.")),
        }));
    }
    if let Some(v) = txt("vertical") {
        f.push(Formatacao::Vertical(match v {
            "topo" => Vertical::Topo,
            "meio" => Vertical::Meio,
            "base" => Vertical::Base,
            _ => return Err(format!("Alinhamento vertical desconhecido: \"{v}\". Use 'topo', 'meio' ou 'base'.")),
        }));
    }
    Ok(f)
}

fn aplicar_formatos(ag: &mut Agente, args: &Value, formatos: Vec<Formatacao>) -> Result<(), String> {
    for f in formatos {
        ag.sessao.formatar(f)?;
    }
    // No motor estes três alternam; o agente pede o estado (`true`/`false`), então só alterna se for diferente.
    let sel = ag.sessao.estado().selecao;
    let estilo = ag.sessao.slide().elementos.iter().find(|e| sel.contains(&e.id)).map(|e| e.estilo.clone()).unwrap_or_default();
    for (nome, atual, f) in [("negrito", estilo.negrito, Formatacao::Negrito), ("italico", estilo.italico, Formatacao::Italico), ("sublinhado", estilo.sublinhado, Formatacao::Sublinhado)] {
        if args.get(nome).and_then(Value::as_bool).is_some_and(|quer| quer != atual) {
            ag.sessao.formatar(f)?;
        }
    }
    Ok(())
}

fn slide_elemento_inserir(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;

    let nome_tipo = args.get("tipo").and_then(Value::as_str).ok_or("Faltou o argumento `tipo`.")?;
    let tipo = Tipo::pelo_nome(nome_tipo).ok_or_else(|| {
        let nomes: Vec<&str> = Tipo::TODOS.iter().map(|t| t.nome()).collect();
        format!("Tipo desconhecido: '{nome_tipo}'. Use um destes: {}.", nomes.join(", "))
    })?;

    let rect = match (args.get("x").and_then(Value::as_f64), args.get("y").and_then(Value::as_f64), args.get("largura").and_then(Value::as_f64), args.get("altura").and_then(Value::as_f64)) {
        (Some(x), Some(y), Some(w), Some(h)) => Some([x as f32, y as f32, w as f32, h as f32]),
        (None, None, None, None) => None,
        _ => return Err("Informe x, y, largura e altura juntos (ou nenhum deles, para o tamanho padrão no meio do slide).".into()),
    };
    let img = args.get("imagem").and_then(Value::as_str).map(imagem_do_pedido).transpose()?;
    let formatos = formatos_pedidos(args)?;
    // Antes de inserir: o erro depois deixava o elemento no slide, e a nova tentativa o duplicava.
    if args.get("texto").and_then(Value::as_str).is_some() && !tipo.aceita_texto() {
        return Err(format!("O tipo '{nome_tipo}' não leva texto; nada foi inserido. Tabela e gráfico se preenchem com slide_dados."));
    }

    ag.sessao.elemento_inserir(tipo, rect, img)?;
    let id = *ag.sessao.estado().selecao.first().ok_or("Erro ao obter elemento inserido.")?;

    if let Some(txt) = args.get("texto").and_then(Value::as_str) {
        ag.sessao.texto_definir(id, txt)?;
    }
    aplicar_formatos(ag, args, formatos)?;

    Ok(texto(&json!({
        "ok": true,
        "id": id,
        "slide": ag.sessao.atual() + 1,
        "tipo": nome_tipo,
    })))
}

fn slide_elemento_editar(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Faltou o argumento `id`.")?;
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    let formatos = formatos_pedidos(args)?;
    ir_ao_elemento(ag, id)?;

    let elem_atual = ag.sessao.slide().elementos.iter().find(|e| e.id == id).cloned().ok_or("Elemento não encontrado no slide.")?;
    let novo_x = args.get("x").and_then(Value::as_f64).map(|v| v as f32).unwrap_or(elem_atual.x);
    let novo_y = args.get("y").and_then(Value::as_f64).map(|v| v as f32).unwrap_or(elem_atual.y);
    let novo_w = args.get("largura").and_then(Value::as_f64).map(|v| v as f32).unwrap_or(elem_atual.largura);
    let novo_h = args.get("altura").and_then(Value::as_f64).map(|v| v as f32).unwrap_or(elem_atual.altura);

    if (novo_x != elem_atual.x) || (novo_y != elem_atual.y) || (novo_w != elem_atual.largura) || (novo_h != elem_atual.altura) {
        ag.sessao.elemento_geometria(id, [novo_x, novo_y, novo_w, novo_h])?;
    }
    if let Some(rot) = args.get("rotacao").and_then(Value::as_f64) {
        ag.sessao.elemento_rotacao(id, rot as f32)?;
    }
    if let Some(txt) = args.get("texto").and_then(Value::as_str) {
        ag.sessao.texto_definir(id, txt)?;
    }
    aplicar_formatos(ag, args, formatos)?;

    Ok(texto(&json!({ "ok": true, "id": id, "slide": ag.sessao.atual() + 1 })))
}

fn slide_elemento_excluir(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Faltou o argumento `id`.")?;
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    ir_ao_elemento(ag, id)?;
    // Um passo de fluxograma sai e o desenho se refaz; a resposta diz o que saiu.
    let excluidos = ag.sessao.estado().selecao;
    let mud = ag.sessao.selecao_excluir()?;
    Ok(texto(&json!({ "ok": true, "excluido": id, "excluidos": excluidos, "versao": mud.versao })))
}

/// A grade pedida em `linhas`: células em texto ou número, linhas completadas até a mais larga, nos tetos da tabela.
fn grade_pedida(args: &Value) -> Result<featherslide_core::dados::Grade, String> {
    use featherslide_core::dados::{COLUNAS_MAX, LINHAS_MAX};
    let linhas = args.get("linhas").and_then(Value::as_array).ok_or("Faltou o argumento `linhas` (lista de linhas).")?;
    if linhas.is_empty() || linhas.len() > LINHAS_MAX {
        return Err(format!("`linhas` precisa ter de 1 a {LINHAS_MAX} linhas."));
    }
    let mut grade = Vec::with_capacity(linhas.len());
    for (i, linha) in linhas.iter().enumerate() {
        let celulas = linha.as_array().ok_or_else(|| format!("A linha {} não é uma lista de células.", i + 1))?;
        if celulas.len() > COLUNAS_MAX {
            return Err(format!("A linha {} passa de {COLUNAS_MAX} colunas.", i + 1));
        }
        let linha: Vec<String> = celulas.iter().map(|c| match c {
            // Sem caracteres de controle: \u{1}/\u{2} marcam célula mesclada no modelo.
            Value::String(t) => Ok(t.chars().filter(|ch| !ch.is_control() || *ch == '\n').collect()),
            Value::Number(n) => Ok(n.to_string()),
            Value::Null => Ok(String::new()),
            _ => Err(format!("A linha {} tem uma célula que não é texto nem número.", i + 1)),
        }).collect::<Result<_, String>>()?;
        grade.push(linha);
    }
    let largura = grade.iter().map(Vec::len).max().unwrap_or(0);
    if largura == 0 {
        return Err("A grade não tem nenhuma célula.".into());
    }
    for linha in &mut grade {
        linha.resize(largura, String::new());
    }
    Ok(grade)
}

fn slide_dados(ag: &mut Agente, args: &Value) -> Result<Conteudo, String> {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Faltou o argumento `id`.")?;
    let opt = args.get("slide").and_then(Value::as_u64).map(|n| n as usize);
    navegar_slide(&mut ag.sessao, opt)?;
    let grade = grade_pedida(args)?;
    ir_ao_elemento(ag, id)?;
    let tipo = ag.sessao.slide().elementos.iter().find(|e| e.id == id).map(|e| e.tipo).ok_or("Elemento não encontrado no slide.")?;
    let (linhas, colunas) = (grade.len(), grade[0].len());
    let mud = match tipo {
        Tipo::Tabela => {
            if args.get("tipo").and_then(Value::as_str).is_some() || args.get("titulo").and_then(Value::as_str).is_some() {
                return Err("`tipo` e `titulo` são só de gráfico; numa tabela, o título vai na 1ª linha.".into());
            }
            ag.sessao.tabela_dados_definir(id, &featherslide_core::dados::gravar_tabela(&grade))?
        }
        Tipo::Grafico => {
            let mut g = ag.sessao.grafico_dados(id).ok_or("Elemento não encontrado no slide.")?;
            if let Some(t) = args.get("tipo").and_then(Value::as_str) {
                g.tipo = t.into();
            }
            if let Some(t) = args.get("titulo").and_then(Value::as_str) {
                g.titulo = t.into();
            }
            g.grade = grade;
            let tipo = g.tipo.clone();
            ag.sessao.grafico_definir(id, g).map_err(|e| format!("{e} Use 'colunas', 'barras', 'linhas', 'area', 'pizza', 'rosca', 'dispersao' ou 'radar' (tipo pedido: '{tipo}')."))?
        }
        outro => return Err(format!("O elemento #{id} é '{}', não uma tabela nem um gráfico.", outro.nome())),
    };
    Ok(texto(&json!({ "ok": true, "id": id, "linhas": linhas, "colunas": colunas, "versao": mud.versao })))
}

fn slide_desfazer(ag: &mut Agente) -> Result<Conteudo, String> {
    match ag.sessao.desfazer() {
        Some(mud) => Ok(texto(&json!({ "ok": true, "desfeito": true, "versao": mud.versao }))),
        None => Ok(texto(&json!({ "ok": true, "desfeito": false, "mensagem": "Nada a desfazer." }))),
    }
}

// ------------------------------------------------------------------ Despacho Geral

pub fn chamar(ag: &mut Agente, fonte: &Fonte, nome: &str, args: &Value) -> Result<Conteudo, String> {
    conferir_argumentos(nome, args)?;
    match nome {
        "slide_abrir" => slide_abrir(ag, args),
        "slide_novo" => slide_novo(ag, args),
        "slide_salvar" => slide_salvar(ag, args),
        "slide_importar" => slide_importar(ag, args),
        "slide_resumo" => slide_resumo(ag, args),
        "slide_ver" => slide_ver(ag, fonte, args),
        "slide_inserir" => slide_inserir(ag, args),
        "slide_duplicar" => slide_duplicar(ag, args),
        "slide_excluir" => slide_excluir(ag, args),
        "slide_mover" => slide_mover(ag, args),
        "slide_layout" => slide_layout(ag, args),
        "slide_fundo" => slide_fundo(ag, args),
        "slide_notas" => slide_notas(ag, args),
        "slide_elemento_inserir" => slide_elemento_inserir(ag, args),
        "slide_elemento_editar" => slide_elemento_editar(ag, args),
        "slide_elemento_excluir" => slide_elemento_excluir(ag, args),
        "slide_dados" => slide_dados(ag, args),
        "slide_desfazer" => slide_desfazer(ag),
        outro => Err(format!("Ferramenta desconhecida: `{outro}`")),
    }
}
