---
title: "Tu primer proyecto"
---

## Instalar

En Windows y Linux, descarga el instalador de tu sistema en [GitHub Releases](https://github.com/pabloseijo/tinteiro/releases/latest).

En un Mac con chip Apple, abre Terminal y pega esta orden. Instala la última versión en Aplicaciones y la abre. Vuelve a ejecutarla para actualizar.

```bash
curl -fsSL https://raw.githubusercontent.com/pabloseijo/tinteiro/main/install.sh | bash
```

Si descargas el `.dmg` con el navegador, macOS bloquea la primera apertura porque Apple no ha notarizado la app. Elige **Abrir igualmente** en Ajustes del Sistema → Privacidad y seguridad.

## Abrir una carpeta

1. Crea una carpeta y guarda el ejemplo de abajo como `main.tex`.
2. En Tinteiro, elige **Abrir carpeta** y selecciona esa carpeta.
3. Elige `main.tex` en el árbol. Pulsa **Recompilar** y acepta la descarga inicial si aparece.
4. Edita el texto y pulsa **Ctrl+S** (Windows o Linux) o **⌘S** (macOS) para guardar y recompilar.

```latex
\documentclass{article}
\begin{document}
Hello from Tinteiro!
\end{document}
```
