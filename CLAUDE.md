# FeatherSlide — estado do projeto

Apresentações da suíte (sétimo app na contagem antiga; hoje um dos cinco). Nasceu já com o
nome novo em **07/10/2026** (a pasta `openslide/` só tinha o plano, movido para
`docs/ARQUITETURA.md`). Regras da suíte: `../CLAUDE.md` e `../RECEITA.md` — valem todas.

**Foco atual: 100% Rust; a interface é o pelicano (o Iced foi apagado em 02/11/2026).** Estimativa do usuário:
**~40% das funcionalidades prontas**, em 07/10/2026. Não é o avanço da migração.
Continuar no FeatherSlide; depois FeatherDocs, FeatherSheet e, se houver tempo,
FeatherCAD. Checklist completa: `docs/INVENTARIO-FUNCIONALIDADES.md` (44 áreas,
1.684 entradas). Evidências: `docs/VERIFICACAO-FUNCIONALIDADES.md`.

## Interface no pelicano; Iced apagado (02/11/2026)

- `crates/featherslide` (binário `featherslide`) é a interface, no pelicano. Até 02/11 se
  chamava `featherslide-pelicano` e convivia com o `featherslide-gui` (Iced), apagado nessa data
  junto com o `featherslide-ponte` (sem uso); os dois ficam no histórico do git. Menções ao
  Iced abaixo são registro histórico.
- Dependências: pelicano 0.1.36 (crates.io; `system_fonts()` alimenta as listas de fonte via `faixa::fontes_do_sistema`) e feather-ui pela tag v0.3.21.
- **21/12/2026, depois da 0.6.0 (no `main`):** "Enviar opinião…" no menu lateral de Arquivos (`opiniao.rs`, diálogo
  `feather_ui::opiniao`): só abre o rascunho no e-mail ou no GitHub; pergunta sozinho uma vez, na 10ª abertura pela tela
  inicial (`config.aberturas`). Anotações do slide num `text_editor` de várias linhas (`notas_campo`, acertado em
  `acompanhar_notas`; sem `idle_focus(false)` ele rouba as teclas do palco). A lista da Recuperação lê só o cabeçalho
  dos rascunhos (`fsdz::titulo_e_slides`): antes a abertura do app lia até 6 apresentações inteiras.
- **24/11/2026, depois da v0.3.0 (no `main`):** `.pptx` pula formas `hidden="1"` (guias de modelo), troca o campo
  `slidenum` pelo número, marcador de espaço invisível não vira "•", `alphaModFix` vira `Elemento::opacidade`; fonte que
  não existe (nem embutida) desenha na Liberation/Arial com que `medida` mediu (`desenho::fonte_para_desenhar`, via `fontdb`).
  `FEATHERSLIDE_CAPTURAR` não abre janela (o usuário reclamou do pisca-pisca).
  30/11: `a:arcTo` da forma livre vira curvas Bézier (antes o arco sumia e o canto ficava reto).
- **Auditoria de 30/11/2026 (no `main`):** `.fsdz` estragado dá erro em vez de abortar (`fsdz::blocos_cabem` confere o
  rodapé Arrow + `catch_unwind`); `arcTo` com ângulo enorme limitado a uma volta; tabela do `.odp` com teto de 1000 × 64;
  tamanho de slide 0 usa o padrão; degradê fora de ordem é ordenado (e o `.fsdz` descarta degradê torto em vez de não abrir);
  fontes no `.fsdz` em `assets/fontes/{i}-{nome}-…` (nomes que limpavam igual impediam salvar); bytes das fontes em
  `Arc<[u8]>` (o desfazer copiava a cada tecla). Motor: `busca_ir` refaz a busca (fechava após excluir slides), busca sem
  maiúsculas letra a letra ("İ"), Tópicos com título aparado, importar remapeia conectores, `destino` dos gatilhos segue o
  slide quando a lista muda (`edicao::seguir_destinos`), `texto_digitar` junta as teclas num passo (pausa de 2 s separa),
  `slide_layout` usa `aplicar_layout`. App: Reverter usa rascunho novo; Salvar como/cópia recusam arquivo aberto em outra
  aba; gravação pulada por outra mais nova é erro (`GRAVACAO_PULADA`, silencioso), não "salvo"; automático não marca a
  versão se o destino ainda está gravando; Renomear/Excluir esperam a gravação; Recuperar recusa rascunho em uso e o
  renomeia para este processo; cada processo trava `rascunhos/.vivo-<pid>.lock` e a Recuperação esconde os rascunhos de
  outra janela viva. Substituir voltou: Início → Localizar foca a caixa Pesquisar, Substituir abre "Substituir por" ao lado (foto: `FEATHERSLIDE_CAPTURAR_TELA=substituir`).
  Depois: Ctrl+F/Ctrl+H (atalhos regraváveis `localizar`/`substituir`); a cópia de Duplicar slide acerta os gatilhos;
  copiar/recortar/colar slides desceram para baixo de Excluir slide (o grupo Edição cabia cortado em 1280 px); testes gravam
  rascunhos numa pasta temporária (`pasta_rascunhos` com `cfg!(test)`), não mais em `~/.config`.
- **2ª auditoria de 30/11/2026 (no `main`):** MCP ao vivo não troca o documento da janela (`Agente::ao_vivo`: `slide_novo`/
  `abrir`/`importar` dão erro) nem recebe o caminho de arquivo somente leitura; `slide_abrir`/`importar` só leem arquivo comum
  ≤ 1 GB; negrito/itálico/sublinhado do MCP pedem estado (não alternam); `slide_inserir` recusa layout desconhecido; prévia com
  maior lado ≤ 3840 px, imagem pelo `decodificar_raster` e alfa pré-multiplicado (o recorte pintava os cantos); porta TCP lê
  ≤ 256 bytes antes da senha. Gráfico: `dados::numero` público, finito e ≤ 10^15 (inf/1e39 travava a grade; o `.pptx` usa o
  mesmo), `caber` corta antes (título enorme era quadrático). Tabela: `dados::LINHAS_MAX/COLUNAS_MAX` (1000 × 64) na leitura e
  na edição (colada de 60 × 20 não editava). `palco::cor_hex` recusa não-ASCII ("#0é000" derrubava). Imagens: `image` com webp,
  bmp e gif; `imagem_arquivo::do_arquivo` (tipo pelo conteúdo, em pé, tamanho conferido antes de abrir, acima de 40 MP encolhe)
  nos três pontos que leem imagem do disco. Windows: configuração e modelos em `%APPDATA%`, Documentos por `USERPROFILE`.
  `.pptx` exportado: link validado como ao abrir, data do rodapé local. Exportar modelo sobre ele mesmo não o esvazia. Saíram
  `imagem_painel.rs` (nada o abria), `svg::exportar` (o app usa `drawing::exportar_svg`, agora com o teste de ida e volta) e
  `Sessao::tabela_estrutura`. Depois, no mesmo dia: o `slide_salvar` ao vivo grava pela fila do app (`Agente::salvar` =
  `arquivos::salvar_em_ordem`); a caixa ou célula em edição segue o texto que o agente mudou (`acompanhar_texto_em_edicao`;
  antes a próxima tecla voltava o texto velho); imagem que não abre dá mensagem (`imagem_arquivo::ler`); a rosca exporta SVG
  (`EstiloPizza::espessura_anel` 0,45 no `cena()`); os modelos do usuário carregam em fundo ao iniciar. Ficou: cinco leitores de cor.
