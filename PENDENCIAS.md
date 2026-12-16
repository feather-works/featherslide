# Pendências — FeatherSlide

Lista do loop de desenvolvimento (`../LOOP-FEATHER.md`). O histórico longo fica em `CLAUDE.md`.

## Abertas

- **Fluxograma no slide:** acrescentar um passo refaz o layout inteiro; desde 15/12 o passo arrastado sozinho
  guarda o desvio (achado pelo texto da forma: dois passos com o mesmo texto voltam ao layout; virar refaz tudo). Laço só pelo botão direito ("Voltar para:"), e só para passos de nome único (os novos já nascem
  numerados: "Novo passo 2"…).
- **Clippy do `featherslide-core` (restante):** `dados.rs` (o desenho do gráfico) e `diagrama_textos_definir` foram
  partidos em 15/12; o `clippy --lib` ainda nega duas funções antigas: `modelos.rs` linha 47 (144 linhas, a lista de
  modelos) e `modelos.rs::decorar` (complexidade 113). Partir é trabalho próprio, com o risco de mudar o desenho de
  25 modelos: pedir uma rodada só para isso, conferindo as fotos dos modelos.
- **Animações no `.pptx` (gravação):** todo efeito vai e volta com o seu preset e direção (teste de ida e volta de
  cada um). Conferido em 15/12 no LibreOffice sem janela (.pptx → .odp → .pptx): os 24 efeitos viram efeitos com
  nome no Impress e o .pptx de volta reabre igual (tipo, direção, duração, início, ordem), com tabela, gráfico,
  diagrama e fluxograma. Falta tocar no PowerPoint de verdade.
- **Leitura do `.odp`:** animações (pelo `presentation:preset-id`, com o "por parágrafo"), gráficos (objeto
  embutido), conectores presos (retos e dobrados) e caixas de texto entram desde 15–16/12 (conferido com o
  LibreOffice). Ficam como estão: o conector dobrado que o LibreOffice redesenha por outro lado da forma (o
  Impress refaz a rota pelos pontos de cola dele; abre solto, no desenho do arquivo) e o Contrair de saída, que o
  próprio LibreOffice troca por "stretchy" (abre como Revelar). O conector dobrado girado do `.pptx` (fluxograma
  deitado) abre preso desde 16/12.
- **Deck de texto pelo LibreOffice (16/12):** tópicos, numeração, níveis, fontes, tamanhos, negrito/itálico,
  espaçamento, tabela com estilo e mesclagem, anotações e rodapé voltam iguais do `.odp` e do `.pptx` que ele
  grava. Ficam por conta do LibreOffice: troca Liberation Sans/Mono por Arial/Courier New no `.pptx`; no `.pptx`
  pinta todas as células da tabela com a cor do cabeçalho (as faixas somem); tira o espaço antes = 0 que
  gravamos e o parágrafo herda o do mestre dele (14 pt); a caixa vazia perde a letra no `.odp`. Nosso modelo:
  a caixa guarda um estilo só, então negrito e itálico misturados num parágrafo abrem com o estilo que cobre
  mais texto (a caixa inteira). Mudar isso é o texto rico por trecho, uma mudança grande no modelo.
- **Caminhos no `.pptx`:** setas de um `#CON` feitas de retas saem como `p:cxnSp` presas às formas
  (`stCxn`/`endCxn`): `straightConnector1` e `bentConnector2/3/4`, com o giro (`rot`) e os espelhos que levam a
  forma pronta aos pontos (conferido no LibreOffice: fluxograma em pé, deitado e em colunas viram conectores colados).
  Ficam como `a:custGeom` soltos: curvas, mais de três dobras, e pontas em formas de pontos desconhecidos (só
  retângulos, losango, elipse, documento, placa). Ao abrir um `.pptx`, só a seta reta que a nossa rota refaz igual volta presa
  (`mod.rs::prender_conectores`); as dobradas voltam soltas. Regra par/ímpar (furos de SVG) não existe no `.pptx`.
  Não conferido no PowerPoint.
- **Comentários no `.pptx`:** gravados no formato antigo (`p:cm`), sem o "resolvido".
- **Backspace e Delete em campo de texto (pelicano):** o `text_input` do pelicano 0.1.36 devolve `Captured::No` para
  Backspace com o cursor no começo e Delete no fim (`widget.rs`), e a tecla chega ao editor. Desde 15/12 o app barra o
  Delete por dedução (`app.campo_em_foco`: clique que nenhum widget virou ação, ou tecla que um widget usou), sem
  saber de fato onde está o foco: uma mensagem assíncrona que chegue entre o último movimento do mouse e o clique no
  campo deixa o Delete passar como antes. Correção de verdade no pelicano (capturar as duas teclas sempre que o campo
  tem foco); então o Backspace pode excluir também (a F1 diz só "Delete").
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
