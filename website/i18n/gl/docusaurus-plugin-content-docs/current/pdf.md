---
title: "Previsualizar e navegar polo PDF"
---

## Moverse pola vista previa

Usa o selector de páxina para saltar a outra páxina. Axusta o zoom na barra do PDF. Ao recompilar, a vista recupera a páxina, o zoom e a posición cando é posible.

## Saltar entre o PDF e o código

SyncTeX está dispoñible nas compilacións de desenvolvemento posteriores á 0.1.0. Compila o proxecto, coloca o cursor nun parágrafo e usa a frecha cara ao PDF no separador ou **Ctrl+Alt+J** (**⌘⌥J** en macOS). Tinteiro resalta a zona correspondente co zoom actual.

Fai dobre clic nun parágrafo do PDF para abrir o seu ficheiro de orixe, aínda que estea nun capítulo incluído. A frecha inversa usa o centro da vista. As posicións corresponden á última compilación correcta. Recompila despois de editar ou mover liñas.

## Preparar un PDF accesible

Usa títulos de sección, pés e textos de ligazón descritivos. Explica as figuras importantes no texto e dálle a cada imaxe un texto alternativo breve coa clave `alt`:

```latex
\includegraphics[width=.6\linewidth, alt={Gráfico de barras: as vendas duplicáronse de 2024 a 2025}]{figures/sales.png}
```

Se a túa entrega require un PDF etiquetado, engade esta liña antes de `\documentclass` e compila con LuaLaTeX mediante latexmk, con TeX Live 2025 ou posterior:

```latex
\DocumentMetadata{lang=gl, pdfstandard=ua-2, tagging=on}
```

O motor Tectonic incluído usa un LaTeX anterior que non recoñece `\DocumentMetadata`, así que se detén nesa liña. Non todos os paquetes e clases de documento admiten aínda o etiquetado. Verifica as etiquetas e a orde de lectura do PDF exportado cun validador de accesibilidade. A vista de Tinteiro amosa o resultado, pero non comproba a súa accesibilidade.
