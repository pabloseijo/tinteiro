---
title: "Proxectos e ficheiros"
---

## Escoller o ficheiro principal

Abre un cartafol desde a lista de proxectos. A árbore amosa as fontes, as imaxes e a bibliografía. Se hai varios documentos TeX, usa o menú contextual do que contén `\documentclass` para marcalo como principal.

## Organizar as fontes

Usa a árbore para crear, renomear, mover ou enviar ficheiros ao lixo do sistema. Usa rutas relativas ao proxecto. Se moves un ficheiro, revisa as ordes `\input{...}` ou `\includegraphics{...}` que apuntaban á localización anterior.

## Navegar polo esquema do documento

Tinteiro amosa o **Esquema do documento** baixo a árbore de ficheiros. Escolle un título para abrir o seu ficheiro na liña correspondente. O esquema parte do ficheiro principal, segue as rutas literais de `\input` e `\include` na orde en que aparecen e actualízase ao editar, mesmo antes de gardar. As inclusións que se calculan mediante macros de LaTeX resólvense durante a compilación e quedan fóra do esquema. Se un ficheiro se inclúe varias veces, o esquema amósao na primeira aparición.

## Etiquetar e exportar unha versión anterior

Abre **Historial**, escolle unha instantánea ou un commit de Git e preme **Exportar esta versión como ZIP**. Importa o ZIP como proxecto independente para abrir os ficheiros desa versión. O ZIP aplica as mesmas exclusións ca unha exportación normal, e as instantáneas locais omiten os ficheiros de máis de 5 MiB.

Usa **Engadir etiqueta á versión** para marcar unha revisión que queiras atopar de novo. Podes engadir varias etiquetas a unha revisión e quitalas desde a versión seleccionada. As etiquetas gárdanse no historial local do proxecto.

## Recuperar un ficheiro borrado

Escolle unha versión que conteña o ficheiro e selecciona **Copia de traballo** no menú de comparación. Preme **Recuperar** ao carón do ficheiro. Tinteiro volve crear os cartafoles que falten e conserva calquera ficheiro que xa exista nesa ruta.
