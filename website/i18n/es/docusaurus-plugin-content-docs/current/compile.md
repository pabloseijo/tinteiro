---
title: "Compilar y leer el registro"
---

## Recompilar

Usa **Recompilar** o **Ctrl+Intro** (**⌘Intro** en macOS). Tinteiro guarda los archivos abiertos antes de iniciar el motor seleccionado. Usa el botón de parada para cancelar una compilación en curso. El último PDF compilado sigue visible si una compilación falla o se cancela.

## Ajustes de compilación

Abre el botón de ajustes junto a **Recompilar**. Cada proyecto recuerda sus ajustes. Tectonic es el motor predeterminado. Para usar pdfLaTeX, XeLaTeX o LuaLaTeX, instala una distribución de TeX con `latexmk` y añádela al `PATH`. Tinteiro ejecuta `latexmk` sin scripts de configuración del proyecto ni ejecución de comandos de terminal desde el documento.

- **Borrador** comprueba el documento y muestra los diagnósticos mientras conserva el PDF actual.
- **Parar en el primer error** termina la compilación al detectar el primer error. Desactívalo para recopilar más diagnósticos en la misma compilación.
- **Recompilar automáticamente tras una pausa** espera a que dejes de editar. Con el autoguardado desactivado, guarda primero las ediciones pendientes.
- **Recompilar desde cero** descarta los archivos temporales de compilación. El último PDF sigue disponible mientras se ejecuta la nueva compilación.

## Errores de compilación {#compiler-errors}

1. Abre el registro o selecciona el indicador de errores junto al PDF.
2. Empieza por el primer error. Pulsa uno con ubicación de origen para ir a la línea correspondiente. El editor también marca esas líneas en el margen.
3. Revisa la orden o el entorno que indica el error. Por ejemplo, si falta el cierre de una tabla, añade el `\end{table}` correspondiente.
4. Recompila. Si el error persiste, busca en el registro completo el primer archivo o paquete que falte.

## Avisos

Revisa los avisos sobre referencias sin resolver, sustituciones de fuentes y líneas que rebasan el margen. Una compilación con avisos puede generar un PDF.

## Archivos de compilación

Las revistas y arXiv suelen pedir el archivo `.bbl`. Después de una compilación correcta, **Menú → Exportar archivos de compilación (.zip)** guarda el PDF con sus `.aux`, `.bbl`, registro y SyncTeX.
