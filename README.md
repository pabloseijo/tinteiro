# Tinteiro

A fast, local LaTeX editor for the desktop. Open a project folder, edit on the left, see the PDF on the right, recompile with one click. No account, no cloud, no compile-time limit.

See the [changelog](CHANGELOG.md) for released features, the [roadmap](docs/PLAN.md) for upcoming milestones, and [CONTRIBUTING.md](CONTRIBUTING.md) for development.

## Install

On Windows x64, download the `-setup.exe` or `.msi` from [GitHub Releases](https://github.com/pabloseijo/tinteiro/releases/latest). These installers are unsigned, so Windows may display a SmartScreen warning. Compare the SHA-256 hash of the downloaded installer with the release's `SHA256SUMS.txt` before running it. Tectonic is included. The first compilation may need internet access to download its TeX resources.

On macOS, build a local application bundle using the instructions below.

## Shortcuts

| Action | Windows and Linux | macOS |
| --- | --- | --- |
| Save open files and recompile | Ctrl+S | ⌘S |
| Recompile | Ctrl+Enter | ⌘Enter |
| Find in the current file | Ctrl+F | ⌘F |
| Undo | Ctrl+Z | ⌘Z |

## Local data

Tinteiro writes the source to the project folder. Its project list, recovery journal and generated builds live in these application directories:

| Platform | Project list and recovery journal | Build cache |
| --- | --- | --- |
| Windows | `%APPDATA%\org.tinteiro.app` | `%LOCALAPPDATA%\org.tinteiro.app\builds` |
| macOS | `~/Library/Application Support/org.tinteiro.app` | `~/Library/Caches/org.tinteiro.app/builds` |
| Linux | `$XDG_CONFIG_HOME/org.tinteiro.app` and `$XDG_DATA_HOME/org.tinteiro.app/journal` | `$XDG_CACHE_HOME/org.tinteiro.app/builds` |

The project list is `projects.json` and recovery data lives under `journal/`. On Linux the XDG defaults are `~/.config`, `~/.local/share` and `~/.cache`. Interface preferences live in the app's WebView storage. The recovery journal holds unsaved edits. Version history is planned for a later release.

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

### Build on macOS

Install the Xcode Command Line Tools with `xcode-select --install` and use native Node.js and Rust for your Mac's architecture. After cloning, run `npm ci` and `npm run bundle -- --bundles app`. The app bundle is under `target/release/bundle/macos/`. Use the local build on the machine that built it. Distribution to others requires a suitable signature and notarization. [Tauri signing guide](https://v2.tauri.app/distribute/sign/macos/).
