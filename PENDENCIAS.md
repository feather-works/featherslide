# Pendências — FeatherSlide

Lista do loop de desenvolvimento (`../LOOP-FEATHER.md`). O histórico longo fica em `CLAUDE.md`.

## Abertas

- **Fluxograma no slide:** acrescentar um passo refaz o layout inteiro (um passo arrastado sozinho volta ao
  lugar; o desenho todo arrastado fica onde foi posto). Laço só pelo botão direito ("Voltar para:"), e só para passos de nome único (os novos já nascem
  numerados: "Novo passo 2"…).
- **Diagramas:** o "+" acrescenta só no fim (sem escolher o item, porque clicar pega o grupo todo).
- **Caminhos no `.pptx`:** setas de um `#CON` feitas de retas saem como `p:cxnSp` presas às formas
  (`stCxn`/`endCxn`): `straightConnector1` e `bentConnector2/3/4`, com o giro (`rot`) e os espelhos que levam a
  forma pronta aos pontos (conferido no LibreOffice: fluxograma em pé, deitado e em colunas viram conectores colados).
  Ficam como `a:custGeom` soltos: curvas, mais de três dobras, e pontas em formas de pontos desconhecidos (só
  retângulos, losango, elipse, documento, placa). Ao abrir um `.pptx`, só a seta reta que a nossa rota refaz igual volta presa
  (`mod.rs::prender_conectores`); as dobradas voltam soltas. Regra par/ímpar (furos de SVG) não existe no `.pptx`.
  Não conferido no PowerPoint.
- **Comentários no `.pptx`:** gravados no formato antigo (`p:cm`), sem o "resolvido".
- **Backspace e Delete em campo de texto (pelicano):** o `text_input` do pelicano 0.1.36 devolve `Captured::No` para
  Backspace com o cursor no começo e Delete no fim (`widget.rs`), e a tecla chega ao editor: Delete no fim da caixa
  Pesquisar ou do tamanho da fonte apaga a forma selecionada (Ctrl+Z volta). Por isso o Backspace ainda não exclui
  a seleção (a F1 dizia "Delete / Backspace"; desde 15/12 diz só "Delete"). Corrigir no pelicano (capturar as duas
  sempre que o campo tem foco) e então ligar o Backspace junto do Delete em `app.rs`.
- **`slide_dados` ao vivo com célula em edição:** se a pessoa escreve numa célula enquanto o agente troca a grade,
  a próxima tecla regrava só aquela célula com o texto antigo (Ctrl+Z volta). Seguir a célula como
  `acompanhar_texto_em_edicao` segue a caixa.
- **MCP e grupos:** editar ou excluir um `#id` que é peça de grupo (diagrama) age no grupo todo, como o clique na
  tela; desde 15/12 o excluir devolve `excluidos`. Agir só na peça pede um seletor sem `expandir_grupos` no core.
- **Ideias do brainstorm de 07/12** (a 1, fontes no `.pptx` exportado, foi feita): "Substituir fonte" na apresentação
  inteira (feita em 07/12: Design → Substituir fonte); Verificar acessibilidade (feita em 07/12:
  Revisão → Acessibilidade; letra sobre outra forma conta com a cor dela (07/12, pelo centro da caixa); sobre foto/degradê fica sem conta); ao abrir `.pptx`, ligar os conectores às
  formas (feito em 07/12 só para as setas retas que a nossa rota centro a centro refaz igual; as outras seguem soltas); comentários no formato moderno com "resolvido" (`modernComment`).
- **Fontes no `.pptx` exportado:** `.fntdata` EOT 2.1 sem compressão (conferido no LibreOffice com a Barlow, que não
  está instalada). Fonte com licença "restrita" (`fsType` = 2) não vai. Não conferido no PowerPoint.
- **Fidelidade do "petro" (07/12):** gráficos já com a cor de cada série, fatia e barra (série única com `c:dPt`, 07/12), mas sem degradê nem o visual dos eixos do arquivo; tabela sem o estilo próprio (1ª coluna em
  negrito, valores verdes); caixa com dois estilos (título + rótulo miúdo) fica com um; marcadores sem cor própria.
- **Tabela do "petro" (slide 25):** o estilo próprio pinta por célula, que o modelo
  não tem (só cabeçalho e faixas).
- **Caixa solta do `.pptx`:** herda o `defaultTextStyle` da apresentação como o LibreOffice (07/12, "aula": Arial em vez
  da Georgia do tema). Não conferido no PowerPoint, que pode seguir o `otherStyle` do mestre.
- **Loop / ChatGPT:** funciona servindo a captura por `python3 -I -m http.server --bind 127.0.0.1` e abrindo
  `http://127.0.0.1:PORTA/tela.png` no Chrome (screenshot → `upload_image`). A imagem chega pequena (aba de 463 px). Em 07/12 o envio da pergunta foi negado pela permissão do modo automático (etapa pulada).
