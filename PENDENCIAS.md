# Pendências — FeatherSlide

Lista do loop de desenvolvimento (`../LOOP-FEATHER.md`). O histórico longo fica em `CLAUDE.md`.

## Telas conferidas por imagem (22/12/2026)

- `CAPTURA_TELAS=pasta cargo test fotografar_telas -- --ignored --nocapture` grava 34 telas em 1280×800 e 1024×600.
- Painéis, menus e galerias recebem o tamanho da janela (`Size`) e rolam em vez de cortar os botões; janela mínima
  de 800×480. Rolagem que deve ficar do tamanho do conteúdo precisa de `.height(Length::Shrink)` (e `.width`), senão
  o painel estica até a borda. `tema::FOLGA_DA_BARRA` afasta os campos da barra.
- Datas das Propriedades na hora do computador (o arquivo continua em UTC).
- **Faixa sem rolagem** (`encaixe.rs`): o grupo que não cabe vira um botão com ▾, que o abre embaixo; os do elemento
  selecionado recolhem por último. Janela abaixo de 1100: barra de abas compacta e aba contextual com o nome "Formato".
- **Limite:** na largura mínima (900) com imagem ou WordArt selecionado, Configurações pode ficar cortada; com tabela
  selecionada, os 11 grupos podem passar da largura mesmo recolhidos. O teste cobre essas abas a partir de 1024.

## Texto rico por trecho

Levantamento de 16/12, sem código. É perda de dado em arquivo real: negrito, itálico, cor, fonte ou tamanho
de uma palavra dentro do parágrafo some ao abrir um `.pptx`/`.odp` e salvar. Hoje a caixa (`Elemento`) tem um
estilo só, `estilo: EstiloDoTexto`, e a leitura fica com o predominante (`pptx/texto.rs::estilo`, que pesa
letras × tamanho; `odp.rs::estilo`, o trecho com mais letras).

**Onde o estilo da caixa é usado:**
- Modelo e edição (core):
  - `modelo.rs` (`EstiloDoTexto`, `Elemento`);
  - `elementos.rs::aplicar` (o `Formatacao` muda a caixa inteira) e `formatar`;
  - `texto_formato.rs`, `topicos.rs`, `wordart.rs`, `layouts.rs`/`modelos.rs` (estilos iniciais), `outras_galerias.rs`, `busca.rs`, `acessibilidade.rs`, `folhetos.rs`.
- Desenho:
  - `quadro.rs` mede, quebra e posiciona com uma fonte só por caixa (`medida::quebrar_na_fonte`);
  - já existe o caminho "personalizado" (`quebrar_personalizado` + `Glifo`, letra a letra) para sobrescrito, subscrito e espaçamento entre letras;
  - `cursor.rs` usa esses glifos para pôr o cursor;
  - os desenhistas leem `Primitiva::Texto` (só `tamanho`, `cor`, `negrito`) e o estilo da caixa: app `desenho.rs`/`drawing_iced.rs`, `io/drawing.rs` (PNG), `io/pdf.rs`, `io/svg.rs`, `mcp/renderizar.rs`.
- Interface (app): `app.rs`, `faixa.rs`, `faixa_abas.rs`, `ferramentas_texto.rs`. Os botões mostram e mudam o estilo da caixa selecionada; com texto marcado, só o sobrescrito e o subscrito vão por trecho (`texto_indice`).
- MCP: `ferramentas.rs` lê `estilo.negrito`/`italico`/`sublinhado` e formata a caixa toda.
- io:
  - `fsdz.rs` (uma coluna por campo do estilo);
  - `pptx/gravar.rs::corpo` (um `a:rPr` igual em todos os `a:r`);
  - `pptx/texto.rs` e `odp.rs` (o predominante);
  - `pdf.rs`/`svg.rs`/`drawing.rs`.
- Desfazer: guarda a apresentação inteira (`Retrato`), então um campo novo no `Elemento` entra sem trabalho.

**Precedente que dá o caminho:** `indices_texto: Vec<Indice { inicio, fim, nivel }>`. São faixas de bytes sobre o
texto, que `atualizar_indices` desloca, corta e apaga a cada edição. Já são gravadas no `.fsdz` (coluna JSON, e
arquivo antigo lê `[]`), já têm teste (`editar_preserva_desloca_e_remove_trechos`) e já são desenhadas letra a
letra. O texto rico é o mesmo mecanismo com mais campos.

**Etapas pequenas** (cada uma sobe sozinha e não quebra o editor):
1. **Modelo** (core, ~150 linhas + testes):
   - `trechos_texto: Vec<Trecho { inicio, fim, negrito, italico, sublinhado, cor, fonte, tamanho }>`, com cada campo `Option`: é a diferença em relação ao estilo da caixa, que continua sendo a base (nada que lê `estilo` muda);
   - `atualizar_indices` generalizado para as duas listas;
   - `Formatacao::Limpar` e `topicos` limpam;
   - coluna JSON no `.fsdz` (arquivo antigo lê `[]`).
2. **Ler e gravar sem perder** (io, ~200 linhas):
   - o `.pptx` e o `.odp` guardam como trecho o que difere do predominante;
   - o `.pptx` grava um `a:r` por trecho;
   - com isto acaba a perda de dado, mesmo antes de a tela mostrar (abrir e salvar preserva; editar desloca as faixas).
3. **Desenhar** (core + desenhistas, ~250 linhas):
   - a caixa com trechos usa o caminho personalizado, e o `Glifo` ganha negrito, itálico, cor e fonte;
   - medir por trecho na quebra;
   - app, PNG, PDF, SVG e MCP desenham cada glifo com o estilo dele.
   - Risco: velocidade em caixa longa (medir letra a letra), então medir por pedaço de mesmo estilo.
4. **Editar** (app + core, ~200 linhas):
   - com texto marcado, negrito, itálico, sublinhado, cor, fonte e tamanho vão para o trecho, como o `texto_indice`;
   - os botões mostram o estilo onde está o cursor;
   - digitar no fim de um trecho continua nele.
5. **MCP:** a ferramenta de formatar aceita um trecho (início e fim) e descreve os trechos ao ler a caixa.

Tamanho estimado: ~800 linhas mais testes, em 4 a 5 rodadas. A etapa 2 é a que resolve a perda de dado; as outras
fazem o editor mostrar e mudar os trechos.

## Novidades para a próxima versão (já no `main`)

- Enviar opinião…, em Arquivos: conta como está o uso, um defeito ou uma ideia; abre um rascunho no e-mail ou no GitHub.
- Anotações do apresentador com várias linhas: Enter começa outra linha e o texto longo quebra.
- O app abre mais rápido quando há rascunhos com fotos para recuperar.

## Abertas

- **Tab nas anotações:** desde o campo de várias linhas, Tab escreve uma tabulação em vez de ir ao próximo campo, e Esc
  não tira o foco (clicar fora tira). Correção no `text_editor` do pelicano, se alguém sentir falta.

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
  mais texto (a caixa inteira). Mudar isso é o texto rico por trecho: plano na seção "Texto rico por trecho".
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
