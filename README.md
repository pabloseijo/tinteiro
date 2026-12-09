<p align="center">
  <img src="website/static/img/logo.svg" alt="Tinteiro logo" width="88" height="88" />
</p>

<h1 align="center">Tinteiro</h1>

<p align="center">
  <strong>A fast, local-first LaTeX studio for the desktop.</strong><br />
  Open a folder, write in Source or Visual mode, preview your PDF in milliseconds, and collaborate with end-to-end encryption — no account, no cloud lock-in, no compile-time limits.
</p>

<p align="center">
  <a href="https://github.com/pabloseijo/tinteiro/releases/latest">
    <img src="https://img.shields.io/github/v/release/pabloseijo/tinteiro?color=1e66f5&label=release" alt="Latest release" />
  </a>
  <a href="https://github.com/pabloseijo/tinteiro/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/pabloseijo/tinteiro/ci.yml?branch=main&label=CI" alt="CI status" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-40a02b" alt="MIT License" />
  </a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-5c5f77" alt="Platforms: Windows, macOS, Linux" />
</p>

<p align="center">
  <a href="https://github.com/pabloseijo/tinteiro/releases/latest">Download</a> ·
  <a href="https://pabloseijo.github.io/tinteiro/">User Guide</a> ·
  <a href="https://pabloseijo.github.io/tinteiro/templates/">Templates</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

---

## Highlights

- **Fast local compilation** — Ships with **Tectonic** bundled out of the box (with a warm compile daemon), includes **FastTeX** (an embedded Rust instant-preview engine), and supports `latexmk` (`pdfLaTeX`, `XeLaTeX`, `LuaLaTeX`). Includes clickable compiler logs and bidirectional SyncTeX.
- **Source & Visual editing** — Switch seamlessly between raw LaTeX and a clean Visual mode with live KaTeX math rendering. Includes an Overleaf-style formatting toolbar, visual `booktabs` table builder, searchable LaTeX symbol picker, clipboard image paste into `figures/`, smart `\cite`/`\ref` autocompletion, spellchecking, outline, and project-wide search.
- **Built-in PDF reader** — Crisp high-DPI rendering with single-page or two-page spread view, in-PDF text search, SyncTeX forward/inverse jump, side-by-side PDF comparison, and dark-mode page dimming.
- **Reference Library** — Manage BibTeX entries per project or globally, import citations directly from a **DOI**, and sync with **Zotero**.
- **End-to-end encrypted Collaboration & Cloud Vault** — Invite co-authors via `tinteiro://` deep links for live CRDT multi-user editing, cursors, and inline comments, or back up projects to an encrypted Cloud Vault. All cryptography runs locally in Rust; the relay (`tinteiro-sync`) never sees plaintext.
- **12 MIT-licensed templates** — Academic articles, IEEE papers, CVs, theses, Beamer slides, lab reports, posters, and more — with visual previews and one-click **Open in Tinteiro**.
- **Local-first & zero telemetry** — Your `.tex` files stay as plain folders on disk with automatic recovery journaling, local version history snapshots, offline documentation Q&A, and optional on-demand update checks.
- **Polished native UX** — Catppuccin Latte (light) and Mocha (dark) themes meeting WCAG AA contrast, available in **English**, **Spanish**, and **Galician**.

## Download & Install

