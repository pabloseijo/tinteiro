<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/hero-dark.svg" />
    <img src="website/static/img/readme/hero-light.svg" alt="Tinteiro: a fast, local-first LaTeX studio for the desktop" width="900" />
  </picture>
</p>

<h1 align="center">Tinteiro</h1>

<p align="center">
  <img src="website/static/img/logo.svg" alt="Tinteiro logo" width="72" height="72" /><br />
  <strong>A fast, local-first LaTeX studio for the desktop.</strong><br />
  Open a folder, write in Source or Visual mode, preview your PDF in milliseconds, and collaborate with end-to-end encryption — no account, no cloud lock-in, no compile-time limits.
</p>

<p align="center">
  <a href="https://github.com/pabloseijo/tinteiro/releases/latest"><img src="https://img.shields.io/github/v/release/pabloseijo/tinteiro?color=1e66f5&label=release" alt="Latest release" /></a>
  <a href="https://github.com/pabloseijo/tinteiro/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/pabloseijo/tinteiro/ci.yml?branch=main&label=CI" alt="CI status" /></a>
  <a href="https://github.com/pabloseijo/tinteiro/releases"><img src="https://img.shields.io/github/downloads/pabloseijo/tinteiro/total?color=8839ef&label=downloads" alt="Total downloads" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-40a02b" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-5c5f77" alt="Platforms: Windows, macOS, Linux" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust-stable-dea584?logo=rust&logoColor=black" alt="Rust" />
  <img src="https://img.shields.io/badge/Svelte-5-ff3e00?logo=svelte&logoColor=white" alt="Svelte 5" />
  <img src="https://img.shields.io/badge/TypeScript-strict-3178c6?logo=typescript&logoColor=white" alt="TypeScript strict" />
  <img src="https://img.shields.io/badge/CodeMirror-6-d30707" alt="CodeMirror 6" />
  <img src="https://img.shields.io/badge/Conventional%20Commits-1.0.0-fe5196?logo=conventionalcommits&logoColor=white" alt="Conventional Commits" />
  <img src="https://img.shields.io/badge/PRs-welcome-brightgreen" alt="PRs welcome" />
  <img src="https://img.shields.io/badge/telemetry-none-success" alt="Zero telemetry" />
</p>

<p align="center">
  <a href="https://github.com/pabloseijo/tinteiro/releases/latest">Download</a> ·
  <a href="https://pabloseijo.github.io/tinteiro/">User Guide</a> ·
  <a href="https://pabloseijo.github.io/tinteiro/templates/">Templates</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/pabloseijo/tinteiro/issues">Issues</a>
</p>

<p align="center">
  <img src="website/static/img/readme/tinteiro-demo.gif" alt="Animated demo: write LaTeX, compile, jump with SyncTeX and share with end-to-end encryption" width="800" />
  <br />
  <sub>Write, compile, jump with SyncTeX and share with end-to-end encryption. Rendered with <a href="https://www.manim.community/">Manim</a> using the app palette (<a href="website/static/img/readme/tinteiro-demo.mp4">MP4 version</a>, source in <a href="scripts/readme-demo/tinteiro_demo.py">scripts/readme-demo</a>).</sub>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/features-dark.svg" />
    <img src="website/static/img/readme/features-light.svg" alt="Feature overview: instant compile, source and visual editing, PDF reader, reference library, encrypted collaboration, templates, local-first storage and a polished interface" width="900" />
  </picture>
</p>

---

## Table of contents

