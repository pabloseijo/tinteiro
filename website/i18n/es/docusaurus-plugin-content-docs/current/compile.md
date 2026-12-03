---
title: "Compilar y leer el registro"
---

## Recompilar

Usa **Recompilar** o **Ctrl+Intro** (**⌘Intro** en macOS). Tinteiro guarda los archivos abiertos antes de iniciar Tectonic. Usa el botón de parada para cancelar una compilación en curso.

## Errores de compilación {#compiler-errors}

1. Abre el registro o selecciona el indicador de errores junto al PDF.
2. Empieza por el primer error. Pulsa uno con ubicación de origen para ir a la línea correspondiente. El editor también marca esas líneas en el margen.
3. Revisa la orden o el entorno que indica el error. Por ejemplo, si falta el cierre de una tabla, añade el `\end{table}` correspondiente.
4. Recompila. Si el error persiste, busca en el registro completo el primer archivo o paquete que falte.

## Avisos

Revisa los avisos sobre referencias sin resolver, sustituciones de fuentes y líneas que rebasan el margen. Una compilación con avisos puede generar un PDF.
