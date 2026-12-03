## FeatherSlide 0.5.0

**Tabelas**
- Mesclar e dividir células: dê dois cliques numa célula, marque até a outra ponta com Shift+clique (ou Shift+setas) e use Inserir ▸ Tabela selecionada ▸ Mesclar. Vai e volta do PowerPoint e abre do Impress.
- Arraste a divisa entre duas colunas ou duas linhas para mudar a largura ou a altura; Distribuir deixa todas iguais.

**Gráficos**
- Colunas, barras e área empilhadas e 100% empilhadas, dispersão (XY) e radar. Todos vão para o `.pptx` como gráficos editáveis.

**Texto e parágrafo**
- Início ▸ Parágrafo ▸ novo menu: espaçamento entre linhas, uma ou duas colunas, espaço entre parágrafos e recuos (primeira linha e deslocado, o dos marcadores).
- Texto que passa da caixa do título ou do corpo encolhe para caber, como no PowerPoint; a caixa de texto livre cresce para baixo.
- Localizar e Substituir (Ctrl+F, Ctrl+H).

**Apresentação**
- Sete transições novas: Dividir, Persianas, Quadriculado, Dissolver, Flash, Forma e Barras aleatórias; a Cortina agora varre de verdade.
- Animar por parágrafo: Animações ▸ Por parágrafo faz cada marcador entrar no seu clique.
- Seis ênfases novas: Giro, Aumentar, Diminuir, Transparência, Oscilar e Piscar.
- Vídeo e áudio: Inserir ▸ Vídeo / Áudio põe o arquivo dentro da apresentação; ao apresentar, clique nele para tocar no reprodutor do computador.

**Slide mestre**
- Exibir ▸ Slide mestre: o que estiver nele (logotipo, faixa, marca d'água) aparece atrás de todos os slides.

**Imprimir**
- Folhetos com 2, 3 (com linhas para anotar), 4, 6 ou 9 slides por página, e páginas de anotações. Vale para a impressora e para Salvar como PDF.

**`.pptx` mais fiel**
- Formas ocultas não aparecem, o número do slide é preenchido, transparência de fotos, arcos das formas livres, fonte que falta desenha na substituta certa.
- Gráficos do `.pptx` abrem como gráficos editáveis (colunas, barras, linhas, área, pizza, rosca, dispersão e radar), com os valores guardados no arquivo.
- As animações dos slides do PowerPoint vêm junto (entrada, saída e ênfase, por parágrafo, ao clicar/com a anterior/após a anterior).
- Ao exportar para `.pptx`, as animações de entrada e saída vão junto (como esmaecer), com a ordem, os cliques e os tempos.
- Abre `.pptx` gerados por outras ferramentas com nomes internos diferentes (antes aparecia só o primeiro slide).
- Listas numeradas do PowerPoint aparecem com os números (1., a), I.…) em vez de "•".
- Texto justificado aparece justificado (antes ficava alinhado à esquerda) e o número do slide não ganha mais um "•" na frente.
- Caixas de texto com fundo vindo do layout (o "vidro" atrás do texto, a camada colorida da capa) aparecem; forma livre com texto mostra o texto; um número grande ao lado de uma unidade pequena ("000 mil bpd") fica com o tamanho do número.
- Tópicos aninhados com recuo deslocado não repetem nem perdem texto; animações de um `.pptx` tocam na ordem do arquivo sem mudar o que fica na frente.
- A janela de dados salva todos os tipos de gráfico (área, rosca, empilhados, dispersão e radar não salvavam); nomes de série voltam iguais do `.pptx`.
- Notas longas cabem na página de anotações; um PDF de folheto cancelado não muda a próxima exportação.
- Arquivos `.pptx`/`.odp` feitos para travar (listas numeradas gigantes, mesclagens sobrepostas) abrem rápido.
- No PDF, texto com fonte que o PDF não tem não passa mais da caixa.
- Fundo com imagem do `.pptx` (do slide ou do layout) aparece, e vai junto ao exportar para `.pptx`.
- Fotos com cantos arredondados não saem mais deslocadas nem cortadas.
- Fonte do `.pptx` instalada no computador (mesmo sem vir dentro do arquivo) é medida pelas larguras dela: o texto quebra onde o PowerPoint quebra.
- Abre também `.ppsx`, `.potx`, `.pptm` e `.otp` (macros nunca rodam).
- Recuos e espaço entre parágrafos vão e voltam; a entrelinha não cresce mais a cada vez que o arquivo vai e volta.

**Correções**
- Arquivo `.fsdz` estragado dá uma mensagem em vez de fechar o app; arquivos enormes ou tortos não travam mais.
- Os ícones de alinhar o texto na vertical e de distribuir apareciam como "+".
- As abas Inserir e Design cabem em qualquer largura (rolam para o lado).

**Atenção:** arquivos salvos nesta versão (formato 13) não abrem nas versões anteriores.

**Limites conhecidos ao abrir `.pptx`**
- Cor ou negrito só numa parte da linha sai com o estilo do resto da caixa.
- O espaçamento entre letras (letras afastadas nos rótulos em maiúsculas) não é aplicado.
- Formas transparentes aparecem um pouco mais fortes na tela (o PDF sai certo).
- Fonte que não está no computador nem dentro do arquivo é trocada por uma parecida.

### Baixar

| Sistema | Arquivo |
|---|---|
| Windows 10/11 | `FeatherSlide-windows-x64.exe` |
| Debian, Ubuntu, Mint | `featherslide-linux-amd64.deb` |
| Outras distribuições Linux | `featherslide-linux-x86_64.tar.gz` (rodar `instalar.sh`) |

Confira os arquivos com o `SHA256SUMS`.
