---
title: "Projects and files"
---

## Choose the main file

Open a folder from the project list. Its tree displays source files, images and bibliography files. If there are several TeX documents, use the context menu on the one that contains `\documentclass` to set the main file.

## Organise sources

Use the tree to create, rename, move or send files to the system trash. Keep image and input paths relative to the project. After moving a file, check any `\input{...}` or `\includegraphics{...}` that referred to its old location.

## Navigate the document outline

Development builds after 0.1.0 show **Document outline** below the file tree. Select a heading to open its source file at that line. The outline starts from the main file and follows literal `\input` and `\include` paths in source order. It updates as you edit, including before you save. Includes computed by LaTeX macros are resolved by the compiler and are outside the static outline. If a file is included more than once, the outline lists it at its first occurrence.