- **Intensivão v1.0 (01/12/2026 → 14/12, no `main`):** inventário conferido contra o código (613 feitos, 285 parciais, 164 "Fora da v1.0":
  3D, colaboração, OLE, macros, IA, Morph, gráficos exóticos, linhas de tendência). Mesclar/dividir células: a célula coberta guarda
  `dados::COBERTA_ESQ` (`\u{1}`, dona à esquerda = `hMerge`) ou `COBERTA_CIMA` (`\u{2}`, `vMerge`); `dona`/`extensao`/`mesclar`/`dividir`
  em `dados.rs`, `Sessao::tabela_mesclar/dividir/mesclagem`; o `.fsdz` não muda; `.pptx` lê e grava `gridSpan`/`rowSpan`/`hMerge`/`vMerge`,
  `.odp` lê `number-*-spanned`. Na interface: dois cliques numa célula, Shift+clique ou Shift+setas marcam o bloco (`app.celula_ate`),
  Inserir → Tabela selecionada → Mesclar/Dividir (e menu do botão direito). Gráficos: `tipo` com sufixo `_empilhadas`/`_empilhada`/`_100`
  (`dados::modo_do_tipo` → `Empilhar`), `dispersao` (1ª coluna = x) e `radar`; `.pptx` com `grouping`/`overlap`, `c:scatterChart`, `c:radarChart`.
  Parágrafo: `EstiloDoTexto::paragrafo` (`Paragrafo`: recuo, recuo_direito, primeira_linha — negativo = deslocado —, antes,
  depois, em pt; vale para todos os parágrafos da caixa). `quadro::quebrar_caixa` devolve `Quebra` (y de cada linha, altura);
  o espaço antes da 1ª linha da coluna não conta. Coluna `paragrafo` no `.fsdz` (`r,rd,p,a,d`, vazio = zero); `.pptx` lê e grava
  `marL`/`marR`/`indent`/`spcBef`/`spcAft`. Início → Parágrafo → botão de entrelinha (`MenuFonte::Paragrafo`): entrelinha, colunas,
  espaço entre parágrafos e recuos prontos (`FaixaMensagem::FormatarDoMenu`). Corrigido: o `.pptx` gravava a entrelinha ×1,2 a cada
  ida e volta; os ícones de alinhar vertical e distribuir (nomes que o feather-ui v0.3.16 não tem) apareciam como "+".
  Transições novas (fim de `TipoTransicao::TODOS`): Dividir, Persianas, Quadriculado, Dissolver, Flash, Forma, Barras aleatórias;
  a Cortina agora varre de verdade. `apresentacao::pedacos` dá os retângulos já revelados e o slide novo é pintado em cada um
  com `push_clip`. `so_eixo()`: Cima/Baixo = horizontal. `.pptx`: split/blinds/checker/randomBar (`orient`/`dir` horz|vert),
  dissolve, circle (a Forma é um retângulo crescendo; lê circle/diamond/plus/wedge), `p14:flash` com `p:fade` no Fallback.
  `.odp` lê barnDoor/blinds/checkerBoard/dissolve/randomBar/iris. Faixa Transições em 3 fileiras de botões pequenos.
  Foto da prévia parada no meio: `FEATHERSLIDE_CAPTURAR_TRANSICAO=Persianas` (com `FEATHERSLIDE_CAPTURAR_TELA=slide arquivo.fsdz`).
  Ênfases novas (fim de `TipoAnimacao::TODOS`, 25): Giro, Aumentar (150 %, fica), Diminuir (67 %, fica), Transparência (50 %,
  fica), Oscilar, Piscar; `TipoAnimacao::enfase()` diz quem aparece antes do passo (o `p` = 1 dos passos já dados segura o fim).
  Folhetos e anotações (`core/src/folhetos.rs`, `Sessao::paginas_de_papel(indices, Modo)`): páginas A4 em pé com 1/2/3/4/6/9
  slides (3 = linhas para anotar ao lado) ou um slide e as anotações embaixo; cada slide é o `Sessao::quadro` dele levado à célula
  por `quadro::escalar` (escala o desenho pronto: as letras fixas de gráfico e tabela encolhem junto). Imprimir → "Layout da
  página" (Slides, Anotações, Folheto 2…9) vale para a impressora e para "Salvar como PDF" (`app.pdf_modo`).
  Slide mestre (`core/src/mestre.rs`): `Apresentacao::mestre: Option<Slide>`, desenhado atrás dos elementos de cada slide em
  `Sessao::quadro` (não com `ocultar_mestre`). `mestre_abrir/fechar` liga `Sessao::no_mestre`: `slide()`/`slide_mut()` viram o
  mestre (todo o editor vale nele), `editar` recusa mudar a lista de slides e marca todos os slides como mudados; desfazer que
  mexe no mestre também. `.fsdz`: última linha de slides.arrow com layout `__mestre__` (sem subir o formato). `.pptx`: as formas
  do mestre vão em cada slide (shortcut). Exibir → Slide mestre + faixa "Fechar o mestre"; foto: `FEATHERSLIDE_CAPTURAR_TELA=mestre`.
  Vídeo e áudio (`core/src/midia.rs`, `Tipo::Midia` no fim de `Tipo::TODOS`): o arquivo inteiro como `data:` em
  `Elemento::imagem` (Arc: o desfazer não copia), até 300 MB; no slide, um cartão com ▶ ou ♪ e o nome (`texto_alternativo`);
  o `ElementoDesenhado` vai sem os bytes. Na apresentação, clicar toca no reprodutor do sistema (`tocar_midia`: grava em
  `/tmp/featherslide-midia-<hash>.<ext>` e `abrir_endereco`) — sem reprodutor embutido. `.fsdz` em `assets/` com a extensão
  (`midia::extensao`); `.fsdz` formato 13 (mídia, transições/ênfases novas, mestre). `.pptx`: fica de fora (`de_fora`).
  Revisão independente do dia (corrigido): com o mestre aberto, F5/PDF/impressão mostravam só o mestre (`Sessao::quadro` só
  mostra o mestre sozinho com `editor`); desfazer até antes do mestre deixava `no_mestre` sem mestre; `mesclar` mede cada dona
  uma vez (1000 × 64 em 0,03 s) e o `.odp` lê até 2000 mesclagens; mídia toca de uma pasta temporária criada pelo processo.
  Com o mestre aberto, Localizar/Substituir agem só nele (`busca::slides_da_busca`) e o sublinhado da ortografia segue o palco.
  Limites que ficaram: Tópicos não mostra o texto do mestre; mesclagem não acompanha linha/coluna
  apagada no meio (a interface só apaga a última). Faixa: só Inserir, Design e Imagem rolam para o lado — faixa mais alta muda
  a posição do palco e o redesenho parcial do pelicano deixa rastro ao arrastar (teste `rastros`).
  `.pptx` lê gráficos (`pptx::Leitor::grafico`: tipo, agrupamento, título e os valores do cache de `c:numRef`/`c:strRef`
  ou `c:numLit`; a planilha embutida e as cores não). Animar por parágrafo (`Animacao::por_paragrafo`, coluna `anim_paragrafo`; faixa Animações → Por parágrafo):
  só no quadro da apresentação (`editor = false`) `efeitos::dividir_por_paragrafo` parte a caixa — parte 0 = id e caixa, parte k = `parte_id`
  (id + k << 40) só com as linhas (`LinhaDeTexto::paragrafo`); `animacoes_do_slide` dá um passo por parágrafo com texto. `.pptx` lê as animações (`pptx/animacao.rs`: `presetClass`/`presetID`/`nodeType`/`spid`, `p:txEl` e `bldP build="p"` = por parágrafo; os animados trocam de lugar entre si para a ordem do arquivo) e grava (`animacao::gravar`: todo efeito com o seu `presetID` (`preset_de`, o inverso de `tipo_de`) e a direção no `presetSubtype`; entradas/saídas com `p:anim` de `ppt_x/ppt_y/ppt_w/ppt_h/style.rotation` e `animEffect` (fade, wipe, slide, barn, circle, wheel, blinds); ênfases com `animScale`/`animRot`/`set` (Crescer e Encolher são o preset 6: o `p:by` < 100 % é o Diminuir). O `.odp` lê a letra do `text:span` (os pedaços `#texto` não contam como trecho), a fonte pelo apelido do `style:font-face`, a entrelinha de `fo:line-height` em % e a tabela pelo visual das células (`pptx::opcoes_pelo_visual`, também no `a:tblPr` sem marcas que o LibreOffice grava); o conector girado do `.pptx` compara os pontos já girados (`pontos_retos`). A leitura conta `autoRev`/`repeatCount` na duração (arredondada a centésimos; só o `set` de 1 ms, o Aparecer, vale a padrão de 0,5 s); a geometria lida (`tipo_da_forma`) é o inverso de `gravar::geometria` (losango, estrelas, polígonos voltam como eram); Rebote grava quadros-chave que quicam (`QUIQUE`, o mesmo `quique` do app em `desenho.rs`) e Revelar cresce da borda (`ppt_x/ppt_y` saindo da borda junto com `ppt_w/ppt_h`); conferido no LibreOffice sem janela em 15/12; cliques, tempos e parágrafos certos — conferido no LibreOffice). `.odp` lê as animações (`odp/animacao.rs`: `presentation:preset-class`/`preset-id`/`preset-sub-type`/`node-type`, alvo no `smil:targetElement` = `draw:id`), o gráfico (`odp/grafico.rs`: `Object N/content.xml`, dados pelas faixas das séries na `local-table`), o `draw:connector` preso (reto ou dobrado: `pptx::prender_se_refaz` tenta as rotas reto, fluxo e fluxo_deitado e só prende se uma refizer os mesmos pontos, a mesma regra do `.pptx`; o dobrado que não refaz fica caminho solto com o `svg:d`), o "por parágrafo" (o alvo é o `xml:id` do parágrafo) e o retângulo sem fundo nem contorno com texto como caixa de texto. Abre `.ppsx/.potx/.pptm/.ppsm/.potm/.otp`
  (`documentos::DO_POWERPOINT/DO_IMPRESS`, `de_fora`). `.odp` lê recuos e espaço do parágrafo (`fo:margin-*`).
  02/12: `xml::ler` troca prefixos estranhos pelos nossos pelo `xmlns` (`xml::PREFIXOS`): `.pptx` gerado pelo ElementTree do Python
  (`ns0:`/`ns1:`) abria com 1 slide (agora 13; nem o LibreOffice abre esse arquivo). Os 19 `.pptx` reais da máquina abrem em ≤ 122 ms. Comparando com o LibreOffice: justificado de verdade (`quadro`: palavras em `glifos`,
  `largura` = coluna, menos a última linha do parágrafo; `.pptx` `algn="just"` lia como esquerda); data/rodapé/número usam o
  `otherStyle` (o número saía "• 5"); o PDF aperta com `Tz` a linha que na Helvetica passaria da largura medida (fonte embutida
  estreita, como a Minion, vazava da caixa). Foto de um slide: `FEATHERSLIDE_CAPTURAR_SLIDE=5`. `buAutoNum` vira número (`texto::numerar`: tipo e `startAt`, contagem por nível).
  Espaço reservado com `p:spPr` vazio herda do layout/mestre cor, contorno, geometria e sombra (`forma`: `com(...)` na cadeia);
  forma livre com texto vira dois elementos (o caminho e a caixa de texto por cima). Estilo predominante da caixa pesa
  letras × tamanho. `Glifo::largura` (medida): o PDF aperta cada palavra justificada até ela (palavras grudavam com fonte estreita).
  Auditoria de 02/12 (corrigido): recuo deslocado com espaços no começo repetia/perdia texto (`quebrar_caixa`); com o mestre
  aberto `editar` recusa qualquer mudança em `ap.slides`; `Animacao::ordem` (coluna `anim_ordem`) é a sequência, separada da
  pilha — o `.pptx` lia a ordem trocando os elementos de lugar e a forma de trás cobria o texto; `animacao_ordem` renumera;
  `numerar` com teto (startAt ≤ 1000); `.odp` mesclagens sobrepostas com teto de área; `grafico_definir` aceita todos os tipos
  (a janela de dados não salvava área/rosca/empilhados/dispersão/radar); nome de série `c:tx/c:v`; notas longas encolhem
  (caixa `Papel::Corpo`); PDF: `PedidoPdf` resolvido depois do diálogo; mídia tocada em pasta 0700, limpa após 12 h.
  Depois (arquivo "De Mãos com o Futuro"): fundo com foto (`p:bg/a:blipFill`, do slide, layout ou mestre) vira
  `fundo_config` tipo `imagem` e o `.pptx` exportado o grava; foto com `roundRect` punha o `adj` em `ajustes[0..1]`
  (na imagem = deslocamento): agora `[0, 0, 1, raio]`. Limites vistos: cor/negrito por trecho (uma caixa = um estilo)
  e transparência misturada em espaço linear pelo pelicano (8 % parece ~20 % sobre escuro; o PDF sai certo).
  Fonte do documento instalada no sistema (não embutida, fora das AFM) é medida pelas larguras dela:
  `desenho::medir_fontes_do_sistema` (em `trocar_sessao` e Reverter) passa os bytes do fontdb a `medida::registrar_embutidas`.
  Limite: acento de maiúscula some em rótulo pequeno em negrito com Atkinson Hyperlegible ("TERRITÓRIO" a 12 pt) — cache de glifos do pelicano.
  03/12: formatar ao digitar (`ferramentas_texto::formatar`, chamado no fim de `corrigir`; `config.formatar_ao_digitar`, ligado de fábrica,
  em Configurações ▸ Revisão): "* " → "• ", "- "/" - " → travessão, "--" → "—", "->"/"<--"/"=>"/"<=>" → setas, "(c)/(r)/(tm)", "..." → "…",
  ½ ¼ ¾, 1º/2ª, aspas curvas; Enter numa linha "• "/"N. " continua a lista e no item vazio a encerra. Backspace logo depois desfaz
  (`app.troca_automatica`).
  04/12: fluxograma (`core/src/fluxograma.rs`, `featherslide/src/fluxograma.rs`). O usuário vetou o painel de escrever
  texto: Inserir → Fluxograma põe Início → Passo → Fim direto no slide (ou converte a caixa de texto selecionada, uma linha
  por passo); com um passo selecionado o palco desenha dois "+" (`PalcoPrograma::fluxo_mais`, `PalcoMensagem::FluxoMais`):
  embaixo = próximo passo, ao lado = decisão (com "Não" ao lado). Por baixo continua um texto (`#FLUXO`, no 1º passo;
  cada forma tem `#PASSO k`): `Sessao::fluxograma_acrescentar` sincroniza o que se escreveu nas formas (`sincronizar`),
  insere a linha (`acrescentar`) e redesenha num desfazer; `selecao_excluir` com passos selecionados tira o passo e refaz
  as setas. Clicar num passo pega só ele (`expandir_grupos` pula fluxograma). Botão direito num passo → "Selecionar o fluxograma
  inteiro" (`fluxograma_selecionar_tudo`), "Voltar para: …" (laço: `voltar`/`voltas_possiveis`, `TipoMenu::Fluxograma`) e "Virar o fluxograma" (`Sessao::fluxograma_virar`, menu `TipoMenu::Elemento("fluxograma")`). Fluxo comprido não encolhe: continua numa coluna ao lado (deitado: fileira de baixo),
  `faixas_das_linhas` (decisão nunca no fim de uma faixa; `rota` sobe pelo vão até a faixa seguinte).
  Fotos: `FEATHERSLIDE_CAPTURAR_TELA=fluxograma|fluxograma_decisao|fluxograma_deitado|fluxograma_longo`.
  `.pptx` exportado leva todo `Tipo::Caminho` (conectores, desenho livre, mesclar formas, SVG) como `a:custGeom`
  (`gravar::caminho`; antes iam para `de_fora`), `#SETA` = `a:tailEnd`. Decisão com um caminho só escrito: ele vai ao lado.
  Comentários dos slides no `.pptx`: lê o formato antigo (`p:cm` + `commentAuthors.xml`) e o do 365 (`p188:cm`, respostas
  viram comentários seguidos, `status="resolved"`, autores em `authors.xml`); grava o antigo (o LibreOffice lê autor e texto).
  `Comentario::data` (aaaa-mm-dd[Thh:mm:ss]; 4º campo da célula `comentarios` do `.fsdz`, arquivo antigo lê vazia):
  vem de `Dicas::hoje` ao comentar, do `dt`/`created` do `.pptx` e do `dc:date` do `.odp`; a lista mostra dd/mm/aaaa.
  `.odp` lê os comentários do Impress (`officeooo:annotation`: `dc:creator` e os `text:p`).
  Texto no chevron (Diagramas → Processos) começa depois do recorte: `Elemento::margens_do_texto` (usado pelo `quadro`;
  o `.pptx` grava só `margens`). Foto: `FEATHERSLIDE_CAPTURAR_TELA=diagrama_processos`.
  Formas de um grupo (diagrama, fluxograma; não as caixas de texto) também encolhem a letra para caber (`quadro::escala_para`).
  Organizar → Espelhar (`Sessao::selecao_espelhar`): forma com largura/altura negativa (o `flipH`/`flipV` do `.pptx`, lido agora
  em toda forma, não só na linha); foto usa o `visual_imagem`; o texto vai na caixa normal (`quadro::desenhar`).
  Foto: `FEATHERSLIDE_CAPTURAR_TELA=espelho FEATHERSLIDE_CAPTURAR_ABA=organizar`.
  Diagramas: com o diagrama inteiro selecionado, um "+" no canto (`PalcoPrograma::diagrama_mais`, `Sessao::diagrama_mais_visivel`/
  `diagrama_acrescentar`) põe um item no fim, já em edição; só nas categorias que se reorganizam bem (marca `#DIA_LAYOUT`
  ao inserir; pirâmide, Venn, matriz, relações, imagens e comparação não). Reorganizar usa o lugar atual do diagrama.
  Forma de grupo também encolhe a letra para a palavra mais larga caber (não quebra no meio). Foto: `diagrama_mais`.
  Pendências do loop em `PENDENCIAS.md`.
  07/12: setas de `#CON` feitas de retas vão ao `.pptx` como `p:cxnSp` presas às formas (`gravar::conector_reto`: acha
  giro + espelhos que levam `straightConnector1`/`bentConnector2/3/4` aos pontos; pontas como marcas `⟦CXN…⟧` que
  `ligar_conectores` troca por `stCxn`/`endCxn` com o lado mais perto, `ponto_de_ligacao` só para rect/roundRect/diamond/
  ellipse/documento/placa); o leitor desenha `bentConnector2/3/4` como caminho (`mod.rs::conector_dobrado`; abria reto).
  `.pptx` exportado leva `ap.fontes` como `.fntdata` EOT 2.1 sem compressão (`fontes::para_eot`/`gravar`; `fsType`
  restrita fica de fora; o LibreOffice lê). Design → Substituir fonte (`Sessao::fontes_usadas`/`fonte_substituir` em
  `busca.rs`; menu `MenuFonte::Substituir`). Revisão → Acessibilidade (`core/src/acessibilidade.rs`: sem título, foto sem
  ALT, contraste WCAG; menu `MenuFonte::Acessibilidade`, clicar = `AcessibilidadeIr`). Fotos: `FEATHERSLIDE_CAPTURAR_ABA=design
  FEATHERSLIDE_CAPTURAR_MENU=substituir` / `ABA=revisao MENU=acessibilidade` (com menu aberto a captura desenha uma vez antes, para
  medir o botão: o menu sai embaixo dele). Kerning na medida: `medida::kerning` lê os pares (`GPOS` `kern` ou tabela `kern`, latim até
  Latin-1) de toda fonte registrada (embutida ou do sistema) e `largura_embutida` soma. Gráfico com cores do arquivo: `dados::Grafico::cores` (3º campo do cabeçalho, `;`; vazia = paleta), lidas de `c:ser/c:spPr`
  (pizza/rosca: `c:dPt`; colunas/barras de uma série com `c:dPt` = uma cor por barra, `dados::cor_por_barra`) e gravadas no `.pptx` e no SVG. `spc` do `.pptx` lido e gravado como `Elemento::espacamento_letras` (o do trecho com mais
  letras; `texto::espacamento_letras`). Tabela do `.pptx`: `a:tblPr` (`bandRow`/`firstCol`/`lastRow`) vira as opções em `ajustes[0..3]` (sem `bandRow` = sem faixas) e a 1ª `a:latin` das células vira `estilo.fonte`, gravada de volta em cada célula; o desenho e a quebra das células usam essa fonte. Caixa de texto solta (sem `p:ph`) herda o `p:defaultTextStyle` da apresentação (`Leitor::padrao_texto`; sem ele, o `otherStyle` do mestre), como o LibreOffice. Quebra de linha no parágrafo: `quadro::QUEBRA_DE_LINHA` (U+2028) no texto; `quebrar_caixa`/`quebrar_personalizado` abrem linha sem abrir parágrafo; `.pptx` `a:br` e `.odp` `text:line-break` ↔ ele (célula de tabela continua `\n`); Shift+Enter digita. PDF de conferência: `examples/zz_pdf_tmp.rs` não aplica o recorte das fotos (o app aplica).
  **Lançamento sai como v0.5.0** (o usuário vetou 1.0.0 em 02/12); notas em `pacote/notas-0.5.0.md`.
