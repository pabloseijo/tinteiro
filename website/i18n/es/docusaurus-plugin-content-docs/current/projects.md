---
title: "Proyectos y archivos"
---

## Elegir el archivo principal

Abre una carpeta desde la lista de proyectos. Su árbol muestra las fuentes, las imágenes y la bibliografía. Si hay varios documentos TeX, usa el menú contextual del que contiene `\documentclass` para marcarlo como principal.

## Organizar las fuentes

Usa el árbol para crear, renombrar, mover o enviar archivos a la papelera del sistema. Usa rutas relativas al proyecto. Si mueves un archivo, revisa las órdenes `\input{...}` o `\includegraphics{...}` que apuntaban a su ubicación anterior.

## Navegar por el esquema del documento

Las compilaciones de desarrollo posteriores a la 0.1.0 muestran el **Esquema del documento** bajo el árbol de archivos. Selecciona un título para abrir su archivo en la línea correspondiente. El esquema parte del archivo principal, sigue las rutas literales de `\input` y `\include` en el orden en que aparecen y se actualiza al editar, incluso antes de guardar. Las inclusiones que se calculan mediante macros de LaTeX se resuelven durante la compilación y quedan fuera del esquema. Si un archivo se incluye varias veces, el esquema lo muestra en la primera aparición.