Pre-built installers are published on [GitHub Releases](https://github.com/pabloseijo/tinteiro/releases/latest) with Tectonic bundled:

| Platform | Installers | Notes |
| --- | --- | --- |
| **Windows (x64)** | `-setup.exe`, `.msi` | Unsigned binaries may trigger a SmartScreen prompt; verify against `SHA256SUMS.txt`. |
| **macOS (Apple Silicon)** | `.dmg` | Install with the command below. The build is not notarized, so a `.dmg` downloaded in a browser is blocked until you choose **Open Anyway** in System Settings → Privacy & Security. |
| **Linux (x64)** | `.deb`, `.AppImage` | Requires standard WebKitGTK runtime on desktop distributions. |

On macOS, paste this into Terminal. It downloads the latest release, checks it against `SHA256SUMS.txt`, installs it in Applications and opens it:

```bash
curl -fsSL https://raw.githubusercontent.com/pabloseijo/tinteiro/main/install.sh | bash
```

Run the same command to update.

> **Note:** On the very first Tectonic compile, Tectonic downloads the required TeX Live packages into your local cache; subsequent builds work completely offline.

Always verify downloaded installers against the release's `SHA256SUMS.txt`.

## Keyboard Shortcuts

| Action | Windows / Linux | macOS |
| --- | --- | --- |
| Save open files and recompile | `Ctrl+S` | `⌘S` |
| Recompile | `Ctrl+Enter` | `⌘Enter` |
| Command palette | `Ctrl+Shift+P` | `⇧⌘P` |
| Quick open file | `Ctrl+P` | `⌘P` |
| Go to section | `Ctrl+Shift+O` | `⇧⌘O` |
| Toggle Focus Mode (hide sidebar) | `Ctrl+\` | `⌘\` |
| Next / Previous compiler error | `F8` / `Shift+F8` | `F8` / `⇧F8` |
| Editor font size (+ / - / reset) | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | `⌘=` / `⌘-` / `⌘0` |
| Bold / Italic / Monospace | `Ctrl+B` / `Ctrl+I` / `Ctrl+E` | `⌘B` / `⌘I` / `⌘E` |
| Toggle LaTeX comment (`%`) | `Ctrl+/` | `⌘/` |
| Paste clipboard image into `figures/` | `Ctrl+V` | `⌘V` |
| Find in current file | `Ctrl+F` | `⌘F` |
| Go to line | `Ctrl+G` | `⌘G` |
| Go to label / included file | `Ctrl+Click` | `⌘Click` |
| Wrap in LaTeX environment | `Ctrl+Shift+E` | `⇧⌘E` |
| Jump to matching `\begin` / `\end` | `Ctrl+M` | `⌘M` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` | `⌘Z` / `⇧⌘Z` |

## Self-Hosting `tinteiro-sync`

Live collaboration and Cloud Vault work with any `tinteiro-sync` relay (the server only stores and relays opaque ciphertext). Run your own instance with Docker:

```sh
docker build -t tinteiro-sync -f crates/tinteiro-sync/Dockerfile .
docker run -d --name tinteiro-sync -p 8787:8787 -v tinteiro-sync-data:/data tinteiro-sync
```

Point Tinteiro to your relay URL in the **Share** or **Cloud Vault** dialog.

## Local Data

Your source files always live in your own project folder. Tinteiro stores its project index, recovery journal, version snapshots, and build cache in standard platform directories:

| Platform | App data (projects, journal, history) | Build cache |
| --- | --- | --- |
| **Windows** | `%APPDATA%\org.tinteiro.app` | `%LOCALAPPDATA%\org.tinteiro.app\builds` |
| **macOS** | `~/Library/Application Support/org.tinteiro.app` | `~/Library/Caches/org.tinteiro.app/builds` |
| **Linux** | `$XDG_CONFIG_HOME/org.tinteiro.app` and `$XDG_DATA_HOME/org.tinteiro.app` | `$XDG_CACHE_HOME/org.tinteiro.app/builds` |

## Architecture

Tinteiro is a native desktop application built with **Tauri 2**, a **Rust** core workspace (`tinteiro-core`, `tinteiro-fasttex`, `tinteiro-sync`, `src-tauri`), **Svelte 5** + strict **TypeScript**, **CodeMirror 6**, and **pdf.js**. The WebView Content Security Policy has no outbound network access (`connect-src ipc:`); all file I/O, TeX compilation, and end-to-end encryption run in Rust.

## Building from Source

### Requirements

- [Rust](https://rustup.rs) (stable) and **Node.js 22+**
- Platform [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) (on Windows: Microsoft C++ Build Tools, WebView2, and `stable-x86_64-pc-windows-msvc`; on macOS: Xcode Command Line Tools; on Linux: `libwebkit2gtk-4.1-dev` and standard build tools).

### Commands

```sh
git clone https://github.com/pabloseijo/tinteiro.git
cd tinteiro
git config core.hooksPath .githooks
npm install

npm run tauri dev      # launch the desktop app with hot reload
npm run check:all      # format, lint, typecheck, tests, contrast, Rust checks & bindings
npm run bundle         # fetch and verify Tectonic, then build platform installers
```

## License

Licensed under the [MIT License](LICENSE). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for bundled third-party licenses.
