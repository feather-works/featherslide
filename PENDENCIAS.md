# Pendências — FeatherSlide

Lista do loop de desenvolvimento (`../LOOP-FEATHER.md`). O histórico longo fica em `CLAUDE.md`.

## Abertas

- **Fluxograma no slide:** acrescentar um passo refaz o layout inteiro (um passo arrastado sozinho volta ao
  lugar; o desenho todo arrastado fica onde foi posto). Laço só pelo botão direito ("Voltar para:"), e só para passos de nome único (os novos já nascem
  numerados: "Novo passo 2"…).
- **Diagramas:** o "+" acrescenta só no fim (sem escolher o item, porque clicar pega o grupo todo).
- **Caminhos no `.pptx`:** a seta reta de um `#CON` sai como `p:cxnSp` `straightConnector1` presa às formas
  (`stCxn`/`endCxn`, conferido no LibreOffice: vira conector colado). Ficam como `a:custGeom` soltos: setas com
  dobra/curva (o "Não" do fluxograma, cotovelo, curvo) e pontas em formas de pontos desconhecidos (só retângulos,
  losango, elipse e documento). Regra par/ímpar (furos de SVG) não existe no `.pptx`. Não conferido no PowerPoint.
- **Comentários no `.pptx`:** gravados no formato antigo (`p:cm`), sem o "resolvido".
- **Loop / ChatGPT:** funciona servindo a captura por `python3 -I -m http.server --bind 127.0.0.1` e abrindo
  `http://127.0.0.1:PORTA/tela.png` no Chrome (screenshot → `upload_image`). A imagem chega pequena (aba de 463 px).
