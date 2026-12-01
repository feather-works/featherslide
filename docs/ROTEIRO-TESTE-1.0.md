# Roteiro de teste da 1.0.0 (à mão, ~45 min)

Abra o app com `cargo run --release --manifest-path crates/featherslide/Cargo.toml` (ou o `.deb` de teste).
Em cada item: faça o que está em **Faça** e confira o **Esperado**. Anote o número do que falhar.

## Tabelas
1. **Faça:** Inserir → Tabela 4 × 4. Dois cliques numa célula, Shift+clique em outra duas à direita e uma abaixo. Inserir → Mesclar.
   **Esperado:** vira uma célula só; o texto das células junta. Ctrl+Z desfaz.
2. **Faça:** na mesclada, Inserir → Dividir. **Esperado:** volta às células separadas.
3. **Faça:** arraste a linha entre duas colunas e entre duas linhas. **Esperado:** muda a largura/altura; o cursor vira seta dupla.

## Gráficos
4. **Faça:** Inserir → Gráfico → Colunas empilhadas, 100 %, Dispersão e Radar (um de cada). **Esperado:** cada um desenha certo; dois cliques abre os dados e mudar um número muda o desenho.

## Texto
5. **Faça:** num texto com três tópicos, Início → Parágrafo → botão de entrelinha → recuo deslocado e espaço entre parágrafos. **Esperado:** o texto da 2ª linha de cada tópico alinha depois do "•".
6. **Faça:** cole um texto bem comprido no título. **Esperado:** a letra encolhe até caber.
7. **Faça:** Ctrl+F, procure uma palavra; Ctrl+H, troque tudo. **Esperado:** acha e troca em todos os slides; Ctrl+Z volta.

## Slide mestre
8. **Faça:** Exibir → Slide mestre, ponha um retângulo e um texto "Rodapé", clique "Fechar o mestre". **Esperado:** aparecem atrás de todos os slides.
9. **Faça:** F5. **Esperado:** os slides com o mestre atrás (não só o mestre).

## Vídeo e áudio
10. **Faça:** Inserir → Vídeo (um .mp4) e Áudio (um .mp3). Salve, feche, abra de novo. **Esperado:** os cartões ▶ e ♪ com o nome; F5 e clique no cartão abre o reprodutor do sistema.

## Apresentação
11. **Faça:** num slide, Transições → Persianas, Quadriculado, Dissolver, Forma (um por slide) e F5. **Esperado:** cada um anima sem piscar nem deixar pedaço.
12. **Faça:** num texto com três tópicos, Animações → Esmaecer + **Por parágrafo**. F5 e clique três vezes. **Esperado:** um tópico por clique.
13. **Faça:** Animações → Giro, Aumentar, Piscar em formas. F5. **Esperado:** a forma já está na tela e o efeito acontece no clique.

## Imprimir
14. **Faça:** Ctrl+P → Salvar como PDF → Folheto 3. **Esperado:** PDF A4 com 3 slides e linhas para anotar ao lado.
15. **Faça:** marque dois slides no painel (Ctrl+clique), Ctrl+P → Slides selecionados → Salvar PDF. **Esperado:** só os dois.

## PowerPoint e LibreOffice
16. **Faça:** salve tudo acima, exporte `.pptx` (botão na barra de cima) e abra no LibreOffice (e no PowerPoint, se tiver). **Esperado:** tabela mesclada, gráficos, transições e animações de entrada aparecem.
17. **Faça:** abra esse `.pptx` de volta no FeatherSlide. **Esperado:** gráficos como gráficos (editáveis), animações nos tópicos.
18. **Faça:** abra um `.pptx` seu de verdade (de aula ou trabalho). **Esperado:** abre sem travar; anote o que ficou diferente do PowerPoint.

## Geral
19. **Faça:** janela em 1280 px de largura, passe por todas as abas da faixa. **Esperado:** nada cortado (Inserir e Design rolam para o lado).
20. **Faça:** Configurações → Idioma → English, depois Español. **Esperado:** nada em português nas telas principais.
