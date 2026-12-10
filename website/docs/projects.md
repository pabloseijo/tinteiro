---
title: "Projects and files"
---

## Choose the main file

Open a folder from the project list. Its tree displays source files, images and bibliography files. If there are several TeX documents, use the context menu on the one that contains `\documentclass` to set the main file.

## Organise sources

Use the tree to create, rename, move or send files to the system trash. Keep image and input paths relative to the project. After moving a file, check any `\input{...}` or `\includegraphics{...}` that referred to its old location.

## Navigate the document outline

Tinteiro shows **Document outline** below the file tree. Select a heading to open its source file at that line. The outline starts from the main file and follows literal `\input` and `\include` paths in source order. It updates as you edit, including before you save. Includes computed by LaTeX macros are resolved by the compiler and are outside the static outline. If a file is included more than once, the outline lists it at its first occurrence.

## Label and export an earlier version

Open **History**, select a saved snapshot or Git commit and choose **Export this version as ZIP**. Import the ZIP as a separate project to reopen the archived sources. The archive follows the same exclusions as a regular project ZIP, and local snapshots omit files larger than 5 MiB.

Use **Add a version label** to mark a revision you want to find again. You can apply several labels to a revision and remove any of them from the selected version. Labels stay with the local project history.

## Recover a deleted file

Select a version that contains the file, then choose **Working copy** in the comparison menu. Click **Recover** next to the file. Tinteiro recreates missing parent folders and keeps any file already present at that path.

## Restore a local project

Select a snapshot or Git commit and choose **Restore project**. Tinteiro saves the affected files in a recovery point before it replaces, adds or removes files. **Undo project restore** works after you reopen the project and checks for any edits made to those files since the restore.

Hidden files and project metadata are preserved. In Git mode the action uses the selected commit and files tracked by the index. Other untracked files and the Git branch and index stay in place. Local snapshots cover regular files up to 5 MiB. For shared projects or versions with incompatible paths or links, use the historical ZIP to recover the sources in a separate folder.
