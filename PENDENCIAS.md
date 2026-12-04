# Pendências — FeatherSlide

Lista do loop de desenvolvimento (`../LOOP-FEATHER.md`). O histórico longo fica em `CLAUDE.md`.

## Abertas

- **Fluxograma no slide:** acrescentar um passo refaz o layout inteiro (um passo arrastado sozinho volta ao
  lugar; o desenho todo arrastado fica onde foi posto). Sem "+" para voltar a um passo anterior (laço). Mover o desenho todo: seleção por
  área.
- **Caminhos no `.pptx`:** saem como `a:custGeom` (conferido no LibreOffice), não como conector nativo
  (`p:cxnSp` com `stCxn`/`endCxn`): no PowerPoint a seta não acompanha a forma arrastada. Regra
  par/ímpar (furos de SVG) não existe no `.pptx`.
- **Comentários no `.pptx`:** gravados no formato antigo (`p:cm`), sem data nem "resolvido". O `.odp` lê autor e
  texto (`officeooo:annotation`), sem data.
- **Loop / ChatGPT:** funciona servindo a captura por `python3 -I -m http.server --bind 127.0.0.1` e abrindo
  `http://127.0.0.1:PORTA/tela.png` no Chrome (screenshot → `upload_image`). A imagem chega pequena (aba de 463 px).
