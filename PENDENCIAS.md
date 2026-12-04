# Pendências — FeatherSlide

Lista do loop de desenvolvimento (`../LOOP-FEATHER.md`). O histórico longo fica em `CLAUDE.md`.

## Abertas

- **Fluxograma deitado com 6+ passos:** a letra vai a 8 pt, e o palco a 100 % desenha no mínimo de
  leitura (maior que a medida); um rótulo comprido ("Pedir ao fornecedor") raspa na borda da caixa.
  Na apresentação e no PDF cabe. Saída: medir pela largura da caixa e quebrar em duas linhas.
- **Ortografia x idioma da interface:** com a interface em inglês, o corretor (em pt-BR) sublinha em
  vermelho todo texto em inglês do slide (visto no fluxograma de exemplo). Conferir se o idioma do
  corretor deveria seguir o da interface quando o documento não diz o seu.
- **Caminhos no `.pptx`:** saem como `a:custGeom` (conferido no LibreOffice), não como conector nativo
  (`p:cxnSp` com `stCxn`/`endCxn`): no PowerPoint a seta não acompanha a forma arrastada. Regra
  par/ímpar (furos de SVG) não existe no `.pptx`. Ao reabrir, a ponta (`tailEnd`) não volta como `#SETA`.
- **Loop / ChatGPT:** o Chrome não abre `file://` e o `upload_image` só aceita fotos tiradas no
  navegador, então a crítica visual pelo ChatGPT não roda com capturas do app. Precisa de outro caminho
  (ex.: servir a captura por um `python3 -m http.server` local).
