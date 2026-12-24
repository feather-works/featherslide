//! Testes integrados do servidor MCP do FeatherSlide em modo isolado (stdio / chamadas diretas).

use featherslide_mcp::agente::Agente;
use featherslide_mcp::fonte::Fonte;
use featherslide_mcp::rpc;
use serde_json::{json, Value};

fn chamar(ag: &mut Agente, fonte: &Fonte, id: i64, ferramenta: &str, args: Value) -> Value {
    let msg = json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": {
            "name": ferramenta,
            "arguments": args
        }
    });
    rpc::atender(ag, fonte, &msg).expect("Resposta esperada para tools/call")
}

#[test]
fn ciclo_de_edicao_e_arquivos_no_mcp() {
    let mut ag = Agente::default();
    let fonte = Fonte::Basica;

    // 1. Nova apresentação
    let r_novo = chamar(&mut ag, &fonte, 1, "slide_novo", json!({ "proporcao": "16:9" }));
    assert_eq!(r_novo["result"]["isError"], false);

    // 2. Resumo da apresentação
    let r_resumo = chamar(&mut ag, &fonte, 2, "slide_resumo", json!({}));
    assert_eq!(r_resumo["result"]["isError"], false);
    let texto_resumo = r_resumo["result"]["content"][0]["text"].as_str().unwrap();
    assert!(texto_resumo.contains("total_slides"));

    // 3. Inserir slide
    let r_ins = chamar(&mut ag, &fonte, 3, "slide_inserir", json!({ "layout": "dois_conteudos" }));
    assert_eq!(r_ins["result"]["isError"], false);
    // Layout que não existe é erro, não um slide em branco com "ok".
    let r_ruim = chamar(&mut ag, &fonte, 30, "slide_inserir", json!({ "layout": "duas_colunas" }));
    assert_eq!(r_ruim["result"]["isError"], true);

    // 4. Inserir elemento (retângulo com texto)
    let r_elem = chamar(&mut ag, &fonte, 4, "slide_elemento_inserir", json!({
        "tipo": "retangulo",
        "x": 100.0,
        "y": 150.0,
        "largura": 300.0,
        "altura": 120.0,
        "texto": "Bloco de Teste MCP",
        "preenchimento": "#4285f4",
        "contorno": "#1a56c4",
        "espessura": 2.0
    }));
    assert_eq!(r_elem["result"]["isError"], false);
    let id_elem: u64 = serde_json::from_str::<Value>(r_elem["result"]["content"][0]["text"].as_str().unwrap()).unwrap()["id"].as_u64().unwrap();

    // 5. Editar elemento
    let r_edit = chamar(&mut ag, &fonte, 5, "slide_elemento_editar", json!({
        "id": id_elem,
        "texto": "Texto Atualizado pela IA",
        "largura": 350.0
    }));
    assert_eq!(r_edit["result"]["isError"], false);

    // 6. Visualizar slide gerando imagem PNG
    let r_ver = chamar(&mut ag, &fonte, 6, "slide_ver", json!({ "largura_px": 640 }));
    assert_eq!(r_ver["result"]["isError"], false);
    let conteudo = r_ver["result"]["content"].as_array().unwrap();
    assert_eq!(conteudo[0]["type"], "image");
    assert_eq!(conteudo[0]["mimeType"], "image/png");
    let b64 = conteudo[0]["data"].as_str().unwrap();
    assert!(!b64.is_empty());

    // 7. Salvar e reabrir
    let pasta = std::env::temp_dir().join(format!("teste_mcp_fsdz_{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let arq = pasta.join("apresentacao_teste.fsdz");
    let r_salvar = chamar(&mut ag, &fonte, 7, "slide_salvar", json!({
        "caminho": arq.to_str().unwrap(),
        "sobrescrever": true
    }));
    assert_eq!(r_salvar["result"]["isError"], false);
    assert!(arq.exists());

    let r_abrir = chamar(&mut ag, &fonte, 8, "slide_abrir", json!({
        "caminho": arq.to_str().unwrap()
    }));
    assert_eq!(r_abrir["result"]["isError"], false);

    // 8. Desfazer
    let r_desfazer = chamar(&mut ag, &fonte, 9, "slide_desfazer", json!({}));
    assert_eq!(r_desfazer["result"]["isError"], false);

    let _ = std::fs::remove_dir_all(&pasta);
}

fn resposta(r: &Value) -> Value {
    serde_json::from_str(r["result"]["content"][0]["text"].as_str().unwrap_or("{}")).unwrap_or(Value::Null)
}

#[test]
fn negrito_pede_o_estado_e_ao_vivo_nao_troca_o_documento() {
    let mut ag = Agente::default();
    let fonte = Fonte::Basica;
    let r = chamar(&mut ag, &fonte, 1, "slide_elemento_inserir", json!({ "tipo": "texto", "texto": "Oi", "x": 10.0, "y": 10.0, "largura": 200.0, "altura": 50.0 }));
    let id = resposta(&r)["id"].as_u64().expect("id do elemento");
    let negrito = |ag: &Agente| ag.sessao.slide().elementos.iter().find(|e| e.id == id).unwrap().estilo.negrito;
    for _ in 0..2 {
        chamar(&mut ag, &fonte, 2, "slide_elemento_editar", json!({ "id": id, "negrito": true }));
        assert!(negrito(&ag), "pedir negrito duas vezes deixa negrito");
    }
    chamar(&mut ag, &fonte, 3, "slide_elemento_editar", json!({ "id": id, "negrito": false }));
    assert!(!negrito(&ag));

    // A legenda diz o tamanho gerado (o pedido de 5 px vira o mínimo).
    let ver = chamar(&mut ag, &fonte, 4, "slide_ver", json!({ "largura_px": 5 }));
    let legenda = ver["result"]["content"].as_array().unwrap().iter().find_map(|c| c["text"].as_str()).unwrap().to_string();
    assert!(legenda.contains("320×180"), "{legenda}");

    ag.ao_vivo = true;
    let n = ag.sessao.apresentacao().slides[0].elementos.len();
    let r = chamar(&mut ag, &fonte, 5, "slide_novo", json!({}));
    assert_eq!(r["result"]["isError"], true);
    assert_eq!(ag.sessao.apresentacao().slides[0].elementos.len(), n, "o documento da janela ficou");
}

#[test]
fn argumento_errado_e_erro_sem_mudar_nada() {
    let mut ag = Agente::default();
    let fonte = Fonte::Basica;
    let r = chamar(&mut ag, &fonte, 1, "slide_elemento_inserir", json!({ "tipo": "texto", "texto": "Oi" }));
    let id = resposta(&r)["id"].as_u64().expect("id do elemento");
    let versao = ag.sessao.estado().versao;
    let erro = |r: &Value| r["result"]["content"][0]["text"].as_str().unwrap_or("").to_string();
    for (args, trecho) in [
        (json!({ "id": id, "bold": true }), "Argumento desconhecido `bold`"),
        (json!({ "id": id, "tamanho": "24" }), "`tamanho`"),
        (json!({ "id": id, "alinhamento": "center" }), "'justificado'"),
        (json!({ "id": id, "cor": "azul" }), "#rrggbb"),
        (json!({ "id": id, "cor": "#12345", "texto": "não muda" }), "#rrggbb"),
        (json!({ "texto": "sem id" }), "Faltou o argumento `id`"),
    ] {
        let r = chamar(&mut ag, &fonte, 2, "slide_elemento_editar", args.clone());
        assert_eq!(r["result"]["isError"], true, "{args}");
        assert!(erro(&r).contains(trecho), "{args}: {}", erro(&r));
    }
    assert_eq!(ag.sessao.estado().versao, versao, "pedido recusado não mexe no slide");

    let r = chamar(&mut ag, &fonte, 3, "slide_elemento_inserir", json!({ "tipo": "circulo_x" }));
    assert!(erro(&r).contains("coracao"), "a lista de tipos vem no erro: {}", erro(&r));
    let r = chamar(&mut ag, &fonte, 4, "slide_elemento_inserir", json!({ "tipo": "retangulo", "x": 10.0, "y": 10.0 }));
    assert_eq!(r["result"]["isError"], true, "geometria pela metade");
    let n = ag.sessao.slide().elementos.len();
    let r = chamar(&mut ag, &fonte, 5, "slide_elemento_inserir", json!({ "tipo": "retangulo", "preenchimento": "vermelho" }));
    assert_eq!(r["result"]["isError"], true);
    assert_eq!(ag.sessao.slide().elementos.len(), n, "cor ruim não deixa um retângulo pela metade");

    for tipo in ["linha", "tabela", "grafico"] {
        let r = chamar(&mut ag, &fonte, 5, "slide_elemento_inserir", json!({ "tipo": tipo, "texto": "Oi" }));
        assert!(r["result"]["isError"] == true && erro(&r).contains("não leva texto"), "{tipo}: {}", erro(&r));
    }
    assert_eq!(ag.sessao.slide().elementos.len(), n, "texto em tipo sem texto não deixa o elemento no slide");
    let falso = std::env::temp_dir().join(format!("featherslide-falso-{}.pptx", std::process::id()));
    let r = chamar(&mut ag, &fonte, 5, "slide_salvar", json!({ "caminho": falso }));
    assert!(r["result"]["isError"] == true && !falso.exists(), "não grava .fsdz com nome de .pptx");

    // Justificado e nulo (= não informado) passam.
    let r = chamar(&mut ag, &fonte, 6, "slide_elemento_editar", json!({ "id": id, "alinhamento": "justificado", "cor": null, "slide": null }));
    assert_eq!(r["result"]["isError"], false, "{}", erro(&r));
}

#[test]
fn imagem_por_caminho_e_excluir_em_outro_slide() {
    let mut ag = Agente::default();
    let fonte = Fonte::Basica;
    let pasta = std::env::temp_dir().join(format!("teste_mcp_img_{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let png = pasta.join("ponto.png");
    image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255])).save(&png).unwrap();
    let falso = pasta.join("nada.png");
    std::fs::write(&falso, b"isto nao e imagem").unwrap();

    let r = chamar(&mut ag, &fonte, 1, "slide_elemento_inserir", json!({ "tipo": "imagem", "imagem": png.to_str().unwrap() }));
    assert_eq!(r["result"]["isError"], false, "{r}");
    let id = resposta(&r)["id"].as_u64().unwrap();
    let e = ag.sessao.slide().elementos.iter().find(|e| e.id == id).unwrap();
    assert!(e.imagem.starts_with("data:image/png;base64,"), "o arquivo virou data URL");
    // 8000 × 6000 = 48 MP: o PNG é leve (uma cor só), mas decodificado teria 192 MB.
    let enorme = pasta.join("enorme.png");
    image::GrayImage::new(8000, 6000).save(&enorme).unwrap();
    for ruim in [falso.to_str().unwrap(), "/nao/existe.png", "data:text/plain;base64,AAAA", enorme.to_str().unwrap()] {
        let r = chamar(&mut ag, &fonte, 2, "slide_elemento_inserir", json!({ "tipo": "imagem", "imagem": ruim }));
        assert_eq!(r["result"]["isError"], true, "{ruim}");
    }

    // Excluir acha o elemento em outro slide, como o editar.
    chamar(&mut ag, &fonte, 3, "slide_inserir", json!({ "layout": "em_branco" }));
    let r = chamar(&mut ag, &fonte, 4, "slide_elemento_excluir", json!({ "id": id }));
    assert_eq!(r["result"]["isError"], false, "{r}");
    assert!(ag.sessao.apresentacao().slides.iter().all(|s| s.elementos.iter().all(|e| e.id != id)));

    // slide_abrir com .pptx importa em vez de falhar como .fsdz.
    let r = chamar(&mut ag, &fonte, 5, "slide_abrir", json!({ "caminho": pasta.join("x.pptx").to_str().unwrap() }));
    let texto = r["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(!texto.contains("fsdz"), "{texto}");
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn slide_dados_preenche_tabela_e_grafico() {
    let mut ag = Agente::default();
    let fonte = Fonte::Basica;
    let id_de = |r: &Value| resposta(r)["id"].as_u64().expect("id");
    let tabela = id_de(&chamar(&mut ag, &fonte, 1, "slide_elemento_inserir", json!({ "tipo": "tabela" })));
    let r = chamar(&mut ag, &fonte, 2, "slide_dados", json!({ "id": tabela, "linhas": [["Região", "Vendas"], ["Norte", 10], ["Sul"]] }));
    assert_eq!(r["result"]["isError"], false, "{r}");
    assert_eq!(ag.sessao.tabela_celula_texto(tabela, 1, 1).as_deref(), Some("10"), "número vira texto");
    assert_eq!(ag.sessao.tabela_celula_texto(tabela, 2, 1).as_deref(), Some(""), "linha curta completada");
    let r = chamar(&mut ag, &fonte, 3, "slide_dados", json!({ "id": tabela, "linhas": [["a"]], "titulo": "x" }));
    assert_eq!(r["result"]["isError"], true, "título é só de gráfico");

    let grafico = id_de(&chamar(&mut ag, &fonte, 4, "slide_elemento_inserir", json!({ "tipo": "grafico" })));
    let r = chamar(&mut ag, &fonte, 5, "slide_dados", json!({ "id": grafico, "tipo": "pizza", "titulo": "Vendas", "linhas": [["", "2026"], ["Norte", 12.5], ["Sul", 7]] }));
    assert_eq!(r["result"]["isError"], false, "{r}");
    let g = ag.sessao.grafico_dados(grafico).unwrap();
    assert_eq!((g.tipo.as_str(), g.titulo.as_str(), g.grade[1][1].as_str()), ("pizza", "Vendas", "12.5"));
    let r = chamar(&mut ag, &fonte, 6, "slide_dados", json!({ "id": grafico, "tipo": "bolhas", "linhas": [["a"]] }));
    assert_eq!(r["result"]["isError"], true);
    assert_eq!(ag.sessao.grafico_dados(grafico).unwrap().tipo, "pizza", "tipo ruim não mexe");

    // O resumo do slide mostra a grade.
    let r = chamar(&mut ag, &fonte, 7, "slide_resumo", json!({ "slide": 1 }));
    assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("Norte"));
    // Outro elemento e grade ruim são erros.
    let caixa = id_de(&chamar(&mut ag, &fonte, 8, "slide_elemento_inserir", json!({ "tipo": "texto" })));
    assert_eq!(chamar(&mut ag, &fonte, 9, "slide_dados", json!({ "id": caixa, "linhas": [["a"]] }))["result"]["isError"], true);
    assert_eq!(chamar(&mut ag, &fonte, 10, "slide_dados", json!({ "id": tabela, "linhas": [] }))["result"]["isError"], true);
    assert_eq!(chamar(&mut ag, &fonte, 11, "slide_dados", json!({ "id": tabela, "linhas": "a;b" }))["result"]["isError"], true);
}

#[test]
fn peca_de_grupo_muda_sozinha() {
    let mut ag = Agente::default();
    let fonte = Fonte::Basica;
    chamar(&mut ag, &fonte, 1, "slide_inserir", json!({ "layout": "em_branco" }));
    let id_de = |r: &Value| resposta(r)["id"].as_u64().expect("id");
    let a = id_de(&chamar(&mut ag, &fonte, 2, "slide_elemento_inserir", json!({ "tipo": "retangulo", "x": 10.0, "y": 10.0, "largura": 50.0, "altura": 50.0 })));
    let b = id_de(&chamar(&mut ag, &fonte, 3, "slide_elemento_inserir", json!({ "tipo": "retangulo", "x": 100.0, "y": 10.0, "largura": 50.0, "altura": 50.0 })));
    ag.sessao.selecionar_tudo();
    ag.sessao.agrupar().unwrap();
    let cor = |ag: &Agente, id: u64| ag.sessao.slide().elementos.iter().find(|e| e.id == id).map(|e| e.preenchimento.clone());
    let antes = cor(&ag, b);
    let r = chamar(&mut ag, &fonte, 4, "slide_elemento_editar", json!({ "id": a, "preenchimento": "#ff0000" }));
    assert_eq!(r["result"]["isError"], false, "{r}");
    assert_eq!(cor(&ag, a).as_deref(), Some("#ff0000"));
    assert_eq!(cor(&ag, b), antes, "a outra peça do grupo não muda");
    let r = chamar(&mut ag, &fonte, 5, "slide_elemento_excluir", json!({ "id": a }));
    assert_eq!(resposta(&r)["excluidos"], json!([a]));
    assert!(cor(&ag, b).is_some(), "a outra peça fica");
}
