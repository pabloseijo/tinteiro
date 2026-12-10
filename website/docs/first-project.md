---
title: "Your first project"
---

## Install

On Windows and Linux, download the installer for your system from [GitHub Releases](https://github.com/pabloseijo/tinteiro/releases/latest).

On a Mac with Apple Silicon, open Terminal and paste this command. It installs the latest version in Applications and opens it. Run it again to update.

```bash
curl -fsSL https://raw.githubusercontent.com/pabloseijo/tinteiro/main/install.sh | bash
```

If you download the `.dmg` in a browser instead, macOS blocks the first launch because the app is not notarized by Apple. Choose **Open Anyway** in System Settings → Privacy & Security.

## Open a folder

1. Create a folder and save the example below as `main.tex`.
2. In Tinteiro, choose **Open folder** and select that folder.
3. Select `main.tex` in the tree. Choose **Recompile** and confirm the first-use download if prompted.
4. Edit the text and press **Ctrl+S** (Windows or Linux) or **⌘S** (macOS) to save and compile again.

```latex
\documentclass{article}
\begin{document}
Hello from Tinteiro!
\end{document}
```
