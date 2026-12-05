---
title: "Notas de versión"
---

## 0.3.0

Esta versión incorpora herramientas locales para el ciclo de vida y la revisión de proyectos. Un panel de **Historial** sigue los commits en proyectos Git o instantáneas locales en `.tinteiro/history/`, muestra diferencias, restaura archivos de forma segura y compara revisiones en texto o en PDF lado a lado. **Nuevo proyecto** crea proyectos a partir de plantillas MIT integradas (en blanco, artículo, informe, Beamer, estilo CVPR) o plantillas locales propias. Los proyectos se pueden exportar en `.zip` o PDF e importar desde archivos `.zip`. Los **Comentarios** locales se anclan al texto en `.tinteiro/comments.json` sin modificar los archivos `.tex`. La **Paleta de comandos** (`Ctrl/Cmd+Shift+P`) ejecuta acciones y permite cambiar atajos con detección de conflictos, y **Buscar proyectos** explora una carpeta local para añadir proyectos LaTeX en bloque.

Consulta [Tinteiro 0.3.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.3.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.2.0

Esta versión se centra en escribir. El editor completa órdenes, etiquetas, citas y rutas de archivo, y busca y reemplaza en todo el proyecto. Un esquema del documento sigue los archivos incluidos, y SyncTeX salta entre el código y el PDF en los dos sentidos. La corrección ortográfica funciona sin conexión en inglés, español y gallego, con una lista de palabras propia de cada proyecto. El menú muestra el recuento de palabras, total y por sección. Al pasar sobre `\includegraphics` se ve la figura, e **Insertar** añade tablas, figuras y símbolos. La compilación puede lanzarse al guardar o al dejar de escribir, y puede usar latexmk con una distribución TeX instalada.

Consulta [Tinteiro 0.2.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.2.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.1.0

La primera versión reúne el árbol de archivos local, el editor LaTeX, la compilación con Tectonic y el registro con errores seleccionables, y una vista PDF que conserva la posición entre compilaciones correctas. Los instaladores para Windows x64 incluyen Tectonic. Windows puede mostrar un aviso de SmartScreen porque los instaladores carecen de firma.

Consulta [Tinteiro 0.1.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.1.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.
