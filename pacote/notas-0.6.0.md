## FeatherSlide 0.6.0

**Fluxogramas montados no próprio slide**
- Inserir ▸ Fluxograma põe Início → Passo → Fim no slide (uma caixa de texto selecionada vira fluxograma, um passo por linha).
- Com um passo selecionado, o **+** embaixo cria o próximo passo, já ligado e pronto para digitar, e o **+** ao lado cria uma decisão com o caminho "Não".
- Botão direito num passo: **Virar o fluxograma** (de cima para baixo ↔ da esquerda para a direita), **Selecionar o fluxograma inteiro** e **Voltar para:** um passo anterior (faz um laço).
- O fluxograma comprido continua numa segunda coluna em vez de encolher; o que você arrastou fica onde pôs.

**Diagramas**
- Com um diagrama selecionado, o **+** acrescenta um item depois do clicado, pronto para digitar.
- O texto que não cabe encolhe por igual em todas as formas do diagrama, como no SmartArt.

**Escrever mais rápido**
- Formatação ao digitar, como no PowerPoint: "* " vira marcador, "--" vira travessão, "->" vira seta, (c) vira ©, "..." vira reticências, e as aspas ficam curvas.
- Enter numa linha com marcador ou número continua a lista; Enter num item vazio termina. Tab e Shift+Tab mudam o nível.
- Shift+Enter quebra a linha sem abrir outro parágrafo.
- Ctrl+Shift+> e Ctrl+Shift+< aumentam e diminuem a letra; Ctrl+Shift+C e Ctrl+Alt+V copiam e colam a formatação.
- Arrastar uma imagem ou um SVG para a janela insere no slide.
- Segurar a seta para mover um objeto vira um passo só no Ctrl+Z.

**Formas e fontes**
- Organizar ▸ Espelhar (na horizontal ou na vertical) para qualquer forma; o texto dentro continua legível.
- Design ▸ Substituir fonte troca uma fonte por outra em todos os slides de uma vez. Útil quando o arquivo usa uma fonte que você não tem.
- As listas de fontes mostram todas as fontes instaladas e as que vêm dentro do arquivo aberto.
- Títulos que cabem justos não quebram mais antes da hora.

**Acessibilidade**
- Revisão ▸ Acessibilidade lista imagens sem texto alternativo, slides sem título e texto com pouco contraste; um clique leva ao item.

**PowerPoint (.pptx)**
- Todas as animações vão e voltam com o efeito e a direção certos (entrada, saída e ênfase), em vez de virar Esmaecer. Rebote quica de verdade.
- As setas do fluxograma vão como conectores do PowerPoint, presos às formas: arrastar a forma leva a seta junto. Ao abrir, as setas voltam presas.
- Comentários dos slides (autor, data e respostas do PowerPoint 365) vão e voltam; antes se perdiam.
- O arquivo salvo leva as fontes embutidas do arquivo aberto.
- Abre melhor: cores dos gráficos, estilo e letra das tabelas, espaçamento entre letras, quebras de linha dentro do parágrafo e o tamanho das caixas do layout como no PowerPoint.
- O rodapé vai com o número do slide e a data de hoje como campos, que se atualizam no PowerPoint. Um arquivo salvo pelo FeatherSlide volta com o rodapé editável no Inserir ▸ Data e hora / Nº do slide.
- Desenho livre, formas mescladas e caminhos não somem mais ao salvar.

**LibreOffice (.odp)**
- Abre as animações (inclusive "por parágrafo"), os gráficos, as setas presas às formas, os comentários e as formas espelhadas.
- O texto abre com a fonte, o tamanho, o negrito, o itálico, a cor e a entrelinha de verdade; antes voltava tudo no padrão.
- Tabelas abrem com a cor e o estilo. O rodapé de uma apresentação feita no FeatherSlide e passada pelo LibreOffice volta editável.

**Agente de IA (servidor MCP)**
- Confere o que recebe e avisa quando algo está errado, em vez de responder "ok" sem fazer nada.
- Preenche tabelas e gráficos (`slide_dados`), insere imagem a partir de um arquivo, abre .pptx e .odp e edita uma peça dentro de um grupo.

**Correções**
- Delete no fim de um campo de texto não apaga mais a forma selecionada.
- Forma espelhada: redimensionar, alinhar e ligar setas funcionam pelo que se vê.
- Anotações com quebra de linha abrem certas.

### Baixar

| Sistema | Arquivo |
|---|---|
| Windows 10/11 | `FeatherSlide-windows-x64.exe` |
| Debian, Ubuntu, Mint | `featherslide-linux-amd64.deb` |
| Outras distribuições Linux | `featherslide-linux-x86_64.tar.gz` (rodar `instalar.sh`) |

Confira os arquivos com o `SHA256SUMS`.
