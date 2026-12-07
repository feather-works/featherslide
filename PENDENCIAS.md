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
- **Ideias do brainstorm de 07/12** (a 1, fontes no `.pptx` exportado, foi feita): "Substituir fonte" na apresentação
  inteira (feita em 07/12: Design → Substituir fonte); Verificar acessibilidade (feita em 07/12:
  Revisão → Acessibilidade; fundo com foto/degradê e letra sobre outra forma ficam sem conta de contraste); ao abrir `.pptx`, ligar os conectores às
  formas (feito em 07/12 só para as setas retas que a nossa rota centro a centro refaz igual; as outras seguem soltas); comentários no formato moderno com "resolvido" (`modernComment`).
- **Fontes no `.pptx` exportado:** `.fntdata` EOT 2.1 sem compressão (conferido no LibreOffice com a Barlow, que não
  está instalada). Fonte com licença "restrita" (`fsType` = 2) não vai. Não conferido no PowerPoint.
- **Encolher texto de `.pptx` aberto:** o `quadro` encolhe as caixas do layout pela nossa medida (com a fonte
  substituta), mas o PowerPoint já gravou o encolhimento dele (`fontScale`, que o leitor aplica). Subtítulos do "petro"
  (slides 4 e 7) abrem menores que no LibreOffice. Pede uma marca por elemento ("encolhimento do arquivo", no `.fsdz`)
  apagada quando o texto muda. Uma linha só já não encolhe (07/12).
- **Fidelidade do "petro" (07/12):** gráficos já com a cor de cada série e fatia (07/12), mas sem a cor por barra (`c:dPt` fora da pizza) nem degradê; tabela sem o estilo próprio (1ª coluna em
  negrito, valores verdes); caixa com dois estilos (título + rótulo miúdo) fica com um; marcadores sem cor própria.
- **Medida sem kerning:** `medida` soma as larguras das letras sem o ajuste entre pares (`kern`/`GPOS`); o desenho
  (pelicano) e o LibreOffice aplicam. Título que cabe por pouco quebra antes ("Uma lojinha para cada artesã", slide 8 do
  "De Mãos", ~472 pt numa caixa de 478). Tabela do "petro" (slide 25): o estilo próprio pinta por célula, que o modelo
  não tem (só cabeçalho e faixas).
- **Conferir com clique real:** se os menus Design → Substituir fonte e Revisão → Acessibilidade abrem logo abaixo do
  botão (na captura saem na posição de reserva, porque o menu abre antes de medir o botão). Em 07/12 a tela estava em uso.
- **Loop / ChatGPT:** funciona servindo a captura por `python3 -I -m http.server --bind 127.0.0.1` e abrindo
  `http://127.0.0.1:PORTA/tela.png` no Chrome (screenshot → `upload_image`). A imagem chega pequena (aba de 463 px). Em 07/12 o envio da pergunta foi negado pela permissão do modo automático (etapa pulada).
