---
title: "O teu primeiro proxecto"
---

## Instalar

En Windows e Linux, descarga o instalador do teu sistema en [GitHub Releases](https://github.com/pabloseijo/tinteiro/releases/latest).

Nun Mac con chip Apple, abre Terminal e pega esta orde. Instala a última versión en Aplicacións e ábrea. Volve executala para actualizar.

```bash
curl -fsSL https://raw.githubusercontent.com/pabloseijo/tinteiro/main/install.sh | bash
```

Se descargas o `.dmg` co navegador, macOS bloquea a primeira apertura porque Apple non notarizou a app. Escolle **Abrir igualmente** en Axustes do Sistema → Privacidade e seguranza.

## Abrir un cartafol

1. Crea un cartafol e garda o exemplo de abaixo como `main.tex`.
2. En Tinteiro, escolle **Abrir cartafol** e selecciona ese cartafol.
3. Escolle `main.tex` na árbore. Preme **Recompilar** e acepta a descarga inicial se aparece.
4. Edita o texto e preme **Ctrl+S** (Windows ou Linux) ou **⌘S** (macOS) para gardar e recompilar.

```latex
\documentclass{article}
\begin{document}
Hello from Tinteiro!
\end{document}
```
