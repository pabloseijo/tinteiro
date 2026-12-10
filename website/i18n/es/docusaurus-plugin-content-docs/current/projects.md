---
title: "Proyectos y archivos"
---

## Elegir el archivo principal

Abre una carpeta desde la lista de proyectos. Su árbol muestra las fuentes, las imágenes y la bibliografía. Si hay varios documentos TeX, usa el menú contextual del que contiene `\documentclass` para marcarlo como principal.

## Organizar las fuentes

Usa el árbol para crear, renombrar, mover o enviar archivos a la papelera del sistema. Usa rutas relativas al proyecto. Si mueves un archivo, revisa las órdenes `\input{...}` o `\includegraphics{...}` que apuntaban a su ubicación anterior.

## Navegar por el esquema del documento

Tinteiro muestra el **Esquema del documento** bajo el árbol de archivos. Selecciona un título para abrir su archivo en la línea correspondiente. El esquema parte del archivo principal, sigue las rutas literales de `\input` y `\include` en el orden en que aparecen y se actualiza al editar, incluso antes de guardar. Las inclusiones que se calculan mediante macros de LaTeX se resuelven durante la compilación y quedan fuera del esquema. Si un archivo se incluye varias veces, el esquema lo muestra en la primera aparición.

## Etiquetar y exportar una versión anterior

Abre **Historial**, selecciona una instantánea o un commit de Git y pulsa **Exportar esta versión como ZIP**. Importa el ZIP como proyecto independiente para abrir los archivos de esa versión. El ZIP aplica las mismas exclusiones que una exportación normal, y las instantáneas locales omiten los archivos de más de 5 MiB.

Usa **Añadir etiqueta a la versión** para marcar una revisión que quieras recuperar más adelante. Puedes añadir varias etiquetas a una revisión y quitarlas desde la versión seleccionada. Las etiquetas se guardan en el historial local del proyecto.

## Recuperar un archivo borrado

Selecciona una versión que contenga el archivo y elige **Copia de trabajo** en el menú de comparación. Pulsa **Recuperar** junto al archivo. Tinteiro vuelve a crear las carpetas que falten y conserva cualquier archivo que ya exista en esa ruta.

## Restaurar un proyecto local

Selecciona una instantánea o un commit de Git y elige **Restaurar proyecto**. Tinteiro guarda los archivos afectados en un punto de recuperación antes de reemplazarlos, añadirlos o retirarlos. **Deshacer restauración** sigue disponible al volver a abrir el proyecto y comprueba si esos archivos han cambiado desde la restauración.

Los archivos ocultos y los metadatos del proyecto se conservan. Con Git, la operación actúa sobre los archivos del commit seleccionado y los que sigue el índice. Los demás archivos sin seguimiento, la rama y el índice se conservan. Las instantáneas locales abarcan archivos regulares de hasta 5 MiB. Para proyectos compartidos o versiones con rutas o enlaces incompatibles, usa el ZIP histórico para recuperar los archivos en otra carpeta.
