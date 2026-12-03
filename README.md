# Tinteiro

A fast, local LaTeX editor for the desktop. Open a project folder, edit on the left, see the PDF on the right, recompile with one click. No account, no cloud, no compile-time limit.

> **Status: pre-alpha.** You can open local projects and edit LaTeX files in tabs with autosave and crash recovery. Compilation, PDF preview and clickable compiler diagnostics are available. See the [roadmap](docs/PLAN.md) for upcoming milestones. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the design and [CONTRIBUTING.md](CONTRIBUTING.md) for how the project is developed.

## Goals

- Familiar project workflow: file tree, tabbed editor, live PDF, compilation log with clickable errors.
- Works on Windows, macOS and Linux with the TeX engine you already have (Tectonic, or latexmk with pdfLaTeX, XeLaTeX or LuaLaTeX).
- Small, native, and fast. The interface is a thin layer over a Rust core.
- Your files stay yours: no hidden copies, nothing leaves your machine.

## Languages

The interface and the [user guide](https://pabloseijo.github.io/tinteiro/) are available in Galician, Spanish and English. Tinteiro's menu also includes a short offline guide for your first project. Code, comments and developer documentation are written in English.

## License

[MIT](LICENSE)

## Development

### Requirements

- [Rust](https://rustup.rs) (stable) and Node.js 22 or later.
- Tauri's platform dependencies: see the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). On Windows this means the Microsoft C++ Build Tools and WebView2, and the MSVC Rust toolchain (`rustup default stable-x86_64-pc-windows-msvc`).

### Building from source

```sh
git clone <repository-url>
cd tinteiro
git config core.hooksPath .githooks
npm install
npm run tauri dev      # run the app with hot reload
npm run check:all      # format, lint, types, tests and builds; the same gate CI runs
npm run bundle        # fetch and verify Tectonic, then build the installers
```