- [Why Tinteiro](#why-tinteiro)
- [Highlights](#highlights)
- [Features in depth](#features-in-depth)
  - [Compilation](#compilation)
  - [Editing](#editing)
  - [Editor productivity actions](#editor-productivity-actions)
  - [PDF reader](#pdf-reader)
  - [Reference library and BibTeX tools](#reference-library-and-bibtex-tools)
  - [Collaboration and Cloud Vault](#collaboration-and-cloud-vault)
  - [Templates](#templates)
  - [Projects, history and recovery](#projects-history-and-recovery)
  - [Appearance, accessibility and languages](#appearance-accessibility-and-languages)
- [Download and install](#download-and-install)
- [Quick start](#quick-start)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Privacy and security](#privacy-and-security)
- [Self-hosting `tinteiro-sync`](#self-hosting-tinteiro-sync)
- [Local data](#local-data)
- [Architecture](#architecture)
- [Tech stack](#tech-stack)
- [Repository layout](#repository-layout)
- [Building from source](#building-from-source)
- [Testing and quality gates](#testing-and-quality-gates)
- [Releases](#releases)
- [Contributing](#contributing)
- [FAQ and troubleshooting](#faq-and-troubleshooting)
- [Documentation](#documentation)
- [Acknowledgements](#acknowledgements)
- [License](#license)

## Why Tinteiro

Most LaTeX tooling forces a trade-off: a powerful but dated local setup, or a polished web editor that puts your files, your compile time and your privacy in someone else's hands. Tinteiro aims for both: a modern editing experience with the guarantees of plain files on your own disk.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/comparison-matrix-dark.svg" />
    <img src="website/static/img/readme/comparison-matrix-light.svg" alt="Capability matrix comparing Tinteiro with Overleaf, TeXstudio, VS Code with LaTeX Workshop and TeXworks" width="900" />
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/capability-score-dark.svg" />
    <img src="website/static/img/readme/capability-score-light.svg" alt="Capabilities covered out of twelve: Tinteiro 12, TeXstudio 8, TeXworks 8, VS Code with LaTeX Workshop 6, Overleaf 5" width="900" />
  </picture>
</p>

> **About this comparison.** It is a qualitative capability matrix, not a benchmark. It reflects each project's public documentation at the time of writing and the rows were chosen around Tinteiro's goals (local files, privacy, no limits), so it favors them by design. Overleaf is a hosted service with a different model, and each tool excels at things not listed here. If anything is out of date or unfair, please [open an issue](https://github.com/pabloseijo/tinteiro/issues). The charts are generated by [`scripts/build-readme-charts.mjs`](scripts/build-readme-charts.mjs).

## Highlights

- **Fast local compilation** — Ships with **Tectonic** bundled out of the box (with a warm compile daemon), includes **FastTeX** (an embedded Rust instant-preview engine), and supports `latexmk` (`pdfLaTeX`, `XeLaTeX`, `LuaLaTeX`). Includes clickable compiler logs and bidirectional SyncTeX.
- **Source & Visual editing** — Switch seamlessly between raw LaTeX and a clean Visual mode with live KaTeX math rendering. Includes an Overleaf-style formatting toolbar, visual `booktabs` table builder, searchable LaTeX symbol picker, clipboard image paste into `figures/`, smart `\cite`/`\ref` autocompletion, spellchecking, outline, and project-wide search.
- **Built-in PDF reader** — Crisp high-DPI rendering with single-page or two-page spread view, in-PDF text search, SyncTeX forward/inverse jump, side-by-side PDF comparison, and dark-mode page dimming.
- **Reference Library** — Manage BibTeX entries per project or globally, import citations directly from a **DOI**, and sync with **Zotero**.
- **End-to-end encrypted Collaboration & Cloud Vault** — Invite co-authors via `tinteiro://` deep links for live CRDT multi-user editing, cursors, and inline comments, or back up projects to an encrypted Cloud Vault. All cryptography runs locally in Rust; the relay (`tinteiro-sync`) never sees plaintext.
- **12 MIT-licensed templates** — Academic articles, IEEE papers, CVs, theses, Beamer slides, lab reports, posters, and more — with visual previews and one-click **Open in Tinteiro**.
- **Local-first & zero telemetry** — Your `.tex` files stay as plain folders on disk with automatic recovery journaling, local version history snapshots, offline documentation Q&A, and one-click updates.
- **Polished native UX** — Catppuccin Latte (light) and Mocha (dark) themes meeting WCAG AA contrast, available in **English**, **Spanish**, and **Galician**.
- **A large command palette** — Dozens of LaTeX-aware editing, table, math, BibTeX and document actions, all reachable with `Ctrl+Shift+P` / `⇧⌘P`.

## Features in depth

### Compilation

- **Bundled Tectonic** with a warm compile daemon: no TeX Live installation needed to get started. On the very first compile, Tectonic downloads the TeX packages it needs into a local cache; afterwards builds work offline.
- **FastTeX**, an embedded Rust instant-preview engine (`tinteiro-fasttex`), for near-immediate feedback while you type.
- **`latexmk` support** for `pdfLaTeX`, `XeLaTeX` and `LuaLaTeX` when you want a full TeX Live toolchain.
- **Clickable compiler logs** that jump to the offending line, plus **Next / Previous error** navigation (`F8` / `Shift+F8`).
- **Bidirectional SyncTeX**: jump from source to the PDF and from the PDF back to the source.
- One compile process per run, killed together with its whole process tree on cancel. Builds go to a cache directory, never into your source folder.

### Editing

- **Source mode** built on CodeMirror 6 with LaTeX highlighting, bracket matching and code folding.
- **Visual mode** with live KaTeX math rendering for a cleaner reading and writing experience, switchable at any time without changing your files.
- **Formatting toolbar** (bold, italic, monospace, lists, headings, sections, environments) in the style of popular web editors.
- **Visual `booktabs` table builder**, LaTeX table alignment, and a searchable **symbol picker**.
- **Image paste**: paste a clipboard image straight into `figures/` and get a ready-to-use `\includegraphics`.
- **Smart autocompletion** for `\cite`, `\ref`, `\label`, file paths and commands, driven by a live project index.
- **Reference diagnostics** for duplicate labels and unresolved `\ref`s, hover previews for citations, math and figures.
- **Spellchecking** with bundled dictionaries, document **outline**, **go to section**, **go to label / included file** (`Ctrl+Click`), and **project-wide search**.
- **Focus mode** to hide the sidebar and write without distractions.

### Editor productivity actions

The command palette exposes a growing set of small, predictable, undoable text actions. A non-exhaustive selection:

| Area | Examples |
| --- | --- |
| **Math** | Cycle inline/display delimiters, `\left…\right` sizes, matrix and `cases` environments, math accents, big operators and `\limits`, set/logic operators, relations and arrows, dots, math spacing, Greek letter case/variants, fraction and binomial commands, `\sqrt`, braces and line annotations, `\displaystyle`, sub/superscript swap, `\text`/`\mathrm` wrapping |
| **Text** | Cycle text style, quotes and dashes, title case, non-breaking spaces, accents ↔ Unicode, reflow paragraph, one sentence per line, escape LaTeX specials, strip comments, sort and deduplicate lines, trim whitespace |
| **Structure** | Shift section level, wrap/unwrap/cycle environments (lists, theorems, floats), toggle `\item` prefixes, sort list items, toggle comments on an entire environment, jump to matching `\begin`/`\end`, jump to next TODO |
| **Floats** | Cycle placement (`[htbp]` → `[t]` → `[b]` → `[p]` → `[H]`), toggle `\centering`, smart labels, copy all unique labels |
| **Tables** | Insert/delete/move/align columns and rows, clear cell, insert empty row, toggle header `\textbf`, toggle row break, insert `\midrule`, sort by column, transpose, CSV import/export, copy as Markdown, upgrade `\hline` to `booktabs` |
| **Preamble** | Sort `\usepackage` lines, remove duplicates |
| **Bibliography** | Format and sort BibTeX, deduplicate entries, strip noisy fields, normalize DOI, pages and months, protect title acronyms, remove redundant `url` fields, copy unique citation keys |
| **Export** | Copy plain text, copy outline as Markdown, copy table as CSV or Markdown, Markdown → LaTeX |

### PDF reader

- High-DPI rendering through pdf.js in a web worker, so large documents never block typing.
- Single-page or two-page spread view, zoom, and in-PDF text search.
- SyncTeX forward and inverse jump.
- Side-by-side comparison of two PDFs.
- Dark-mode page dimming that follows the app theme.

### Reference library and BibTeX tools

- Manage BibTeX entries per project or in a **global library**.
- **Import from a DOI** with a single paste.
- **Zotero sync** for researchers who already keep their references there.
- Sorting, deduplication and cleanup of noisy exported fields (abstracts, file paths, tracking URLs).

### Collaboration and Cloud Vault

- **Live multi-user editing** powered by a CRDT, with remote cursors and inline comments.
- **Invite by link** using `tinteiro://` deep links.
- **Cloud Vault**: encrypted backups of your projects to a relay you choose.
- **End-to-end encryption**: keys never leave your devices, and the relay only stores and forwards opaque ciphertext. See [Privacy and security](#privacy-and-security) and [Self-hosting](#self-hosting-tinteiro-sync).

### Templates

Twelve MIT-licensed starting points, browsable with previews on the [templates page](https://pabloseijo.github.io/tinteiro/templates/) and openable in one click:

- Article
- Conference paper (IEEE style)
- Preprint / arXiv paper
- Thesis / TFG / TFM
- Technical report
- Beamer presentation
- Academic poster
- Academic CV / résumé
- Assignment / lab report
- …and more

### Projects, history and recovery

- A project is just a folder: nothing is imported, locked or converted.
- **Recovery journal** protects unsaved edits after crashes or power loss.
- **Local version history** snapshots let you review and restore earlier states.
- **Atomic writes** (temporary file, then rename) so a failed save never corrupts a file.
- **Offline documentation Q&A** answers questions from the bundled guide without network access.

### Appearance, accessibility and languages

- **Catppuccin Latte** (light) and **Catppuccin Mocha** (dark), with every token pair checked against **WCAG AA** contrast in CI.
- Interface available in **English**, **Spanish** (Español) and **Galician** (Galego), with strict key parity enforced by tests.
- Fully keyboard-driven workflow through the command palette and shortcuts.

## Download and install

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

### Verifying a download

Always verify installers against the release's `SHA256SUMS.txt`:

```sh
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing

# Windows (PowerShell)
Get-FileHash .\Tinteiro_x.y.z_x64-setup.exe -Algorithm SHA256
```

### Platform notes

- **Windows**: requires the WebView2 runtime, which is preinstalled on current Windows 10/11.
- **macOS**: the build is currently unsigned. After verifying the checksum you can clear the quarantine flag with `xattr -dr com.apple.quarantine /Applications/Tinteiro.app`.
- **Linux**: for the `.AppImage`, make it executable (`chmod +x`) before running; for the `.deb`, install with `sudo apt install ./Tinteiro_*.deb`.

## Quick start

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/workflow-dark.svg" />
    <img src="website/static/img/readme/workflow-light.svg" alt="Four steps: open a folder or template, write in source or visual mode, compile and preview with SyncTeX, share with end-to-end encryption if you want" width="900" />
  </picture>
</p>

1. **Install** Tinteiro from the [latest release](https://github.com/pabloseijo/tinteiro/releases/latest).
2. **Create a project** from a [template](#templates), or **open an existing folder** that contains your `.tex` files.
3. **Write** in Source or Visual mode. Press `Ctrl+Enter` (`⌘Enter`) to compile and preview.
4. **Cite and reference** with autocompletion; add references from a DOI in the Reference Library.
5. **Share** the project with co-authors from the **Share** dialog, or keep it local — your choice.
6. Press `Ctrl+Shift+P` (`⇧⌘P`) at any time to discover everything else.

The [first project walkthrough](https://pabloseijo.github.io/tinteiro/first-project/) in the User Guide covers these steps in more detail.

## Keyboard shortcuts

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

Most palette actions have no default shortcut; open them from the command palette by name.

## Privacy and security

Tinteiro is designed so that privacy is the default rather than a setting.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/dataflow-dark.svg" />
    <img src="website/static/img/readme/dataflow-light.svg" alt="In a typical cloud editor your files live on the vendor's servers; in Tinteiro they live on your disk and the optional relay only handles ciphertext" width="900" />
  </picture>
</p>

- **No telemetry.** The only automatic request is the update check against GitHub at startup, which you can turn off in Preferences.
- **Closed WebView network policy.** The WebView Content Security Policy allows no outbound connections (`connect-src ipc:`). All file I/O, TeX compilation and encryption happen in Rust, behind explicit IPC commands.
- **Writes stay inside your project.** The app never writes outside the open project folder, except for its own configuration, cache and data directories.
- **End-to-end encryption.** Collaboration and Cloud Vault encrypt on your device with keys that are never sent to the relay. The relay stores and forwards ciphertext only.
- **Your relay, your rules.** The relay is open source and easy to [self-host](#self-hosting-tinteiro-sync).
- **Supply chain.** Dependencies are license-checked, third-party licenses are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), and the bundled Tectonic binary is fetched and verified by the build scripts.

### Reporting a vulnerability

Please do **not** open a public issue for security problems. Use GitHub's [private vulnerability reporting](https://github.com/pabloseijo/tinteiro/security/advisories/new) for this repository, and include steps to reproduce and the affected version. You will get an acknowledgement as soon as possible.

## Self-hosting `tinteiro-sync`

Live collaboration and Cloud Vault work with any `tinteiro-sync` relay (the server only stores and relays opaque ciphertext). Run your own instance with Docker:

```sh
docker build -t tinteiro-sync -f crates/tinteiro-sync/Dockerfile .
docker run -d --name tinteiro-sync -p 8787:8787 -v tinteiro-sync-data:/data tinteiro-sync
```

Point Tinteiro to your relay URL in the **Share** or **Cloud Vault** dialog.

Recommendations for production:

- Put the relay behind a reverse proxy that terminates TLS (Caddy, nginx, Traefik) and expose only HTTPS.
- Keep `/data` on a persistent volume and include it in your backups.
- Restrict access with your usual network controls; the relay never needs to read your documents.

## Local data

Your source files always live in your own project folder. Tinteiro stores its project index, recovery journal, version snapshots, and build cache in standard platform directories:

| Platform | App data (projects, journal, history) | Build cache |
| --- | --- | --- |
| **Windows** | `%APPDATA%\org.tinteiro.app` | `%LOCALAPPDATA%\org.tinteiro.app\builds` |
| **macOS** | `~/Library/Application Support/org.tinteiro.app` | `~/Library/Caches/org.tinteiro.app/builds` |
| **Linux** | `$XDG_CONFIG_HOME/org.tinteiro.app` and `$XDG_DATA_HOME/org.tinteiro.app` | `$XDG_CACHE_HOME/org.tinteiro.app/builds` |

Deleting the build cache is always safe; it is rebuilt on the next compile.

## Architecture

Tinteiro is a desktop LaTeX editor made of a Rust core and a thin web interface, packaged with Tauri 2. Everything that touches the disk, starts a process or parses text runs in Rust. The interface renders state and sends intent; it never reads files or parses LaTeX itself.

```text
┌──────────────────────── Tinteiro process ────────────────────────┐
│  Rust (tokio runtime)                                            │
│   commands ─▶ services ─▶ core (pure)                            │
│       ▲            │                                             │
│       │ IPC        └─▶ adapters: fs, watcher, process, settings  │
│  ┌────┴─────────────────────┐                                    │
│  │ System webview           │        child process per compile:  │
│  │ Svelte UI · CodeMirror · │◀─ events ── tectonic | latexmk     │
│  │ pdf.js (web worker)      │                                    │
│  └──────────────────────────┘                                    │
└──────────────────────────────────────────────────────────────────┘
```

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/architecture-dark.svg" />
    <img src="website/static/img/readme/architecture-light.svg" alt="Architecture: Svelte, CodeMirror and pdf.js in the webview talk through typed IPC to the Rust layer containing the Tauri app, core, FastTeX, sync relay, Tectonic and latexmk" width="900" />
  </picture>
</p>

Design principles:

- **Pure domain core.** Parsers and indexes (log parser, BibTeX parser, label index, SyncTeX reader) have no I/O and are tested against real outputs kept in `tests/fixtures/`.
- **Adapters at the edges.** File system, processes and the window system live behind small traits; a compiler backend is one implementation of a `Compiler` trait.
- **No data loss.** Writes are atomic, edits are journaled, and errors are typed and surfaced with actionable messages.
- **Performance budgets** are part of the design (targets for a mid-range laptop, not measurements):

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/static/img/readme/budgets-dark.svg" />
    <img src="website/static/img/readme/budgets-light.svg" alt="Design budgets: cold start under 1.5 seconds, typing latency under 16 milliseconds, PDF swap under 300 milliseconds, idle memory under 300 megabytes" width="900" />
  </picture>
</p>

Read the full reference in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), the visual rules in [docs/DESIGN.md](docs/DESIGN.md), and the execution plan in [docs/PLAN.md](docs/PLAN.md).

## Tech stack

| Layer | Technology |
| --- | --- |
| Shell and IPC | [Tauri 2](https://tauri.app) |
| Core and services | Rust (workspace), tokio |
| UI | [Svelte 5](https://svelte.dev), strict TypeScript, Vite |
| Editor | [CodeMirror 6](https://codemirror.net) |
| PDF | [pdf.js](https://mozilla.github.io/pdf.js/) in a web worker |
| Math rendering | [KaTeX](https://katex.org) |
| TeX engines | [Tectonic](https://tectonic-typesetting.github.io) (bundled), FastTeX (embedded), `latexmk` |
| Collaboration | CRDT sync with an end-to-end encrypted relay (`tinteiro-sync`) |
| Docs site | [Docusaurus](https://docusaurus.io) |
| Tests and checks | Vitest, `svelte-check`, ESLint, Prettier, `cargo test`, `clippy`, `rustfmt` |
| Theme | [Catppuccin](https://catppuccin.com) Latte and Mocha |

## Repository layout

```text
tinteiro/
├── crates/
│   ├── tinteiro-core/       # pure domain logic: parsers, indexes, project model
│   ├── tinteiro-fasttex/    # embedded instant-preview engine
│   └── tinteiro-sync/       # end-to-end encrypted collaboration and vault relay
├── src-tauri/               # Tauri app: commands, services, adapters, sessions
├── src/                     # Svelte 5 UI, CodeMirror extensions, pdf.js, i18n catalogs
│   ├── editor/              # editor actions, completion, diagnostics, hovers
│   ├── i18n/                # en / es / gl catalogs with key-parity tests
│   └── screens/             # top-level application screens
├── website/                 # Docusaurus user guide and template gallery
├── docs/                    # ARCHITECTURE, DESIGN and PLAN documents
├── scripts/                 # contrast check, docs index, bindings check, fetchers
├── tests/                   # fixtures and cross-cutting tests
├── .github/                 # CI, docs and release workflows, repository ruleset
├── .githooks/               # local commit hooks (branch protection, Conventional Commits)
├── CHANGELOG.md
├── CONTRIBUTING.md
└── THIRD_PARTY_NOTICES.md
```

## Building from source

### Requirements

- [Rust](https://rustup.rs) (stable) and **Node.js 22+**
- Platform [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/):
  - **Windows**: Microsoft C++ Build Tools, WebView2, and the `stable-x86_64-pc-windows-msvc` toolchain.
  - **macOS**: Xcode Command Line Tools.
  - **Linux**: `libwebkit2gtk-4.1-dev` and standard build tools.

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

### Useful scripts

| Script | What it does |
| --- | --- |
| `npm run dev` | Start the Vite dev server only |
| `npm run build` | Production build of the web UI |
| `npm run lint` / `npm run format` | ESLint / Prettier (`format:check` to verify only) |
| `npm run typecheck` | `svelte-check` with strict TypeScript |
| `npm test` | Vitest unit tests |
| `npm run check:contrast` | WCAG AA contrast check on theme token pairs |
| `npm run docs:index` / `check:docs-index` | Rebuild or verify the offline documentation index |
| `npm run check:bindings` | Verify generated Rust ↔ TypeScript bindings are current |
| `npm run check:rust` | `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` |
| `npm run bundle` | Fetch Tectonic and dictionaries, then `tauri build` with the bundled config |

## Testing and quality gates

Every pull request runs the same gate on **Windows, macOS and Linux**:

1. Formatting (Prettier, `rustfmt`) and linting (ESLint, `clippy` with warnings denied).
2. Strict TypeScript and Svelte type checking.
3. Unit tests (Vitest, `cargo test --workspace`) including i18n key parity across `en`, `es` and `gl`.
4. WCAG AA contrast check for both themes.
5. Offline documentation index and Rust ↔ TypeScript bindings consistency.
6. Production build of the UI and the documentation site.

Pure logic (log parser, BibTeX parser, label index, SyncTeX reader, editor text actions) is tested first, against real outputs where possible. A bug fix starts with a test that reproduces it.

## Releases

Tinteiro follows [Semantic Versioning](https://semver.org) and a Git Flow branching model:

| Branch | Purpose |
| --- | --- |
| `main` | Released code only; every commit is tagged `vX.Y.Z` |
| `develop` | Integration branch, always builds and passes tests |
| `feature/<name>` | One feature or fix at a time, merged into `develop` |
| `release/X.Y.Z` | Version bump, changelog and last fixes, merged into `main` and `develop` |
| `hotfix/<name>` | Urgent fix to a released version |

Pushing a `vX.Y.Z` tag triggers the release workflow, which builds installers for all three platforms, generates `SHA256SUMS.txt`, and publishes a GitHub Release. Release notes live in [CHANGELOG.md](CHANGELOG.md) and in the [online release notes](https://pabloseijo.github.io/tinteiro/releases/).

## Contributing

Contributions of all sizes are welcome: bug reports, documentation, translations, templates and code.

1. Read [CONTRIBUTING.md](CONTRIBUTING.md) for the branching model, commit conventions and code standards.
2. Enable the local hooks once: `git config core.hooksPath .githooks`.
3. Branch from `develop`, keep the change small, and use [Conventional Commits](https://www.conventionalcommits.org/) (`feat(editor): …`, `fix(compile): …`).
4. Run `npm run check:all` before opening a pull request against `develop`.
5. Any new user-facing string must be added to all three catalogs (`en`, `es`, `gl`).

Good places to start: documentation fixes, new editor actions with tests, new templates, and translation improvements. Please keep the public repository clean: never commit personal paths, credentials, or other people's documents.

### Translating

User-facing text lives in `src/i18n/{en,es,gl}.json`. English is the source and fallback; a test fails if any key is missing from a catalog.

## FAQ and troubleshooting

**Do I need to install TeX Live or MiKTeX?**
No. Tectonic is bundled. Install TeX Live only if you want to use `latexmk` with a specific engine or packages Tectonic cannot fetch.

**Why does my first compile take longer?**
Tectonic downloads the TeX packages your document needs on first use and caches them. After that, builds are fast and work offline.

**Does Tinteiro upload my documents anywhere?**
No. Documents stay on your disk. Collaboration and Cloud Vault are opt-in, encrypted on your device, and use a relay you can self-host.

**Windows shows a SmartScreen warning / macOS says the app is from an unidentified developer.**
The installers are currently unsigned. Verify the download against `SHA256SUMS.txt`, then follow the platform notes in [Download and install](#download-and-install).

**A compile fails with a missing package.**
Open the compiler log and use the clickable error to jump to the line. For Tectonic, make sure the first compile had network access to fetch the package. For `latexmk`, install the missing package in your TeX distribution.

**How do I reset the app?**
Close Tinteiro and remove its app data and cache directories listed under [Local data](#local-data). Your project folders are never touched.

**Where do I ask questions or report bugs?**
Open an [issue](https://github.com/pabloseijo/tinteiro/issues) with your OS, Tinteiro version and, when relevant, a minimal project that reproduces the problem. See also the [support page](https://pabloseijo.github.io/tinteiro/support/).

## Documentation

- [User Guide](https://pabloseijo.github.io/tinteiro/): installation, first project, writing, compiling, PDF, bibliography, projects and offline use.
- [Templates](https://pabloseijo.github.io/tinteiro/templates/): the template gallery with previews.
- [Release notes](https://pabloseijo.github.io/tinteiro/releases/) and [CHANGELOG.md](CHANGELOG.md).
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/DESIGN.md](docs/DESIGN.md) and [docs/PLAN.md](docs/PLAN.md) for contributors.

## Acknowledgements

Tinteiro stands on the shoulders of excellent open-source projects: [Tauri](https://tauri.app), [Tectonic](https://tectonic-typesetting.github.io), [CodeMirror](https://codemirror.net), [pdf.js](https://mozilla.github.io/pdf.js/), [KaTeX](https://katex.org), [Svelte](https://svelte.dev), [Docusaurus](https://docusaurus.io) and the [Catppuccin](https://catppuccin.com) palette. Thank you to their maintainers and communities.

## License

Licensed under the [MIT License](LICENSE). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for bundled third-party licenses.
