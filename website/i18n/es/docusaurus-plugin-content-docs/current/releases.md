---
title: "Notas de versión"
---

## 0.10.5

Esta versión trae **actualizaciones con un clic**: cuando hay una versión nueva, un botón Instalar la descarga y la instala (hasta la 0.10.4 hace falta una última instalación manual). **Recompilar** con Tectonic conserva el índice y las referencias, la app de macOS ya no aparece como dañada y la primera compilación muestra los paquetes de TeX que va descargando. Al abrir un proyecto se ve su archivo principal y las ventanas pequeñas ya no cortan botones.

Consulta [Tinteiro 0.10.5 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.5) para los instaladores, las sumas de comprobación y las notas.

## 0.10.4

Esta versión añade **Alternar comando binomial** (`\binom` → `\dbinom` → `\tbinom`) y **Envolver o alternar anotación de llave/línea** (`\overbrace` → `\underbrace` → `\overline` → `\underline`), **Eliminar fila actual de la tabla LaTeX** y **Alternar salto `\\` al final de la fila actual de la tabla**, y **Eliminar campos url redundantes en BibTeX cuando existe doi** junto con **Alternar comentarios % en el entorno LaTeX actual**.

Consulta [Tinteiro 0.10.4 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.4) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.10.3

Esta versión añade **Alternar `\limits` / `\nolimits` en operador matemático grande** y **Alternar comando de fracción** (`\frac` → `\dfrac` → `\tfrac` → `\cfrac`), **Vaciar celda actual de la tabla LaTeX** e **Insertar fila vacía debajo en la tabla LaTeX**, y **Normalizar campos `month` de BibTeX a macros estándar** (`jan`..`dec`) junto con **Alternar entorno de lista actual** (`itemize` → `enumerate` → `description`).

Consulta [Tinteiro 0.10.3 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.3) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.10.2

Esta versión añade **Insertar o alternar espacio matemático** (`\,` → `\:` → `\;` → `\quad` → `\qquad` → `\!`) y **Alternar mayúscula/variante de letra griega** (`\delta` ↔ `\Delta`, `\phi` → `\Phi` → `\varphi`), **Alternar `\textbf` en la fila de cabecera de la tabla LaTeX** e **Insertar `\midrule` / `\hline` debajo de la fila actual**, y **Copiar todas las claves `\label` únicas de este archivo** junto con **Alternar `\centering` en la figura/tabla actual**.

Consulta [Tinteiro 0.10.2 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.2) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.10.1

Esta versión añade **Alternar operador de conjuntos/lógica** (`\in` → `\notin` → `\subset`…, `\forall` → `\exists`…) y **Envolver o alternar raíz `\sqrt{…}` → `\sqrt[n]{…}`**, **Mover fila actual de tabla LaTeX hacia arriba / abajo** (respetando las reglas horizontales), y **Envolver o alternar entorno de teorema** (`theorem` → `lemma` → `proposition` → `corollary`…) junto con **Copiar todas las claves de cita únicas de este archivo**.

Consulta [Tinteiro 0.10.1 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.1) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.10.0

Esta versión añade **Convertir o alternar puntos suspensivos** (`...` → `\dots` → `\cdots` → `\ldots` → `\vdots` → `\ddots`) y **Alternar delimitadores de matemática en bloque** (`\[…\]` ↔ `$$…$$`), **Mover columna actual de tabla LaTeX a la izquierda / derecha** (actualizando la especificación `tabular`), e **Insertar o envolver selección en `\begin{cases}`** junto con **Ordenar elementos `\item` de la lista LaTeX actual** (asc / desc, con soporte para ítems multilínea).