- **Texto que passa da caixa (30/11/2026, no `main`):** nas caixas do layout (título, subtítulo, corpo) a letra encolhe até
  caber, como o "reduzir texto ao ultrapassar" do PowerPoint (`quadro::escala_do_texto`, mínimo 40 %, passos de 2,5 %). Caixa do layout aberta de `.pptx` tem `Elemento::sem_encolher` (coluna
  `sem_encolher` no `.fsdz`; o PowerPoint já aplicou o `fontScale`) e não encolhe até o texto mudar (o `editar` desliga a marca de quem teve o texto trocado). Uma linha só não encolhe
  pela altura (07/12: rótulo de 12 pt numa caixa de 14 pt com entrelinha herdada saía a 70 %). Só no
  desenho: o `estilo.tamanho` guardado não muda; o `.pptx` exportado leva `a:normAutofit fontScale`. A caixa de texto livre não
  encolhe a letra: cresce para baixo ao receber texto (`quadro::altura_para_caber` em `texto_definir`; nunca diminui).
  Tabela: arrastar a divisa entre duas colunas (tabela selecionada, sem giro) muda a largura delas (`PalcoMensagem::Divisa` →
  `Sessao::tabela_divisa_mover`); as frações ficam em `Elemento::ajustes[3..]`, depois das três opções de estilo
  (`dados::fracoes_colunas`, `ElementoDesenhado::divisas`), e vão ao `.pptx` como `a:gridCol`. Linhas iguais: arrastar a divisa
  horizontal muda a altura (`ajustes` = 3 opções + m larguras + n alturas, as alturas só se alguma mudou; `a:tr h`). Coluna ou
  linha inserida/apagada no fim mantém as medidas das outras (`dados::seguir_medidas` em `tabela_dados_definir`).
- **v0.6.0 (16/12/2026):** fluxograma no slide, diagramas com +, formatação ao digitar, espelhar formas, Substituir fonte,
  Acessibilidade, as 24 animações no `.pptx`, `.odp` com animações, gráficos, setas presas, letra e tabelas, rodapé com
  campos, MCP com `slide_dados`; notas em `pacote/notas-0.6.0.md`.
- **v0.3.0 (24/11/2026):** interface em inglês e espanhol, caneta/laser/grade ao apresentar, transições no `.pptx`/`.odp`,
  `.pptx` com forma livre (`custGeom`), degradê, entrelinha, caixa alta e a base do texto certa (`desenho::BASE_DO_TEXTO`).
