---
title: "Compilar e ler o rexistro"
---

## Recompilar

Usa **Recompilar** ou **Ctrl+Intro** (**⌘Intro** en macOS). Tinteiro garda os ficheiros abertos antes de iniciar o motor seleccionado. Usa o botón de parada para cancelar unha compilación en curso. O último PDF compilado segue visible se unha compilación falla ou se cancela.

## Axustes de compilación

Abre o botón de axustes xunto a **Recompilar**. Cada proxecto lembra os seus axustes. Tectonic é o motor predeterminado. Para usar pdfLaTeX, XeLaTeX ou LuaLaTeX, instala unha distribución de TeX con `latexmk` e engádea ao `PATH`. Tinteiro executa `latexmk` sen scripts de configuración do proxecto nin execución de ordes do terminal desde o documento.

- **Borrador** comproba o documento e amosa os diagnósticos mentres conserva o PDF actual.
- **Parar no primeiro erro** remata a compilación ao detectar o primeiro erro. Desactívao para recoller máis diagnósticos na mesma compilación.
- **Recompilar automaticamente tras unha pausa** agarda a que deixes de editar. Co gardado automático desactivado, garda primeiro as edicións pendentes.
- **Recompilar desde cero** descarta os ficheiros temporais de compilación. O último PDF segue dispoñible mentres se executa a nova compilación.

## Erros de compilación {#compiler-errors}

1. Abre o rexistro ou selecciona o indicador de erros xunto ao PDF.
2. Comeza polo primeiro erro. Preme nun que inclúa a localización de orixe para ir á liña correspondente. O editor tamén marca esas liñas na marxe.
3. Revisa a orde ou a contorna que indica o erro. Por exemplo, se falta o peche dunha táboa, engade o `\end{table}` correspondente.
4. Recompila. Se o erro persiste, busca no rexistro completo o primeiro ficheiro ou paquete que falte.

## Avisos

Revisa os avisos sobre referencias sen resolver, substitucións de fontes e liñas que pasan da marxe. Unha compilación con avisos pode xerar un PDF.

## Ficheiros de compilación

As revistas e arXiv adoitan pedir o ficheiro `.bbl`. Despois dunha compilación correcta, **Menú → Exportar ficheiros de compilación (.zip)** garda o PDF cos seus `.aux`, `.bbl`, rexistro e SyncTeX.