Consulta [Tinteiro 0.10.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.9

Esta versión añade **Envolver o alternar acento matemático** (`\hat` → `\tilde` → `\bar` → `\vec`…) e **Insertar o alternar operador grande** (`\sum` → `\prod` → `\int`…), **Copiar tabla LaTeX como Markdown** y **Alternar alineación de la columna actual** (`l` → `c` → `r`), **Alternar posición de figura/tabla** (`[htbp]` → `[t]` → `[b]` → `[p]` → `[H]`) y **Eliminar líneas `\usepackage` duplicadas en el preámbulo**, además de **Proteger siglas en títulos BibTeX** y **Normalizar rangos de páginas en BibTeX** (`10-20` → `10--20`).

Consulta [Tinteiro 0.9.9 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.9) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.8

Esta versión añade **Convertir o alternar relación / flecha matemática** (`<=` → `\le` → `\ge`, `->` → `\to` → `\Rightarrow`) y **Alternar `\displaystyle` en matemática en línea**, **Limpiar campos BibTeX ruidosos** (`abstract`, `file`, `keywords`, `urldate`…) y **Normalizar campos DOI en BibTeX** (quitar `https://doi.org/`), y **Alternar prefijo `\item` en las líneas seleccionadas** junto con **Copiar esquema del documento como lista Markdown**.

Consulta [Tinteiro 0.9.8 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.8) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.7

Esta versión añade **Envolver o alternar fuente matemática** (`\mathbf` → `\mathcal` → `\mathbb` → `\mathfrak`…) y **Convertir `*` en `\cdot` / alternar `\cdot` ↔ `\times`**, **Copiar tabla LaTeX como CSV** y **Convertir tabla `\hline` a `booktabs`**, y **Envolver URL en `\url{…}` / alternar `\url` ↔ `\href`** junto con **Envolver o alternar estilo de texto** (`\emph` → `\textbf` → `\textit` → `\texttt` → `\underline` → `\textsc`).

Consulta [Tinteiro 0.9.7 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.7) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.6

Esta versión añade **Envolver o alternar texto matemático** (`\text` → `\mathrm` → `\operatorname`) y **Añadir barra a funciones matemáticas** (`sin` → `\sin`, `log` → `\log`), **Ordenar filas de tabla LaTeX por la columna actual** (asc / desc) e **Invertir líneas seleccionadas**, e **Insertar espacio inseparable (`~`) antes de `\ref`/`\cite`** junto con **Convertir guiones en rayas tipográficas (`--`/`---`)**.

Consulta [Tinteiro 0.9.6 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.6) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.5

Esta versión añade **Formatear párrafo con una frase por línea** y **Normalizar espacios**, **Alternar variante de `\cite`** (`\cite` → `\citep` → `\citet` → `\parencite` → `\textcite` → `\autocite`) y **Alternar variante de `\ref`** (`\ref` → `\eqref` → `\cref` → `\Cref` → `\autoref` → `\pageref`), **Intercambiar subíndice y superíndice matemático** (`_a^b` ↔ `^b_a`) e **Insertar nota al pie `\footnote{…}`**.

Consulta [Tinteiro 0.9.5 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.5) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.4

Esta versión añade **Alternar entorno de matriz** (`pmatrix` → `bmatrix` → `Bmatrix` → `vmatrix` → `Vmatrix` → `matrix`) y **Alternar delimitadores de matemática en línea** (`$…$` ↔ `\(…\)`), **Convertir acentos Unicode a macros LaTeX** y su inverso **a Unicode**, y navegación **Ir al siguiente / anterior encabezado de sección** con vuelta circular.

Consulta [Tinteiro 0.9.4 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.4) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.3

Esta versión añade **Convertir fracción `a/b` a `\frac{a}{b}`** y **Conversión a MAYÚSCULAS / minúsculas respetando comandos LaTeX**, **Eliminar líneas duplicadas en la selección** y **Colapsar líneas en blanco consecutivas**, y **Desenvolver comando LaTeX envolvente** (`\textbf{foo}` → `foo`, `\textcolor{red}{text}` → `text`).

Consulta [Tinteiro 0.9.3 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.3) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.2

Esta versión añade **Ordenar y deduplicar claves en `\cite{…}`** y **Eliminar entradas BibTeX duplicadas**, **Unir líneas** y **Duplicar línea o selección**, e **Insertar comentario `% TODO` con fecha** junto con navegación **Ir al siguiente TODO / FIXME**.

Consulta [Tinteiro 0.9.2 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.2) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.1

Esta versión añade **Duplicar fila de tabla LaTeX** y **Transponer tabla LaTeX** (intercambiando filas y columnas conservando `booktabs`), **Alternar entorno matemático** (`equation` → `align` → `gather` → `multline` y `\[…\]` → `equation`), **Escapar caracteres especiales LaTeX** y **Ordenar declaraciones `\usepackage` en el preámbulo** (manteniendo `hyperref` y `cleveref` al final).

Consulta [Tinteiro 0.9.1 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.1) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.9.0

Esta versión hito añade **Convertir selección CSV / TSV a tabla LaTeX** (`booktabs` alineada automáticamente con inferencia de columnas numéricas), **Extraer selección a archivo `\input{…}`** (crea el archivo `.tex` y sustituye la selección por `\input{…}`) y **Renombrar `\label{…}` y todas sus referencias** de forma atómica en `\label`, `\ref`, `\eqref`, `\cref`, `\autoref` y `\pageref`.

Consulta [Tinteiro 0.9.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.9

Esta versión añade **Reajustar párrafo (80 columnas)** y **Eliminar comentarios LaTeX (`%`)** (conservando `\%` y bloques `verbatim`/`lstlisting`/`minted`), **Insertar y Eliminar columnas en tablas LaTeX** (`tabular`, `tabularx`, `longtable`, `array`) y **Alternar tamaño de delimitadores LaTeX** (`\left`/`\right`, `\bigl`…`\Biggl`).

Consulta [Tinteiro 0.8.9 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.9) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.8

Esta versión añade **Subir / Bajar nivel de sección LaTeX** y **Convertir líneas en lista / alternar `itemize` ↔ `enumerate`**, **Convertir Markdown a LaTeX** (encabezados, listas, bloques de código, negrita, cursiva y enlaces preservando fórmulas) y **Copiar como texto plano (sin LaTeX)** con aviso de recuento de palabras.

Consulta [Tinteiro 0.8.8 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.8) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.7

Esta versión añade **Formatear y ordenar entradas BibTeX** (campos alineados, ordenados por clave y conservando `@string`/`@preamble`), **Insertar `\label{prefijo:slug}` inteligente** a partir de títulos de sección, leyendas y entornos activos, **Desenvolver entorno LaTeX actual** y un **indicador `Ln X, Col Y` clicable en la barra de estado** para abrir Ir a línea (`Ctrl/Cmd+G`).

Consulta [Tinteiro 0.8.7 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.7) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.6

Esta versión añade **Seleccionar entorno LaTeX actual** (expansión progresiva del cuerpo al bloque completo), **Convertir comillas a formato LaTeX (`` ``…'' ``)** y **Convertir selección a Título (Title Case)** preservando comandos LaTeX, y **Alinear columnas de tabla LaTeX (`&`)** en la Paleta de comandos.

Consulta [Tinteiro 0.8.6 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.6) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.5

Esta versión añade **Alternar asterisco en entorno / sección (`*`)** (`equation` ↔ `equation*`, `\section` ↔ `\section*`), **Cambiar matemática en línea / bloque (`$` ↔ `\[…\]`)** en la Paleta de comandos y **Saltar a `\begin` / `\end` emparejado (`Ctrl/Cmd+M`)** para navegar con rapidez entre entornos LaTeX anidados.

Consulta [Tinteiro 0.8.5 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.5) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.4

Esta versión añade el modal **Envolver en entorno LaTeX** (`Ctrl/Cmd+Shift+E`) con sangría automática y sugerencias de entornos, **zoom suave `Ctrl/Cmd+Rueda` en el visor PDF** junto con las acciones **Acercar/Alejar**, **Rotar 90°**, **Dos páginas** y **Buscar en el PDF** en la Paleta de comandos, y **avisos en vivo de etiquetas `\label` duplicadas** en todo el proyecto.

Consulta [Tinteiro 0.8.4 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.4) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.3

Esta versión añade un **menú contextual en las pestañas del editor** (**Cerrar**, **Cerrar las demás**, **Cerrar todas**, **Copiar ruta relativa**) y cierre con clic central, los comandos **Ordenar líneas seleccionadas**, **Eliminar espacios al final de línea** e **Insertar fecha de hoy (`AAAA-MM-DD`)** en la Paleta de comandos, y **avisos en vivo para etiquetas `\ref` y citas `\cite` sin definir**.

Consulta [Tinteiro 0.8.3 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.3) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.2

Esta versión añade **vista previa flotante y navegación `Ctrl/Cmd+Click`** en referencias `\ref`/`\eqref`/`\cref` e inclusiones `\input`/`\include`, el modal **Ir a línea (`Ctrl/Cmd+G`)**, **más de 85 autocompletados de símbolos y operadores matemáticos LaTeX** con vista previa Unicode, y los comandos **Plegar/Desplegar todas las secciones** en la Paleta de comandos.

Consulta [Tinteiro 0.8.2 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.2) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.1

Esta versión añade **sangría de 2 espacios con `Tab` / `Shift+Tab`** en el editor, **vista previa flotante de citas BibTeX al pasar el ratón** sobre cualquier clave dentro de `\cite`, `\parencite`, `\textcite` y comandos relacionados, las acciones **Ajustar al ancho**, **Ajustar a la página** y **Atenuar página** en la Paleta de comandos, y separación del paquete KaTeX para un arranque más ligero.

Consulta [Tinteiro 0.8.1 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.1) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.8.0

Esta versión añade **Ir a sección** (`Ctrl/Cmd+Shift+O`) para buscar y saltar por todo el esquema LaTeX del proyecto, **autocompletado de entornos y paquetes LaTeX** dentro de `\begin{…}`, `\end{…}` y `\usepackage{…}`, y las acciones **Recompilar desde cero**, **Descargar PDF** y **Exportar proyecto como ZIP** directamente en la Paleta de comandos.

Consulta [Tinteiro 0.8.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.7.4

Esta versión añade un **selector rápido de archivos** con búsqueda difusa (`Ctrl/Cmd+P`) para abrir cualquier archivo del proyecto al instante, **resaltado de llaves/paréntesis emparejados y línea activa** adaptado a Catppuccin Latte y Mocha, y navegación por teclado al **siguiente/anterior error de compilación** (`F8` / `Shift+F8`).

Consulta [Tinteiro 0.7.4 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.4) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.7.3

Esta versión añade **zoom de tamaño de fuente del editor** guardado por proyecto (`Ctrl/Cmd+=`, `Ctrl/Cmd+-`, `Ctrl/Cmd+0` y controles compactos en la barra de estado entre `11px` y `24px`), **rotación de páginas PDF en 90°** desde la barra del visor manteniendo SyncTeX alineado, y un **modo concentración** (`Ctrl/Cmd+\`) que oculta la barra lateral para dedicar el 100 % de la ventana al editor y al PDF.

Consulta [Tinteiro 0.7.3 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.3) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.7.2

Esta versión añade un botón de **Descargar PDF** en un clic directamente en la barra del visor PDF, **vista previa flotante con KaTeX al pasar el ratón** sobre fórmulas matemáticas en modo Código, y un selector **Ajuste de línea** (`Ajuste: Sí / No`) guardado por proyecto en la barra de estado del editor.

Consulta [Tinteiro 0.7.2 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.2) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.7.1

Esta versión añade una **barra de estado inferior en el editor** con línea/columna en vivo, longitud de selección y **conteo de palabras y caracteres adaptado a LaTeX** (ignorando preámbulo, comentarios, citas y comandos mientras contabiliza expresiones matemáticas aparte), **continuación inteligente de listas `\item`** al pulsar `Enter` (y salida limpia en elementos vacíos), y **arrastrar y soltar figuras** (suelta PNG, JPEG, WebP o PDF sobre el editor para guardarlos en `figures/` e insertar un bloque `\begin{figure}` en el punto exacto).

Consulta [Tinteiro 0.7.1 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.1) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.7.0

Esta versión estrena el nuevo **logotipo e iconos de escritorio de Tinteiro** junto con un **pulido visual y de UX completo** en ambos temas Catppuccin Latte y Mocha (barras de desplazamiento finas, diálogos elevados con desenfoque de fondo, botones/pestañas/tablas refinados y sombras de página más nítidas en el visor PDF). También añade **pegado de imágenes desde el portapapeles** (`Ctrl/Cmd+V` guarda PNG/JPEG/WebP en `figures/` e inserta un bloque `\begin{figure}`), **importación rápida DOI → BibTeX** en la Biblioteca de referencias y **vista a doble página** en el visor PDF.

Consulta [Tinteiro 0.7.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.6.2

Esta versión añade **Subir archivos…** en el árbol de archivos del proyecto para importar imágenes y recursos sin sobrescribir, un **selector categorizado y buscable de símbolos LaTeX** con 76 símbolos matemáticos y griegos accesible desde la barra de formato (`Ω`), y un **comprobador de actualizaciones bajo demanda** en Preferencias sin telemetría.

Consulta [Tinteiro 0.6.2 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.6.2) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.6.1

Esta versión añade una **barra de formato rápido** estilo Overleaf y atajos de teclado (`Ctrl/Cmd+B`, `Ctrl/Cmd+I`, `Ctrl/Cmd+E`, `Ctrl/Cmd+/`) en el editor LaTeX, un **constructor visual de tablas** con alineación por columna, soporte `booktabs` y vista previa en directo, y **búsqueda de texto** dentro del visor PDF con contador de coincidencias y navegación entre páginas.

Consulta [Tinteiro 0.6.1 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.6.1) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.6.0

Esta versión mejora el motor **FastTeX** en Rust puro con texto mixto en línea, fracciones apiladas, ecuaciones numeradas, listas anidadas, tablas vectoriales, imágenes JPEG embebidas, resolución de citas BibTeX y diapositivas Beamer. También registra enlaces nativos `tinteiro://` del sistema para abrir enlaces de Compartir, Bóveda en la nube y **Abrir en Tinteiro** directamente en la app, añade miniaturas visuales de página a la galería de plantillas en la app y en `/templates/`, y publica instaladores oficiales para Windows (`.exe`/`.msi`), macOS (`.dmg`) y Linux (`.deb`/`.AppImage`).

Consulta [Tinteiro 0.6.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.6.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.5.1

Esta versión acelera la compilación LaTeX, añade sincronización cifrada entre varios ordenadores sin cuenta, incorpora una galería de plantillas LaTeX y refuerza toda la base de código. Tectonic reutiliza ahora espacios intermedios cálidos y evita pasadas redundantes cuando solo cambia el cuerpo del texto, y un nuevo motor **FastTeX** en Rust puro compila borradores a PDF en milisegundos. **Bóveda en la nube** permite enlazar varios equipos con un enlace cifrado en cliente (sin cuentas ni contraseñas) para que tus proyectos aparezcan en todos tus ordenadores. Una galería de **Plantillas** dentro de la app y en `/templates/` reúne 12 plantillas MIT originales en 6 categorías con buscador, vista previa y creación en un clic, junto con 22 mejoras de seguridad, sincronización y estabilidad.

Consulta [Tinteiro 0.5.1 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.5.1) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.5.0

Esta versión incorpora colaboración cifrada de extremo a extremo que funciona incluso cuando los coautores están desconectados, nombres guardados por proyecto sin cuenta ni correo, un modo visual sin pérdida de código y preguntas sin conexión sobre las guías. **Compartir** crea una sala CRDT cifrada (`yrs` + `XChaCha20-Poly1305`) en un servidor `tinteiro-sync` para que los coautores puedan abrir, editar, comentar y sincronizar en cualquier momento, viendo cursores en vivo cuando coinciden conectados. Al entrar en un proyecto compartido solo se pide un nombre visible guardado localmente para ese proyecto, y los ficheros institucionales `policy.json` permiten preconfigurar aulas y laboratorios. El selector **Código / Visual** renderiza títulos, formato, figuras y matemáticas con `KaTeX` sin modificar ningún byte del `.tex` y revela el código al situar el cursor. **Preguntar a las guías** consulta la documentación incluida sin conexión en inglés, español y gallego citando secciones exactas.

Consulta [Tinteiro 0.5.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.5.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.4.0

Esta versión convierte la lista de proyectos en un espacio de trabajo local completo y añade una biblioteca de referencias compartida. Permite archivar proyectos, organizarlos con etiquetas, ordenar por último cambio o título, seleccionar varios proyectos para acciones en bloque (archivar, etiquetar o exportar en `.zip`), duplicar proyectos y distinguir copias importadas. La **Papelera** separa Proyectos y Referencias con contadores, restaura registros, confirma el borrado definitivo distinguiendo quitar de la lista frente a borrar la carpeta externa en disco, y ofrece una política configurable de retención de 30 días. La **Biblioteca de referencias** importa y exporta BibTeX, desambigua claves duplicadas, se actualiza desde una exportación `.bib` de Zotero e inserta `\cite{}` directamente en el editor manteniendo independientes las bibliografías de cada proyecto. El diálogo unificado de **Preferencias** reúne tema, idioma, autoguardado, motor LaTeX por defecto, retención de papelera y enlaces al portal, y **Nuevo proyecto** amplía el catálogo a siete plantillas MIT con vista previa e importación de carpetas locales.

Consulta [Tinteiro 0.4.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.4.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.3.0

Esta versión incorpora herramientas locales para el ciclo de vida y la revisión de proyectos. Un panel de **Historial** sigue los commits en proyectos Git o instantáneas locales en `.tinteiro/history/`, muestra diferencias, restaura archivos de forma segura y compara revisiones en texto o en PDF lado a lado. **Nuevo proyecto** crea proyectos a partir de plantillas MIT integradas (en blanco, artículo, informe, Beamer, estilo CVPR) o plantillas locales propias. Los proyectos se pueden exportar en `.zip` o PDF e importar desde archivos `.zip`. Los **Comentarios** locales se anclan al texto en `.tinteiro/comments.json` sin modificar los archivos `.tex`. La **Paleta de comandos** (`Ctrl/Cmd+Shift+P`) ejecuta acciones y permite cambiar atajos con detección de conflictos, y **Buscar proyectos** explora una carpeta local para añadir proyectos LaTeX en bloque.

Consulta [Tinteiro 0.3.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.3.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.2.0

Esta versión se centra en escribir. El editor completa órdenes, etiquetas, citas y rutas de archivo, y busca y reemplaza en todo el proyecto. Un esquema del documento sigue los archivos incluidos, y SyncTeX salta entre el código y el PDF en los dos sentidos. La corrección ortográfica funciona sin conexión en inglés, español y gallego, con una lista de palabras propia de cada proyecto. El menú muestra el recuento de palabras, total y por sección. Al pasar sobre `\includegraphics` se ve la figura, e **Insertar** añade tablas, figuras y símbolos. La compilación puede lanzarse al guardar o al dejar de escribir, y puede usar latexmk con una distribución TeX instalada.

Consulta [Tinteiro 0.2.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.2.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.

## 0.1.0

La primera versión reúne el árbol de archivos local, el editor LaTeX, la compilación con Tectonic y el registro con errores seleccionables, y una vista PDF que conserva la posición entre compilaciones correctas. Los instaladores para Windows x64 incluyen Tectonic. Windows puede mostrar un aviso de SmartScreen porque los instaladores carecen de firma.

Consulta [Tinteiro 0.1.0 en GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.1.0) para obtener los instaladores, sus sumas de verificación y las notas de versión.