- **v0.2.2 (16/11/2026):** fontes embutidas no `.pptx` (Barlow Condensed etc.) medidas e desenhadas
  com as próprias larguras: o título não quebra antes da hora nem desce sobre o texto ao abrir (#1).
- **v0.2.1 (12/11/2026):** pelicano 0.1.27 → 0.1.34. Em placa de vídeo sem Vulkan/OpenGL
  utilizável (Intel HD 4000) a janela abre desenhada pela CPU em vez de o app fechar. Leva
  também o que estava em `main` desde a 0.2.0: Recuperação em lista com Descartar, ir ao slide
  pelo número ao apresentar, rodapé "Começar em", margem do `.odp` e as duas auditorias.
  Release: `pacote/gerar.sh` → `.deb`, `.tar.gz`, `.exe` e `SHA256SUMS` com nomes sem versão,
  tag criada pelo `gh release create`. Não há tela de novidades no app: as novidades vão nas
  notas da release.
- Pacote Linux compilado num contêiner Debian 12 (`compilar_linux` no `gerar.sh`, podman ou docker,
  imagem `featherslide-debian12`, build em `target/debian12`): a v0.2.1 e a v0.2.2 saíram compiladas
  aqui e pediam a glibc 2.43, sem abrir no Ubuntu 24.04/22.04 nem no Debian 12. Em 16/11/2026 o
  `.deb` e o `.tar.gz` da v0.2.2 foram trocados na release pelos do contêiner (glibc ≤ 2.36).
- **Idiomas (16/11/2026, no `main`, sem versão):** interface em pt-BR, en-US e es-ES. O português é a
  chave: `localidade::tr("texto")` / `trf("… {} …", &[&x])`; no topo de `dados/en-US.json` e `es-ES.json` fica o
  mapa português → tradução; os textos com chave (`ferramentas_texto`, `ajuda`, `dicas`) ficam em seções
  com a mesma forma nos três arquivos, lidas por `localidade::no_caminho` (teste
  `textos_com_chave_existem_nos_tres_idiomas`). Listas suspensas: opções em português no código, `localidade::lista` para mostrar e
  `de_volta` para voltar ao valor. Os ajudantes da faixa e das Configurações traduzem o rótulo com
  `tr_se_houver` (aceita texto já traduzido). Configurações ▸ Aparência ▸ Idioma da interface
  (`config.idioma`, vazio = `LANG`). Guardas: `localidade::tests` (todo `tr("…")` literal tem en e es) e
  `app::em_ingles_e_espanhol_as_telas_principais_nao_pedem_texto_sem_traducao` (monta início, editor, as abas,
  Configurações e Ajuda e falha se o `tr` pediu texto sem tradução). Fotos: `LANG=es_ES.UTF-8
  FEATHERSLIDE_CAPTURAR=… FEATHERSLIDE_CAPTURAR_TELA=inicio|arquivos|config|ajuda`. Texto novo: sempre com `tr`
  e nas três línguas. Fica em português de propósito: respostas do MCP, linhas do Console (`[erro]`…) e o
  conteúdo dos modelos de slide. Limite: "Tópicos principais", "Guias rápidos" e os botões de guia da Ajuda
  são texto fixo do feather-ui (v0.3.16), sem tradutor.
- Janela com barra própria: `transparent` (fora do Windows) e `cromo::moldura_redimensionavel_com`
  — cantos de 14 px, borda de redimensionar (`Mensagem::Puxar` → `DragResize`), reta maximizada
  (`Event::Maximized` → `app.maximizada`). Igual ao FeatherDB.
- F12: o Monitor comum (`feather_ui::monitor`); `registro.rs` só guarda as linhas até o tique
  entregá-las ao Console. Aba Organizar: grupo Alinhar como no FeatherPDF ("Ao slide" /
  "À seleção", `alinhar_ao_slide`). Abas de documento com X (`Acao::FecharAba`).
- Gravação automática e pontos de recuperação em fundo (`arquivos::gravar_em_fundo` →
  `Mensagem::GravadoEmFundo`, anotado no documento pelo rascunho); fechar/sair gravam na hora.
  `.pptx`/`.odp` salvo vai para um `.fsdz` ao lado sem cobrir outro (`fsdz_ao_lado`).
- MCP ao vivo (`mcp_vivo.rs`): o canal de `featherslide_mcp::ao_vivo` entrega cada pedido ao
  `update`, que empresta a sessão ao agente do MCP. `FEATHERSLIDE_VIVO=0` desliga.
- Leitura de arquivo de fora: cada parte do ZIP tem teto de 512 MB descompactada
  (`pacote::ler_com_teto`) e o XML, 256 níveis (`xml::PROFUNDIDADE_MAXIMA`).
- Canvas: o `Renderer` usa coordenadas da janela; só caminhos, `fill_text` e imagens seguem
  `push_transform`. Capturas: `FEATHERSLIDE_CAPTURAR=foto.png`, `FEATHERSLIDE_CAPTURAR_ABA=organizar|…`.
  Testes com limite: `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 cargo test --release -j 4`.

## Transições no `.pptx` (23/11/2026, no `main`, sem versão)

- `io/src/pptx/transicao.rs`: `p:transition` lido e gravado (fade, cover, push, pull, wipe, zoom ↔ Esmaecer,
  Deslizar, Empurrar, Revelar, Cortina, Zoom; `dir` do pptx é para onde anda, a `Direcao` é de onde vem).
  Grava como o PowerPoint: `mc:AlternateContent` com `p14:dur` (duração exata) e `Fallback` só com `spd`;
  `advTm` = `Transicao::apos`. Efeito do PowerPoint que não temos toca como esmaecer (`shortcut:`).
  Conferido no LibreOffice (pptx → odp: pushWipe fromBottom, 2 s, avanço em 5 s).
- `.odp` (só leitura): `odp::transicao` lê o `anim:transitionFilter` da página (fade, pushWipe, slideWipe e o reverse, barWipe) e o avanço do estilo (`presentation:transition-type="automatic"` + `presentation:duration`). Conferido: nosso .pptx → Impress → .odp → FeatherSlide volta igual.

## Tamanho do slide ao abrir `.pptx`/`.odp` (05/11/2026, issue #1)

- Antes, todo arquivo de fora virava 16:9 ou 4:3 com escala diferente em x e y: num slide
  16:10, A4 ou personalizado, tudo esticava e andava um pouco. `Proporcao::de_tamanho`
  (core) devolve a proporção padrão só quando a razão bate (±0,5 %); senão, `dimensoes`
  recebe o tamanho real em pontos (escala 1, igual nos dois eixos). Teste:
  `io/tests/importar.rs::pptx_16_10_mantem_o_tamanho_e_nao_estica`.
- Se o usuário ainda vir deslocamento num 16:9/4:3, a próxima suspeita é a medida
  aproximada do texto (item 4 da Fila), não a geometria.
- 16/11/2026: era a fonte embutida. O `.pptx` traz a fonte (`ap.fontes`), mas o palco não a
  registrava no pelicano e o motor media como Sans: letra estreita (Barlow Condensed) quebrava
  antes e o título descia sobre o texto de baixo. Agora `medida::registrar_embutidas` (chamado
  em `Sessao::quadro`) mede pelas larguras do próprio TTF (`ttf-parser`) e
  `desenho::registrar_fontes` (no `view`) passa os bytes ao `pelicano::load_font`.

## Auditoria e brainstorm de 11/11/2026

- **Sobrescrito/subscrito (`indices_texto`):** "Substituir" (um por vez) e Aplicar dos Tópicos
  trocavam o texto sem `atualizar_indices`; o trecho passava do fim e o `.fsdz` salvo **não abria
  mais** (`texto_formato::validar` recusava o arquivo inteiro). Os dois acompanham o texto agora e
  o leitor do `.fsdz` só descarta o trecho torto (o arquivo abre).
- **Tópicos:** título de duas linhas não encolhe mais para a primeira ao aplicar sem mexer.
- **`.odp`:** `text:s text:c` tem teto de 1000 espaços (um arquivo de kB pedia GB de memória).
- **Metadados de `.pptx`/`.odp`:** valores estendidos acima de 16 kB ficam de fora (o leitor do
  `.fsdz` recusava o mapa e o arquivo salvo não abria).
- **Excluir** guarda os bytes do original com a extensão dele (`excluida-….pptx`); antes um
  `.pptx` virava `.fsdz` e perdia o que não importamos. Recuperar só reaproveita como rascunho um `.fsdz`.
- **Recuperação:** só lê (para o título) os rascunhos que aparecem na lista (`RECUPERACOES_VISIVEIS`).
- **Zoom de slide:** `atualizar_imagens_de_gatilhos` só redesenha o PNG quando o quadro do destino
  mudou (resumo do JSON do quadro em `gatilhos_desenhados`) e tira do `cache_quadros` o slide que mudou.
- `recentes::ler_arquivo` saiu (era cópia de `documentos::ler`).
- **Apresentando:** número + Enter vai ao slide (`numero_digitado`); End vai ao último slide
  **visível** (pula ocultos, respeita o roteiro personalizado: `ultimo_visivel`).
- **Rodapé → Começar em** (FTS-0974): `Rodape::numero_inicial` (padrão 1, 0 a 9999), 6ª coluna do
  texto `rodape` em `apresentacao.arrow` (arquivo antigo lê 1).
- **`.odp` margem interna:** `fo:padding-*` / `fo:padding` do estilo vira `Elemento::margem`.
- 2ª auditoria: Tópicos troca só a 1ª linha do título (as de baixo ficam); a cópia de Excluir de um
  arquivo sem extensão conhecida vira `.fsdz` (senão sumia da Recuperação); o resumo do zoom inclui a
  foto (documentos sem identificador dividiam a chave); algarismo digitado sobrando de uma apresentação
  não vale na seguinte.
- Data local no Windows: feita em 23/11/2026 (`data_local.rs`, sem o `date`: fuso por `localtime_r`/`GetLocalTime`,
  calendário em conta; também conserta o macOS, cujo `date` não aceita `-d`). Ponteiro laser feito em 23/11/2026 (tecla L: `Reproducao::laser`, ponto vermelho com brilho no cursor e mira; sem foto, a captura não tem mouse). Caneta feita em 23/11/2026 (Ctrl+P; `Reproducao::tinta` por slide, só na memória até sair; E apaga; `Acao::TintaInicio/TintaPonto`; teste `caneta_risca_o_slide_e_e_apaga`). Grade de slides feita em 23/11/2026 (G ou -: `view_grade_de_slides`, 4 por linha, o atual com borda; clique = `Acao::Ir`, Esc fecha só a grade; sem foto, a captura não entra na apresentação). espanhol (es-ES) — feito em 16/11/2026.

## Brainstorm de 05/11/2026 — entregas

- **Margem por caixa:** `Elemento::margem: Option<[f32; 4]>` (esq, cima, dir, baixo; `None` = padrão
  `MARGEM_X/Y`), `Elemento::margens()`; `quadro.rs` usa a da caixa. Coluna `margem` no `.fsdz`
  (texto `a,b,c,d`, vazio = padrão; sem subir a versão). O `.pptx` grava `lIns`… nela, em qualquer
  forma; a caixa não é mais movida. `.odp` (`fo:padding-*`) ainda não lê.
- **Ensaiar intervalos** (Apresentação → Ensaio): `app.ensaio` soma o tempo por id de slide
  (`ensaio_marcar` em `ir_na_apresentacao` e ao sair); ao sair, `Sessao::tempos_do_ensaio` grava
  `Transicao::apos` numa edição. Durante o ensaio o avanço automático antigo fica desligado.
- **Modo de leitura** (Exibir): `app.modo_leitura` apresenta sem tela cheia e sem plateia.
- **Animações de saída:** `Animacao::saida` (coluna `anim_saida` no `.fsdz`); `efeitos_atuais` e a
  prévia invertem o andamento (`1 - p`). Um elemento tem uma animação só (entrada ou saída).
- **Modelos:** 25 em `MODELOS` (6 novos: reunião, treinamento, estudo de caso, defesa de TCC, evento,
  alto contraste), cada um com tema próprio; reaproveitam o desenho de um anterior pelo mapa no
  começo de `decorar` (e o roteiro, em `telas`, só no alto contraste).
- **MCP ao vivo (#3):** pedidos seguidos do agente (sem edição da pessoa no meio, até 30 s) viram um
  passo do desfazer (`Sessao::marca_desfazer` / `juntar_desfazer_desde`, `app.mcp_grupo`); o que
  ele mudou no slide da tela fica selecionado e a barra de status conta os slides tocados.
  15/12/2026 (no `main`): `ferramentas::chamar` confere os argumentos pelo esquema (`conferir_argumentos`: nome desconhecido,
  tipo errado e obrigatório faltando são erro; `null` = não informado) e a formatação é lida e conferida antes de mexer
  (`formatos_pedidos`: cor só `#rrggbb`/`#rrggbbaa` ou vazia, alinhamento com `justificado`, vertical) — antes "center",
  "azul" ou "bold" davam "ok" sem fazer nada. `imagem` aceita caminho de arquivo (PNG/JPEG/WebP/BMP/GIF ≤ 50 MB) ou data URL;
  as duas são recusadas acima de 40 MP (só o cabeçalho é lido). Tipo errado lista os tipos; x/y/largura/altura vão juntos.
  `slide_elemento_excluir` acha o id em qualquer slide (`ir_ao_elemento`, o mesmo do editar) e devolve `excluidos` (peça de
  grupo leva o grupo, como o clique). `slide_abrir` com `.pptx`/`.odp` importa.
  Rodada 2 (15/12): `slide_dados` (id + `linhas`, grade de texto/número; `tipo`/`titulo` só no gráfico) usa
  `tabela_dados_definir`/`grafico_definir` num passo; `slide_resumo` de um slide mostra `dados` de tabela e gráfico.
  `renderizar.rs::pintar_forma` partido em `pintar_imagem`/`recortar_imagem`/`pintar_forma_nativa`/`pintar_forma_simples`
  (o clippy do crate voltou a passar). Editor: setas seguidas são um passo do desfazer (`Sessao::selecao_empurrar`,
  como `texto_digitar`: mesma seleção, nada no meio, < 2 s).
  Rodada 3 (15/12): fluxograma refeito (acrescentar, voltar, excluir passo, painel) guarda o arraste de cada passo
  (`fluxograma_desvios`: posição menos o layout guardado, menos o que a área andou; por texto único; virar descarta).
  MCP: `ir_ao_elemento` usa `Sessao::selecionar_so` (sem `expandir_grupos`): editar/excluir um #id de grupo age só na peça.
  A célula em edição já seguia a grade trocada pelo agente (`acompanhar_texto_em_edicao`; teste com `slide_dados`).
  Rodada 4 (15/12): Delete que escapa de um campo de texto do pelicano (cursor no fim) não apaga mais a forma:
  `app.campo_em_foco` deduz o foco pelas levas de eventos (`Mensagem::Pressionou`/`TeclaVista` vêm do `on_window_event`,
  depois do que os widgets publicaram): clique sem ação de widget = campo; tecla que não chegou ao `on_unhandled_event` =
  campo; clique que virou ação (palco, botão) devolve o Delete ao slide. Diagrama: o "+" acrescenta depois do item clicado
  (`Sessao::item_clicado`, gravado em `selecionar_no_ponto` antes de pegar o grupo; sobe o novo com `mover` até o lugar).
  `dados::primitivas_grafico` partido em `Desenho` (um método por tipo de gráfico).
- **Estrutura de tópicos** (Exibir → Tópicos): `core/src/topicos.rs` (texto ↔ títulos e corpos, aplicar
  numa edição, nunca apaga slide) e o painel `featherslide/src/topicos.rs` (`text_editor` do pelicano).
- **Medida do texto (Fila 4):** `core/src/medida.rs` tem as tabelas AFM do FeatherDocs (Helvetica =
  Liberation Sans, Times = Liberation Serif, monoespaçada 600); `largura_na_fonte`/`quebrar_na_fonte`
  escolhem pela família. `Disposicao::de(&ElementoDesenhado)` leva a fonte ao cursor e à ortografia.
  Família desconhecida (Calibri) mede como Sans: medir com a fonte exata da tela pede o medidor do pelicano.
- **Exportar `.pptx`** (botão na barra de cima): `io/src/pptx/gravar.rs` — um mestre e um layout em branco,
  tema próprio, slides com `p:sp` (geometria pronta por `Tipo`), `p:pic`, fundo sólido, giro, margem e
  anotações (com `notesMaster`). Tabela → `a:tbl` (cabeçalho e linhas alternadas como no slide);
  gráfico → `ppt/charts/chartN.xml` nativo com os valores em `c:numLit` (sem planilha embutida).
  Ícone, WordArt e caminho ficam de fora e são contados (`Gravado::de_fora`).
- **Cabeçalho e rodapé** (Inserir → Data e hora / Nº do slide): `Apresentacao::rodape` (coluna `rodape`
  em `apresentacao.arrow`), `core/src/rodape.rs` gera caixas `Papel::Fundo` na hora do quadro (ids no
  topo do u64; não ficam no slide), `Dicas::hoje` traz a data local; com número, a versão do quadro
  leva o índice (miniatura não fica velha). Vai para o PDF como caixas comuns; no `.pptx`, caixas com o nome
  `pptx::NOMES_DO_RODAPE` ("Rodapé data/texto/número"), o número como campo `a:fld type="slidenum"`, a data
  "de hoje" (sem data fixa) como campo `datetime1` e o `firstSlideNum` da numeração inicial. A data que volta
  como campo (`a:fld datetime…` ou `text:date` sem `text:fixed`) é a "de hoje" de novo. Ao abrir o `.pptx` ou o `.odp` (o LibreOffice guarda o `draw:name`),
  `pptx::rodape_das_caixas` tira essas caixas e refaz o `Apresentacao::rodape`.
  Falta: numeração inicial, por slide, e em anotações/folhetos.
- **Gráficos rosca e área:** `dados::primitivas_grafico` (rosca = pizza com furo de 55% na cor do fundo;
  área = polígono claro + linha forte por série), galeria, janela de dados, adaptador comum (`area`) e
  `.pptx` (`c:doughnutChart`, `c:areaChart`).
- **Prévia do MCP** (`featherslide-mcp/src/renderizar.rs::pintar_primitivas`): agora desenha as peças de
  tabela, gráfico e ícone (antes só vetores: a IA via tabelas e gráficos em branco).
- **Tabelas:** colar texto com Tab (FeatherSheet/Excel) vira tabela (`dados::grade_colada`,
  `Sessao::tabela_de_grade`, até 60 × 20, um Ctrl+Z). Estilo em `Elemento::ajustes` da tabela:
  `[alternadas, 1ª coluna, totais]` (`dados::opcoes_tabela`; sem ajustes = só alternadas); a cor do
  cabeçalho é o preenchimento, as faixas são ela 85% clara, cabeçalho escuro tem letra branca
  (`cor_escura`). Faixa: Inserir → Estilo da tabela. O `.pptx` leva o mesmo. Conferido abrindo no LibreOffice (snap só lê arquivos na home).
- Textos da faixa: desde 16/11/2026 passam pelo `localidade::tr` (pt-BR, en-US, es-ES).

## Auditoria de 05/11/2026 (11 correções)

- **Links:** `Sessao::link_do_elemento` valida de novo (só http/https/mailto exatos); link vindo de
  `.fsdz` recebido não chega mais ao `rundll32`/`xdg-open`.
- **Gravação em ordem:** toda gravação tira uma `senha()` na thread da janela e passa por
  `arquivos::gravar_em_ordem` (cadeado + maior senha por caminho): o salvamento automático que
  termina depois de um Ctrl+S não cobre a versão nova. `Gravacao::origem` guarda o caminho do
  pedido; se um "Salvar como" trocou o caminho no meio, o novo fica.
- **Histórico:** `documentos::VERSOES_GUARDADAS = 20`; as mais velhas saem a cada gravação.
  O MCP (`slide_salvar`) também usa `documentos::salvar` (com histórico).
- **`.pptx`:** margem interna (`lIns`/`tIns`/`rIns`/`bIns`) entra na caixa de texto sem fundo
  (o quadro só tem `MARGEM_X/Y` fixas; forma desenhada fica com a fixa — `shortcut:` no código).
  Grupos girados/espelhados: `Transformacao::giro` (matriz de giro/espelho) gira o centro dos
  filhos e soma o ângulo; exato com escala igual nos eixos.
- Conta-gotas usa a foto reduzida (`raster_reduzido`) e uma só conta de enquadramento
  (`ponto_na_imagem`).

## Formas comuns no `feather-shapes` (14/10/2026)

- A parte pura de formas, ícones e diagramas saiu do core para o crate comum
  `feather-shapes` (repositório `../feather-shapes`, tag local v0.1.0, ainda não
  publicada: cada raiz de build tem `[patch]` com o caminho local). Geometria de
  `formas`/`novas_formas`/`outras_galerias`, recorte das `booleanas`, `wordart`,
  `svgpath`, catálogo e busca de `icones` (dados Tabler e `tools/gerar_tabler.py`
  foram junto), `diagramas` (modelos), arranjos do `editor_diagrama` e a aparência
  de `estilo_forma` (com `Sombra`).
- Os módulos do core continuam com os mesmos caminhos públicos (reexportam) e
  ficam com `Elemento`, `Sessao`, desfazer e `Primitiva`. A ponte é
  `core/src/formas_comuns.rs` (`Tipo` ↔ `TipoForma`, item de diagrama →
  `Elemento`, geometria → `Primitiva`). `Tipo::TODOS` e o `.fsdz` não mudaram;
  a saída das funções de geometria foi comparada byte a byte antes e depois.

## Vetores SVG — seção 6.3 (08/10/2026)

- **Inserir → SVG…** importa geometria de cores sólidas como um grupo vetorial;
  **Formato da Forma → Vetores → Converter SVG** libera suas peças para edição.
  Preenchimento, contorno e tamanho usam os controles existentes.
- `core/src/vetores.rs` preserva M/L/Q/C/Z e fill-rule em `Tipo::Caminho`, campo
  `dados` com prefixo `SVG1`. Curvas são normalizadas na caixa e permanecem
  vetoriais no `.fsdz`, no canvas Iced e no PDF. A prévia MCP usa os mesmos segmentos.
- `io/src/svg.rs` usa usvg, com resolução externa desativada. Máscaras, filtros,
  gradientes, padrões, texto/imagens, opacidade de grupo e traços especiais
  ainda são recusados explicitamente. FTS-0446/0447/0449 permanecem `[/]`.
- **Exportar SVG…** exporta a seleção de vetores, ícones e caminhos; usa o tamanho
  do slide como viewBox. Não é exportação completa de slides com fotos/texto.
- Testes: importação de curvas/transformações/alfa/furos, edição e desfazer,
  ampliação sem perda, persistência `.fsdz`, SVG ida/volta, Bézier/evenodd no PDF
  e renderização da prévia com furo transparente ao fundo do slide.

## Comandos atuais (de dentro de `featherslide/`)

```bash
cargo run --release --manifest-path crates/featherslide/Cargo.toml
cargo test --release --manifest-path crates/featherslide/Cargo.toml
cargo test --manifest-path crates/featherslide-core/Cargo.toml
cargo test --manifest-path crates/featherslide-io/Cargo.toml
cargo test --manifest-path crates/featherslide-ortografia/Cargo.toml
```

## Categorias de diagramas (FTS-0587–0600, 08/10/2026)

- `core/src/diagramas.rs`: 14 modelos gerados com formas, conectores e
  textos nativos, agrupados por `grupo` e inseridos em uma edição.
- `gui/src/faixa_abas.rs`: **Inserir → Diagramas**; a galeria
  `gui/src/galeria_figuras.rs` desenha prévias da mesma geometria do motor.
- 13 categorias completas como modelos editáveis; **diagramas com imagens
  permanecem parciais**, pois os espaços de foto são placeholders vetoriais.
  Adicionar fotos reais a nós, editar hierarquia semântica ou fazer round-trip
  de SmartArt de PPTX são etapas distintas ainda pendentes (9.2/32).
- `.fsdz` utiliza os mesmos elementos/grupos persistentes já existentes;
  testes no core e IO. Conferir visualmente no Ubuntu.

## Animações de entrada (FTS-0760–0772, 08/10/2026)

- `modelo.rs`: 12 novas variantes anexadas a `TipoAnimacao::TODOS` sem mudar
  códigos antigos. `fsdz.rs` passa a v10 (novos códigos 7..18), mantendo leitura
  dos arquivos v9. `faixa_abas.rs` oferece seletor de 19 efeitos e três atalhos.
- `desenho.rs`: máscaras por elemento (Surgir, Dividir, Apagar, Forma,
  Barras), rotação (Roda/Girar), interpolação (Flutuar/Deslizar), rebote e
  escalas (Expandir/Contrair). Motor continua com undo/ordem e prévia no Iced.
- FTS-0773 Pulso segue efeito de ênfase, não de entrada. Máscaras em imagens
  podem variar conforme renderizador; conferir animações no Ubuntu, em especial
  sobre fotografias.

## Arrastar e soltar seções (FTS-0115/0119, 08/10/2026)

- No painel de miniaturas, clicar no cabeçalho continua recolhendo/expandindo.
  Arrastar pelo cabeçalho e soltar em **outra seção ou slide dela** move a seção
  completa com todos os slides em uma operação de desfazer.
- O alvo mostra linha azul de inserção; um cartão flutuante identifica a
  seção arrastada. Arrastar para cima insere antes do alvo; para baixo,
  depois dele. Funciona entre seções não adjacentes e recolhidas.
- O motor identifica seções por limites/índices, não por nome; admite
  seções homônimas e padrão implícito. Os IDs dos slides são preservados.
- A interface preserva quais seções estavam recolhidas por ID do cabeçalho
  e pode desfazer com Ctrl+Z. Testes cobrem os casos de motor e fluxo Iced;
  validar o movimento do mouse no Ubuntu permanece necessário.

## UI compartilhada (08/10/2026)

- O tema anteriormente em `gui/src/tema.rs` foi extraído para
  `/feather-ui/src/tema.rs`; no gui, o módulo antigo apenas reexporta a
  mesma API, evitando mexer em dezenas de chamadas já testadas.
- `faixa_abas.rs` usa `feather_ui::componentes` para botão grande,
  botão pequeno e grupo da faixa, mantendo as mensagens FeatherSlide locais.
- FeatherDocs/FeatherSheet ainda não usam Iced; sua integração acontecerá
  durante a migração dos próprios front-ends e não afeta os executáveis Tauri.
- Não existe Workspace global nem ligação dinâmica; as dependências são
  compiladas em cada aplicativo nativo.

## Arquitetura

### Outras galerias — FTS-0327–0340 (08/10/2026)

- Inserir → Formas organiza fluxogramas, balões, faixas/fitas, ondas/explosões,
  matemática, ação, conectores e desenho livre. São 24 modelos vetoriais em
  `core/src/outras_galerias.rs`, com prévias Iced, seleção, formatação,
  redimensionamento, rotação e desfazer. Não são ícones bitmap.
- Conectores reto, cotovelo e curvo conectam duas formas selecionadas ou pedem
  cliques na origem e no destino; Esc cancela. Com uma selecionada, basta
  clicar no destino. As âncoras
  seguem as bordas das caixas após edições. Cópias remapeiam os IDs quando
  incluem as duas formas; sem elas, a cópia é um traço independente.
- Desenho livre: arrastar no palco, com prévia imediata; soltar insere um caminho
  aberto. Esc cancela. Limite de 10.000 pontos; uma transação no histórico.
- Formas de ação Início/Anterior/Próximo recebem destino de slide na inserção;
  Informação é uma forma para configurar um hiperlink pelos comandos existentes.
- Persistência `.fsdz` v11: caminhos `SVG1` e âncoras `#CON` dentro da coluna
  `dados`; os formatos anteriores continuam legíveis. Tela/PDF/MCP reutilizam
  primitivas vetoriais. As curvas dos modelos preservam Bézier.
- Limites: não há editor de vértices ou roteamento que evite obstáculos;
  ancoragem usa a caixa, não o contorno exato de uma forma girada. Excluir um
  alvo mantém o traço na última posição. As formas não possuem texto interno;
  pode-se sobrepor e agrupar uma caixa de texto. Validação visual ainda pendente.
- Testes: `core/src/outras_galerias.rs`, `io/tests/fsdz.rs` e testes do app Iced.

- `crates/featherslide-core` — o motor, só `serde`: `modelo` (Apresentação, Slide, Elemento,
  coordenadas em pontos, 16:9 = 960×540), `layouts` (título, título e conteúdo, seção, dois
  conteúdos, somente título, em branco), `medida` (largura **aproximada** do texto),
  `quadro` (o slide pronto para pintar: linhas já quebradas e posicionadas), `sessao`
  (estado, versão por slide), `slides`, `elementos`, `edicao` (desfazer por retrato da
  apresentação inteira, até 200 passos).
- `crates/featherslide-io` — `.fsdz` (ZIP + `data/apresentacao.arrow`, `slides.arrow`,
  `elementos.arrow`, `assets/` para imagens). Sem JSON no arquivo, como o `.fdoz`.
- `crates/featherslide` — a interface no pelicano; chama core/io diretamente.

## Limpeza da interface web (08/10/2026)

O código TypeScript, seus testes, páginas HTML e configurações npm/Vite/Tauri
foram retirados após a migração da interface para Iced. Execute e valide o
aplicativo com Cargo, usando os comandos acima. A Ajuda preserva seu conteúdo
em `crates/featherslide/dados/pt-BR.json`. Recursos de fontes e ícones são
preservados para reutilização; a limpeza não implica que todas as funcionalidades
do inventário estejam concluídas.

## Decisões não óbvias

- **Casca copiada, não importada** (regra 3): menu, faixa, tema, paletas, configurações e
  Ajuda vieram do FeatherDocs; Monitor e console do FeatherCAD. Mudança na casca de um
  app precisa ser repetida nos outros até virar pacote comum.
- **Quadro em JSON**, não binário: um slide tem dezenas de elementos, e a versão por slide
  já evita pedir de novo o que não mudou. Rever se aparecer slide pesado.
- **Seleção mora no motor** (como o cursor no FeatherDocs): os comandos agem sobre ela.
- **Edição de texto nativa**: cursor e alteração do conteúdo são tratados pelo
  motor Rust; a interface Iced recebe as teclas e desenha o cursor. A medida
  do texto usa as tabelas AFM (Liberation Sans/Serif); famílias fora delas ainda são aproximadas.
- O que não tem motor aparece na faixa como "Em breve", desabilitado, com a dica do que
  fará (mesma decisão do FeatherDocs).

## Operações booleanas de formas (FTS-0363–0367, 07/10/2026)

- Implementadas em `crates/featherslide-core/src/booleanas.rs`, expostas em
  **Formato da Forma → Mesclar formas** (com duas ou mais formas selecionadas) no Iced. União, interseção,
  subtração (primeira selecionada menos as demais), combinação (XOR)
  e fragmentação em áreas separadas.
- Segmentos de forma são recortados e classificados geometricamente no Rust,
  **sem rasterizar**, produzindo `Tipo::Caminho` com anéis normalizados em
  `Elemento::dados`. Suporta retângulos, elipses, triângulos, setas,
  formas adicionais da galeria e novos caminhos; círculos e cantos arredondados
  são aproximados por segmentos vetoriais.
- O caminho é desenhado pelas `Primitiva::Caminho`, preserva buracos,
  aceita edição de cor/contorno/transformação e usa o mesmo histórico de
  desfazer/refazer. `.fsdz` formato 5 preserva o código novo sem alterar os
  códigos dos tipos antigos.
- Testes do motor cobrem operações, áreas, furos, fragmentação, desfazer,
  e interseção vazia; teste do formato confirma o round-trip. Restrições:
  apenas formas fechadas sem imagens ou texto especial; limites geométricos
  e precisão dependem de tolerâncias para curvas e casos degenerados.
  **Validação visual no desktop ainda é necessária**.

## Formas adicionais e faixa compacta (07/10/2026)

- FTS-0287 (triângulo retângulo), FTS-0293 (heptágono), FTS-0295 (decágono) e
  FTS-0296 (dodecágono): `Tipo` nativo, contorno em `formas.rs`,
  inserção pela galeria existente de Formas, renderização Iced e PDF via
  `formas::pontos`, persistência `.fsdz` e uso nas operações booleanas.
- Compatibilidade: variantes novas de `Tipo::TODOS` acrescentadas **no final**
  para preservar os códigos posicionais dos arquivos existentes.
- Faixa de opções: Mesclar formas, distribuir, centralizar e agrupar usam
  ícones Tabler **já existentes**, com nome completo e explicação no tooltip;
  não introduzir ícone duplicado nem comando sem funcionalidade.

## Formas básicas completas (5.1; FTS-0282 a FTS-0312)

- Implementadas as formas pendentes FTS-0298–0300 e FTS-0302–0311:
  **anel, arco, corda, cubo, cilindro, moldura, canto em L, placa, sol, lua,
  coração, raio e nuvem**, além de círculo próprio (FTS-0285) e estrelas
  de **4, 5, 6, 8, 10 e 12 pontas** (FTS-0312).
- Modelo `Tipo` contém novos identificadores **no fim de `Tipo::TODOS`**,
  preservando os valores dos 32 tipos anteriores. A geometria fica em
  `core/src/novas_formas.rs`, em pontos vetoriais, nunca em bitmap.
- Integração: galeria de Formas gera previews da própria geometria; ao
  inserir, o elemento é editável, aceita mover, redimensionar, girar, formatar,
  desfazer/refazer e persistir no `.fsdz`. Círculo mantém lados iguais;
  anel e moldura têm vazios reais para preenchimento e seleção; arco é aberto,
  sem preenchimento; cubo e cilindro são ícones **2D**, não sólidos 3D.
- Iced e PDF consomem primitivas vetoriais do motor; a prévia MCP também
  desenha os mesmos contornos. A união/subtração aceita as regiões fechadas,
  mas não o arco aberto. Curvas são **aproximadas por vértices**; não há
  alças Bézier ou controle paramétrico individual de cada desenho.
- Evidências: testes de geometria e furos em `novas_formas.rs`, seleção/
  proporção em `core/tests/sessao.rs`, round-trip em `io/tests/fsdz.rs`,
  e CI Rust/Iced. **A conferência visual no Ubuntu continua necessária**.
- `.fsdz` formato **6**: identifica novos tipos de formas sem deixar binários
  antigos interpretarem códigos desconhecidos como caixas de texto; arquivos
  formato 5 continuam legíveis na versão atual.

## Propriedades do documento (FTS-0053–FTS-0070; 07/10/2026)

- Campos gerais **Título, Assunto, Autor, Empresa, Gerente, Categoria,
  Palavras-chave, Comentários e Idioma** editáveis pelo painel
  **Propriedades** (ícone já existente na barra superior). A janela trabalha
  com rascunho: **Aplicar** registra uma edição única no histórico,
  **Cancelar** não altera o documento. Respeita arquivo somente leitura.
- Campos automáticos: data de criação, última modificação e último autor,
  revisões (monotônicas mesmo depois de desfazer/refazer), identificador
  estável e tempo de edição **estimado** pelo intervalo de atividade entre
  ações (até 300 s por intervalo). Datas ausentes: "Não disponível".
- Propriedades personalizadas e metadados estendidos são mapas editáveis,
  com chaves únicas, exclusão, limites de tamanho, validação e Unicode.
  Estatísticas computadas no Rust em tempo real: slides, slides ocultos,
  elementos, formas, textos, imagens, tabelas, gráficos, animações,
  notas, seções, comentários, palavras/caracteres e fontes embutidas.
- Persistência **.fsdz v7**, novas colunas `data/apresentacao.arrow`,
  sem JSON no arquivo; leitor aceita versões anteriores com valores padrão.
  Importação de PPTX: `docProps/core.xml`, `app.xml` e `custom.xml`;
  de ODP: `meta.xml`. Metadados que a origem não possui permanecem
  desconhecidos, sem inventar uma data histórica.
- Ao duplicar uma apresentação, o conteúdo e as propriedades editáveis
  permanecem, mas nasce outro **identificador, criação e histórico de edição**.
  O idioma informativo do documento não substitui o idioma do corretor.
  Não promete round-trip PPTX/ODP nem paridade com todos os atributos
  externos; validação visual do painel no desktop ainda é necessária.
- Testes: `core/src/metadados.rs`, `core/tests/sessao.rs`,
  `io/tests/fsdz.rs`, `io/src/metadados_externos.rs` e
  `gui/src/propriedades.rs`; GitHub Actions verifica core/IO/Iced.

## Operações de slides — seção 2.1 (FTS-0089–0112)

- Operações nativas de slides implementadas em core/src/operacoes_slides.rs,
  reutilizando estruturas de Slide, FonteEmbutida e tema já existentes.
  Inserir slide antes/depois, duplicar, copiar, recortar, colar, excluir,
  mover/reordenar e ocultar/exibir múltiplos slides em uma única transação.
- Área de transferência interna vive no app Iced (gui/src/app.rs) e funciona
  entre documentos abertos na mesma instância; Ctrl+C/X/V/A age sobre
  miniaturas quando estas têm foco, sem interferir na edição de texto/objetos.
  Preservar formatação mantém o visual; adaptar aplica paleta/fontes e decoração
  do tema de destino. Links internos entre slides copiados são remapeados;
  links que apontam fora da seleção são descartados.
- Reutilização seletiva: menu da miniatura → "Reutilizar slides de outro
  arquivo…" aceita .fsdz/.pptx/.odp; painel gui/src/reutilizar_slides.rs
  permite marcar páginas e escolher o estilo da colagem. "Importar todos
  os slides…" reutiliza Arquivos → Importar já existente (adiciona ao fim).
  A interpretação de formatos externos continua parcial.
- Exportar um slide individual usa o exportador PDF do slide atual; "Ir para
  o slide número…" aceita 1..N e não altera o documento.
  Restaurar layout recompõe as caixas do layout e preserva textos/formas
  livres. Aplicar layout aos slides selecionados é uma edição única.
- Operações de grupo respeitam a exigência de ao menos um slide por arquivo.
  Desfazer/refazer é um passo por lote; IDs de slides/elementos são novos na
  duplicação, colagem e reutilização; proporções são ajustadas ao destino.
- Testes do motor em core/src/operacoes_slides.rs validam inserção antes,
  transferências e IDs, tema, lote e undo; io/tests/fsdz.rs valida
  imagem/notas persistentes após colagem e reabertura. Validação de uso visual
  com mouse/arrasto no Ubuntu segue pendente. Não há integração do
  clipboard de slides com outros programas (somente entre abas do app).

## Estrutura — seção 2.2 (FTS-0113–0123)

- **Seções:** criar/renomear/excluir e recolher/expandir já existiam.
  Mover e reordenar seções agora usa o menu do botão direito no cabeçalho
  (subir/descer), movendo o bloco inteiro em um único desfazer.
  Com várias miniaturas marcadas, botão direito no cabeçalho da seção de
  destino → **Mover slides marcados para esta seção**. O motor mantém IDs,
  elementos, notas, animações, conteúdo e limites; não copia nem recria slides.
- **Apresentações personalizadas:** aba Apresentação → **Apresentações
  personalizadas**. Criar a partir dos slides marcados; acrescentar, remover
  e reordenar com ↑/↓. Omitir slides em um roteiro não altera o ocultamento
  global da apresentação. Reprodução segue a ordem personalizada, inclusive
  navegação anterior/próximo e repetição. Os roteiros usam IDs estáveis:
  reordenar a apresentação geral não altera o roteiro; slides excluídos
  aparecem como ausentes no editor e são pulados na reprodução.
- Dados tipados no core/src/personalizadas.rs, UI no
  gui/src/personalizadas.rs, gui/src/app.rs e menu_contexto.rs.
  Persistência .fsdz **v9** no arquivo Arrow data/personalizadas.arrow;
  leitura de arquivos antigos mantém os roteiros vazios, sem inventar dados.
  Não há JSON no contêiner. Limites: 50 roteiros e 1.000 entradas por roteiro.
- Testes em core/src/secoes.rs, core/src/personalizadas.rs e io/tests/fsdz.rs
  cobrem mover grupos, IDs, desfazer, ordenação/ocultamento, ida e volta
  de arquivo. Validação visual no Ubuntu ainda pendente. Arrasto de
  cabeçalho não foi implementado; a reordenação é por botões subir/descer.

## Manipulação de imagens — seção 6.2 (FTS-0417–0445)

- Toda em Rust. Ajustes não destrutivos em core/src/imagem.rs,
  copiados ao quadro e gui/src/desenho.rs, utilizados no renderizador Iced
  e na exportação PDF. Persistência .fsdz **v8** com colunas Arrow
  visual_imagem (parâmetros separados por vírgula, sem JSON) e
  texto_alternativo. Compatível com leitura de versões anteriores.
- **Interface compacta da faixa Formato da Imagem (08/10/2026):**
  TODOS os comandos principais da seção 6.2 agora são acessíveis
  **na própria faixa**, sem precisar abrir o antigo painel modal.
  Recorte como figura e enquadrar estão empilhados; as setas de
  mover foto saíram da faixa (arraste e roda continuam no palco).
  O corte por bordas tem seletor e ajuste +/-; o grupo Fundo contém
  Remover/Restaurar, cor/conta-gotas, técnica logo abaixo e um botão
  **+ Ajustes** que expande tolerância, suavidade, borda e pena,
  mantendo refino e marcas do watershed.
- Opacidade é um **campo percentual livre (0–100, Enter ou ✓)**, sem
  presets. Contorno reúne **amostra de cor + espessura no mesmo grupo**,
  sem divisor. Os grupos Cor e Efeitos usam seletores compactos de
  parâmetros e controles -/+, filtro artístico, sombra e espelhamento.
  Arquivo tem Substituir, menus Reduzir/Compactar e ALT expandível com
  campo de texto. A faixa de imagem é um pouco mais alta que as demais
  e tem **rolagem horizontal** em janelas estreitas.
- Estado de UI em gui/src/app.rs (seletores, expandir, rascunhos);
  layout em gui/src/faixa_abas.rs; mensagens em gui/src/faixa.rs.
  O novo desenho não altera estruturas de arquivo ou algoritmos
  do motor. O antigo painel `imagem_painel.rs` foi apagado em 30/11/2026
  (no pelicano nada o abria).
- Compactação efetiva só ao clicar: JPEG 60/85 para foto opaca e PNG
  para foto com alfa; redução 1280/800 px por Lanczos3. Ambas modificam
  a imagem incorporada, são reversíveis por Ctrl+Z, preservando
  original durante todos os outros ajustes.
- Sombra é camada raster com blur/deslocamento, atrás da foto na
  interface e no PDF. Reflexo projetado abaixo da foto e halo externo
  são camadas temporárias com alfa, renderizadas em Iced/PDF.
  Perspectiva é uma transformação trapezoidal 2D, não câmera 3D.
  Cor transparente exata (modo 5) apaga pixels do RGB escolhido;
  também existe o modo por tolerância. Remoção de fundo possui cinco
  técnicas locais mas não segmentação semântica por IA.
  Texto alternativo não produz PDF acessível com tags estruturadas.
- Testes: core/src/imagem.rs; gui/src/imagem_processamento.rs e
  imagem_arquivo.rs; io/tests/fsdz.rs. Comparação visual no Ubuntu
  ainda pendente.

## Bordas de tabela (08/10/2026; FTS-0467)

- Inserir → Bordas da tabela ajusta a espessura de todas as células da
  tabela selecionada em passos de 0,5 pt (0–50 pt). Zero oculta as bordas.
- `dados::primitivas_tabela` usa `Elemento::espessura`, compartilhada pelo
  desenho Iced e pela exportação PDF. A cor vazia continua usando o cinza
  padrão das tabelas existentes. Sem mudança no formato `.fsdz`.
- Testes cobrem primitivas, desfazer/refazer e persistência da formatação.
  Validação visual no desktop ainda pendente.

## Configuração do slide (2.3; 08/10/2026)

- Design → Configurar slide…: largura/altura em pontos (36–7200), retrato ou
  paisagem, modos Esticar, Ajustar e Maximizar. Ajustar mantém proporções e
  centraliza; Maximizar preenche a área e pode cortar conteúdo. Os modos
  proporcionais também escalam fonte e espessura. Colar slides considera
  as dimensões personalizadas da origem.
- Fundo sólido, imagem local esticada à área, gradiente horizontal de duas
  cores, textura pontilhada e padrão xadrez vetoriais. Opacidade 0–100%.
  Aplicar a todos copia toda a aparência. Ocultar mestre/layout filtra as
  formas `Papel::Fundo` apenas no desenho, sem apagá-las.
- Painel guarda rascunhos; aplicar tamanho e aplicar fundo são transações
  independentes de desfazer. Cancelar/fechar não aplica os campos pendentes.
- `.fsdz` formato **9** acrescenta dimensões em `apresentacao.arrow` e
  configuração do fundo em `slides.arrow`. Imagens continuam em `assets/`;
  memória compartilhada evita copiar seus bytes a cada passo do histórico.
  Leitura de versões anteriores usa dimensões e fundo padrão.
- Testes cobrem ajuste, validação, ocultação, aplicar a todos, persistência,
  compatibilidade de colunas antigas, PDF e comandos da interface. Inspeção
  visual do painel e dos fundos ainda pendente. O Clippy do motor mantém os
  erros anteriores em dados.rs, svgpath.rs e modelos.rs.

## Fila

3. **Ferramentas da Página inicial** (pedido de 07/10/2026) — **feito e testado**:
   Ativadas as 10 ferramentas que estavam cinzas com `breve(...)` na faixa de opções:
   - **Fonte:** `tachado` (strikethrough no motor, salvo no `.fsdz` e desenhado no canvas), `limpar` (reverte formatação para o estilo padrão da caixa).
   - **Parágrafo:** `lista_marcadores` (alterna marcadores `• ` no motor), `lista_numerada` (alterna numeração ordenada `1. `, `2. ` etc. no motor), `entrelinha` (1.0, 1.15, 1.5, 2.0 com espaçamento proporcional no `quadro.rs`), `colunas_texto` (1 e 2 colunas distribuídas no motor), `direcao_texto` (rotação em passos de 90°), `alinhar_justificado` (`Alinhamento::Justificado` com distribuição visual no canvas e no motor, salvo no `.fsdz` e suportado no `.odp`).
   - **Edição:** (no pelicano, desde 30/11/2026: Início → Localizar/Substituir ou Ctrl+F/Ctrl+H na caixa Pesquisar da barra de título) `localizar` e `substituir`; motor de busca 100% Rust puro em `featherslide-core/src/busca.rs` (diferenciação de maiúsculas, palavra inteira com limites Unicode, navegação próximo/anterior com seleção e troca de slide no motor, substituição unitária e substituir tudo com registro atômico no histórico de desfazer).
4. Medida real do texto — **feita em 05/11/2026** com as tabelas AFM (ver "Brainstorm de 05/11/2026"); falta a fonte exata da tela para famílias fora da Liberation.
5. Texto rico por trecho (negrito numa palavra), listas complexas, tabela, gráfico do FeatherSheet.
   **Dados de gráfico/tabela (decisão do usuário, 07/10):** editam-se no FeatherSheet (fórmula
   só lá); sem o FeatherSheet instalado, uma grade embutida só com valores fixos, sem fórmula.
   Detalhes em `docs/ARQUITETURA.md` ("Editar os dados de gráfico e tabela").
6. Exportar PDF e `.pptx`; transições e animações; modo do apresentador.
7. Histórico `.git` dentro do `.fsdz` (o FeatherDocs já tem); ícones da suíte revistos.

## Interface nativa em Iced (`crates/featherslide-gui`) — estado de 07/10/2026

**Ícones da interface:** as 109 funções de `gui/src/icones.rs` usam agora os SVGs
Tabler Icons 3.49.0 já embutidos no core, em vez dos desenhos manuais. A galeria
e os botões compartilham a biblioteca; traço 2 e viewBox 24×24 originais,
cores adaptadas ao tema. Origem: https://github.com/tabler/tabler-icons (MIT,
© Paweł Kuna). Crédito no README e em Configurações → Sobre; licença em
`dados/TABLER-LICENSE.txt` do `feather-shapes` (exposta como `featherslide_core::icones::LICENCA_TABLER`). Símbolos inseríveis no texto e a marca “F”
do aplicativo continuam sendo conteúdo textual e identidade do produto.

- **Janelas** (`iced::daemon`): principal + Monitor (F12), Ajuda (F1), Configurações, Dados do gráfico e
  Painel de animação, cada uma uma janela do sistema (`Janela` em `app.rs`).
- **Tabela e gráfico de verdade**: `Tipo::Tabela`/`Tipo::Grafico`, dados em texto compacto em
  `Elemento::dados` (`core/src/dados.rs`, que também calcula o desenho em *primitivas* — retângulos,
  setores, linhas, textos — que a interface só pinta). Coluna `dados` no `.fsdz` formato **4**.
- **Design/Transições/Animações**: `core/src/temas.rs` (8 temas, `Apresentacao::tema`), `Slide::transicao`,
  `Elemento::animacao`, `core/src/efeitos.rs` (comandos + `passos_de_animacao`); colunas novas no `.fsdz` 4.
  A reprodução (tempo, transição entre slides, passos por clique) é de `gui/src/apresentacao.rs`.
- **Abas da faixa**: Início em `faixa.rs`; Inserir/Design/Transições/Animações/Apresentação/Exibir em
  `faixa_abas.rs`. Menu de contexto (botão direito) em `menu_contexto.rs`. Tema claro/escuro e cor de
  destaque em `tema.rs` (`definir_tema`); preferências e atalhos regraváveis em `configuracao.rs`.
- **Formas do fundo do layout** (`Papel::Fundo`, vindas do mestre do `.pptx`) não se selecionam:
  `fundo_liberar` (Design → "Editar formas do fundo") as solta; `selecao_para_fundo` faz o inverso.
- **Seções (pastas de slides)**: `Slide::secao` (não vazio = o slide abre uma seção), `core/src/secoes.rs`
  (`secoes`, `secao_adicionar/renomear/remover`, `secoes_remover_todas`), coluna `secao` no `.fsdz` 4. Recolher/expandir é só da
  interface (`secoes_recolhidas` em `app.rs`); painel em `gui/src/miniaturas.rs` (cabeçalho em canvas, renomear no próprio painel).
  Slide oculto aparece apagado com um olho riscado. Miniaturas usam `canvas::Cache` + `quadro_em_cache`; o tique de 1 s só liga com
  salvamento automático ou Monitor aberto (antes reconstruía a tela inteira todo segundo).
- **Seleção múltipla e gatilho (07/10)**: Ctrl/Shift+clique marca vários slides (`slides_sel`; excluir/duplicar/ocultar agem em todos).
  Arrastar uma miniatura: mostra a prévia flutuante do slide sendo arrastado junto ao cursor; sobre outra miniatura reordena;
  sobre o slide solta a **visão do slide** salva (miniatura PNG real do slide de destino via `tiny-skia`, com contorno e sombra suave,
  sem botão textual "Ir para o slide X"; atualiza as visões automaticamente ao salvar a apresentação) com gatilho (`Elemento::destino`,
  coluna `destino` do `.fsdz`, `Sessao::gatilho_inserir`) que na apresentação leva ao slide (`Acao::Ir`). Toda ação vai às Métricas
  (`[ação] Palco::Clicou`…, `[quadro] montar a tela`, `[abrir] …`). `[profile.dev]` otimizado no gui: o build sem otimização era a causa dos 266 ms ao abrir.
- **Zoom**: com zoom > 100 %, roda do mouse rola a tela (Shift = lado) e botão do meio arrasta (`pan` em `app.rs`, limitado em `palco.rs`).
- **Ideia adiada (07/10)**: extrair texto de imagem com `ocrs` (Rust puro, modelos ~10 MB, só sob pedido); fórmulas ficam de fora (modelos pesados).
- **Falta/Próximo**: Monitor de CPU "estranho" (usuário reclamou) — falta gráfico de CPU e conferir a leitura; testar tudo visualmente
  (não há captura de tela no ambiente); commitar (nada foi commitado); importar seções/tabelas do `.pptx` (transições: feito em 23/11/2026).
- **Link e Comentário (07/10)**: `Elemento::link` (só `http`/`https`/`mailto`, validado em `core/src/links.rs`; `exemplo.com` vira `https://`) e `Slide::comentarios` (autor, texto, resolvido). Colunas `link` e `comentarios` no `.fsdz` sem subir a versão (arquivo antigo lê como vazio). Na apresentação, clicar no elemento com link abre com `xdg-open` (só por clique); gatilho de slide tem prioridade. Caixas em `gui/src/revisao.rs` (Inserir → Link / Comentário). Testes no core, no io e no app. Falta: link em trecho de texto (hoje é do elemento), importar link/comentário do `.pptx`, MCP.

## Ajustes da interface nativa — 07/10/2026 (Codex)

- Parágrafo: alinhamento vertical (topo/meio/base) na terceira linha; ícones Tabler
  sem moldura (`layout-align-*`) também no Organizar. Recompilar release para vê-los.
- Formas: 14 opções adicionais (losango, pentágono, hexágono, octógono, trapézio,
  paralelogramo, estrela, cruz, setas esquerda/dupla/cima/baixo, chevron e documento).
  Geometria comum em `core/src/formas.rs`, usada pela galeria, palco, PDF e PNG do MCP.
  Códigos de tipo novos no fim de `Tipo::TODOS`, sem mudar os anteriores; ida e volta `.fsdz` testada.
- Mouse sobre Transições/Animações: prévia imediata no palco, uma vez por entrada.
  Passar o mouse não muda documento, efeito escolhido, seleção nem histórico. Sair
  do botão deixa o efeito terminar; clique aplica e reproduz novamente. O fundo
  externo é a mesa do editor, com o mesmo zoom/pan; preto só na tela cheia. `gui/src/previa.rs` reaproveita o renderizador da apresentação.
- Redimensionar seleção múltipla: um fator comum para tamanho, posição relativa,
  fonte e traço; um único Ctrl+Z. Shift ao arrastar mantém proporção de objeto único,
  inclusive girado; Ctrl continua sendo modificador de seleção.
- Ícones: aba contextual “Formato do Ícone” e menu do botão direito. Cor, espessura,
  tamanho proporcional, rotação e trocar desenho sem perder formatação/posição.
- Equações: texto Unicode com busca de fontes alternativas habilitada no palco e
  menu. Não há parser LaTeX nem editor de equações estruturadas; falta validar o
  exemplo concreto dos caracteres que o usuário relatou como não reconhecidos.

## Salvamento — continuação (Codex)

- FTS-0011: Salvar cópia em Configurações → Salvamento e Ctrl+Alt+S (regravável).
  Grava .fsdz e preserva o documento original, nome, caminho e alterações pendentes.
- FTS-0012: automático usa tempo real após a última alteração, com intervalo configurável.
  Sem caminho, mantém rascunho exclusivo em `~/.config/featherslide/rascunhos/`
  (respeita XDG_CONFIG_HOME; pasta temporária como fallback). O caminho aparece na
  barra de status; pode ser aberto normalmente. Rascunho não limpa o estado sujo.
  Recuperação ao iniciar agora está disponível em Arquivos (FTS-0013/0014).
- Testes: cópia preserva original; automático cobre intervalo, documento nomeado,
  rascunho sem nome, desativação e falha de gravação.

## Operações básicas 1.1 — concluídas (Codex)

- Botão **Arquivos** no Início e no editor: abrir somente leitura, em branco,
  salvar/cópia, fechar/todas, duplicar, renomear, excluir, reverter, importar slides,
  pesquisar no local e gerenciar favoritos.
- Várias apresentações ficam abertas com sessões e desfazer independentes;
  barra de documentos para alternar, inclusive salvamento automático de sessões
  em segundo plano. Abrir/criar não descarta a anterior.
- Rascunhos periódicos a cada 30 s, mesmo sem automático ligado, e antes de
  fechar/reverter. São oferecidos em Recuperação ao iniciar; abrem como cópia
  editável sem sobrescrever o original. Confirmar fechamento conserva rascunhos.
  A lista mostra os 6 mais recentes (botão Mostrar todos); recuperar continua
  gravando no mesmo rascunho (não duplica) e Descartar apaga um ou todos, com
  confirmação. `FEATHERSLIDE_CAPTURAR_TELA=arquivos` captura esse painel.
- Histórico de versões salva o conteúdo anterior em `.<arquivo>.versoes/`
  ao lado do .fsdz antes da substituição atômica. O painel abre versões como cópias;
  renomear leva o histórico junto. Git dentro do .fsdz continua sendo outro item.
- Excluir pede confirmação no app e mantém uma cópia recuperável. Renomear
  preserva a extensão do arquivo e recusa destino existente.
- `featherslide caminho1.fsdz "caminho com espaços.pptx"` abre múltiplas sessões;
  arrastar arquivos para a janela passa pelo mesmo fluxo.
- Importar slides aceita .fsdz/.pptx/.odp com remapeamento de IDs, grupos e
  gatilhos e incorporação de fontes; segue as limitações dos importadores.
- Itens Cancelados do inventário (imagem online, biblioteca e álbum de fotos)
  permanecem fora da implementação.
- Testes automatizados em diretórios temporários; gravação das preferências
  reais fica desativada no binário de testes. Validação visual do painel pendente.
- Clippy: erros preexistentes de comprimento de função no motor, registrados
  em VERIFICACAO-FUNCIONALIDADES.md.

## Conferir a tela sem o usuário (14/10/2026)

`FEATHERSLIDE_CAPTURAR=/caminho/tela.png ./target/release/featherslide` abre o app,
insere e seleciona uma caixa de texto, fotografa a janela principal (1280×800) e fecha.
`FEATHERSLIDE_CAPTURAR_MENU=caixa|espacamento|tracos` abre também um menu da Fonte.
A primeira foto às vezes sai antes do menu aparecer: repetir. Usar antes de devolver
mudança visual ao usuário.
- **Desfazer leve (22/12/2026)**: `edicao::Passos` guarda cada passo com os slides em `Arc`, e o slide igual ao do passo vizinho é o
  mesmo `Arc` (o par segue pelo `id`). Em 200 slides com 12 caixas cada, 200 edições gastavam 356 MB e agora gastam 5 MB; o teto de 200
  passos mora no `push`. `Retrato` continua sendo a apresentação inteira: só a pilha é compactada. `medir_tempos` (em `app.rs`,
  `cargo test --release medir_tempos -- --ignored --nocapture`) repete a medição; os 25 modelos da tela inicial montam em 2 ms.
