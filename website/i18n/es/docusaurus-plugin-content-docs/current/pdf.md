---
title: "Previsualizar y navegar por el PDF"
---

## Moverse por la vista previa

Usa el selector de página para saltar a otra página. Ajusta el zoom en la barra del PDF. Al recompilar, la vista recupera la página, el zoom y la posición cuando es posible.

## Saltar entre el PDF y el código

SyncTeX está disponible en las compilaciones de desarrollo posteriores a la 0.1.0. Compila el proyecto, sitúa el cursor en un párrafo y usa la flecha hacia el PDF en el separador o **Ctrl+Alt+J** (**⌘⌥J** en macOS). Tinteiro resalta la zona correspondiente con el zoom actual.

Haz doble clic en un párrafo del PDF para abrir su archivo de origen, aunque esté en un capítulo incluido. La flecha inversa usa el centro de la vista. Las posiciones corresponden a la última compilación correcta. Recompila después de editar o mover líneas.

## Preparar un PDF accesible

Usa títulos de sección, pies y textos de enlace descriptivos. Explica las figuras importantes en el texto y da a cada imagen un texto alternativo breve con la clave `alt`:

```latex
\includegraphics[width=.6\linewidth, alt={Gráfico de barras: las ventas se duplicaron de 2024 a 2025}]{figures/sales.png}
```

Si tu entrega requiere un PDF etiquetado, añade esta línea antes de `\documentclass` y compila con LuaLaTeX mediante latexmk, con TeX Live 2025 o posterior:

```latex
\DocumentMetadata{lang=es, pdfstandard=ua-2, tagging=on}
```

El motor Tectonic incluido usa un LaTeX anterior que no reconoce `\DocumentMetadata`, así que se detiene en esa línea. No todos los paquetes y clases de documento admiten todavía el etiquetado. Verifica las etiquetas y el orden de lectura del PDF exportado con un validador de accesibilidad. La vista de Tinteiro muestra el resultado, pero no comprueba su accesibilidad.
