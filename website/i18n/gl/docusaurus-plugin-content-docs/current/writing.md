---
title: "Escribir en LaTeX"
---

## Por que LaTeX?

Escribe o documento en texto plano con ordes que describan a súa estrutura. Un motor TeX aplica a clase do documento e xera un PDF. Ordes como `\section{Método}` e `\emph{importante}` conservan o significado se cambias a maquetación.

## Figuras, táboas e símbolos

Engade `\usepackage{graphicx}` antes de `\begin{document}`. Se a imaxe está en `figures/sample.png`, usa `\includegraphics[width=.6\linewidth]{figures/sample.png}`. Engade un pé que explique que debe extraer o lector da figura.

Para unha táboa sinxela, proba o exemplo de abaixo. Nun parágrafo, escribe `$\alpha + \beta$` para obter letras gregas en modo matemático.

```latex
\begin{tabular}{lc}
\hline
Sample & Count \\
\hline
A & 12 \\
B & 18 \\
\hline
\end{tabular}
```

Nas versións de desenvolvemento posteriores á 0.1.0, **Inserir**, na barra do editor dun ficheiro LaTeX, escríbeos por ti no cursor:

- **Táboa** engade un contorno `table` cun `tabular` de dúas columnas, un pé e unha etiqueta.
- **Figura** amosa as imaxes e os PDF do proxecto e engade un contorno `figure` co que escollas. Se o ficheiro ten un preámbulo sen `graphicx`, engade `\usepackage{graphicx}`.
- **Símbolo** engade unha orde como `\alpha` ou `\leq`, dentro de `$…$` agás que o cursor xa estea en modo matemático.

O texto seleccionado pasa a ser o pé. Os contornos van en liñas propias e o resto do ficheiro queda como estaba. Preme **Tab** para pasar do pé á etiqueta e ás celas da táboa.

## Moverse polo código

- **Ctrl+F** busca e substitúe no ficheiro aberto, e **Ctrl+Alt+G** vai a unha liña.
- **Ctrl+Shift+[** prega a sección ou o contorno do cursor, e **Ctrl+Shift+]** despregao.
- O **esquema do documento**, baixo a árbore de ficheiros, abre o ficheiro dun título na súa liña; consulta [Proxectos](projects.md).
- Os erros de compilación márcanse xunto á súa liña. Preme un erro no rexistro para abrilo; consulta [Compilar](compile.md#compiler-errors).
- Para ir do código ao PDF e volver, consulta [Vista previa do PDF](pdf.md).

En macOS, usa **⌘** en vez de **Ctrl**; para pregar, **⌘⌥[** e **⌘⌥]**.

## Completar ordes e referencias do proxecto

As compilacións de desenvolvemento posteriores á 0.1.0 suxiren ordes LaTeX ao escribir. Preme **Ctrl+Espazo** para abrir as suxestións, usa as frechas para escoller unha e **Intro** para inserila. Dentro de `\ref{…}`, `\cref{…}`, `\eqref{…}` e `\label{…}` suxírense etiquetas do proxecto. `\cite{…}` ofrece chaves dos ficheiros `.bib`, co autor e o ano xunto a cada chave e o título na suxestión escollida. `\includegraphics{…}` suxire imaxes e PDF. `\input{…}` e `\include{…}` suxiren rutas de ficheiros fonte.

## Buscar e substituír en todo o proxecto

Abre **Buscar no proxecto** na barra lateral ou preme **Ctrl+Maiús+F** (**⌘+Maiús+F** en macOS). A busca usa os ficheiros de texto editables gardados. Escolle un resultado para abrir o ficheiro na liña indicada. Podes distinguir maiúsculas, buscar palabras enteiras ou activar as expresións regulares.

Activa **Substituír**, introduce o texto novo e escolle **Vista previa**. Con expresións regulares, `$1` insire o primeiro grupo capturado. Por exemplo, `Nota (\d+)` con `Apunte $1` cambia `Nota 12` por `Apunte 12`. Revisa os cambios e preme **Substituír todo**. Garda primeiro as edicións pendentes dos ficheiros afectados. Se un ficheiro cambiou no disco despois da vista previa, repite a busca.

**Desfacer a última substitución** restaura todos os ficheiros da operación mentres o proxecto siga aberto. Se un deles cambiou despois da substitución, detense antes de escribir.

## Corrección ortográfica

Abre **Ortografía** na barra do editor de LaTeX e escolle galego, español ou inglés. Os instaladores inclúen os tres dicionarios, que funcionan sen conexión. Para usar outro dicionario nun idioma, preme **Importar dicionario** e selecciona un ficheiro Hunspell `.aff` en UTF-8 co seu `.dic` no mesmo cartafol; substitúe o incluído. Cada proxecto lembra o idioma escollido.

Pasa o punteiro por unha palabra subliñada para ver suxestións ou engadila a `.tinteiro/dictionary.txt`. Esa lista pertence ao proxecto. O corrector omite as ordes LaTeX, as fórmulas, as claves de cita, as etiquetas, os comentarios e o texto literal.

Os dicionarios incluídos son os de [Proxecto Trasno para galego](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/gl/README), [RLA-ES para español](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/es/LICENSE.md) e [SCOWL para inglés](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/en/README_en_US.txt).
