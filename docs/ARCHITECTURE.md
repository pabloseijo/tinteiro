# Architecture

Tinteiro is a desktop app made of a Rust core and a thin web-based interface, packaged with Tauri 2. All work that touches the disk, spawns processes or parses text happens in Rust. The interface only renders state and sends intent.

## Stack

| Concern | Choice | Why |
|---|---|---|
| Shell | Tauri 2 | Native binary, system webview, small installers on Windows, macOS and Linux. |
| Core | Rust | Predictable speed and memory, safe concurrency, one implementation for every platform. |
| UI framework | Svelte 5 + TypeScript | Compiles to direct DOM updates with no virtual DOM and a small runtime. |
| Editor | CodeMirror 6 | Viewport-based rendering handles very long lines; extensible and light. |
| PDF | pdf.js | Mature renderer, runs in the webview, supports text layer and zoom. |
| TeX engine | Tectonic or latexmk | Detected on the machine; none is bundled by default. |

The framework choice matters little for speed here: the editor and the PDF viewer do the heavy work, and the engine's compile time dominates everything else. Svelte is chosen for its small footprint and fine-grained updates, not for a measured advantage. Revisit with measurements if the interface ever shows jank.

## Layers

```
┌────────────────────────────── frontend (Svelte) ─────────────────────────────┐
│ components  ←  stores  ←  ipc (typed facade over Tauri commands and events)  │
└──────────────────────────────────────┬───────────────────────────────────────┘
                                       │ commands / events
┌──────────────────────────── src-tauri (adapters) ────────────────────────────┐
│ commands → services → ports (traits) ← adapters: fs, process, watcher, config │
└──────────────────────────────────────┬───────────────────────────────────────┘
                                       │ plain data
┌──────────────────────────── crates/tinteiro-core (pure) ──────────────────────┐
│ project model · log parser · BibTeX parser · label index · SyncTeX reader     │
└───────────────────────────────────────────────────────────────────────────────┘
```

- **`tinteiro-core`** has no I/O and no Tauri dependency. Everything in it is a function from text to data, so it is tested against real fixtures and can be benchmarked on its own.
- **`src-tauri`** wires the core to the outside world. Services depend on traits (`Compiler`, `FileStore`, `SettingsStore`); adapters implement them.
- **Frontend** talks to Rust only through the typed `ipc` facade, never by calling Tauri directly from components.

## Patterns in use

- **Strategy:** `Compiler` trait with `Tectonic` and `Latexmk` implementations, chosen from settings or detection.
- **State machine:** a compile session is `Idle → Running → (Succeeded | Failed | Cancelled)`, with illegal transitions unrepresentable.
- **Observer:** Rust emits events (`compile://progress`, `fs://changed`); stores subscribe.
- **Repository:** recent projects and settings sit behind `SettingsStore`.
- **Facade:** one `ipc` module hides command names and serialisation from the UI.

## Compilation and the PDF

1. The frontend saves open files (atomic write: temporary file, then rename) and calls `compile`.
2. Rust spawns the engine as a child process in the background, with UTF-8 output and SyncTeX enabled, writing into a per-project folder inside the OS cache directory. The user's project folder gets no build files.
3. Output is parsed incrementally into diagnostics (file, line, severity, message) and streamed to the UI.
4. When the engine exits successfully, Rust reads the PDF and hands its bytes to pdf.js over IPC. The viewer never holds the file open, so the next compilation can overwrite it on Windows.
5. The viewer stores page, scroll offset and zoom before reloading and restores them after.

## Repository layout

```
tinteiro/
├── Cargo.toml                 workspace
├── crates/tinteiro-core/       pure logic and its tests
│   ├── src/{project,log,bib,labels,synctex}/
│   └── tests/fixtures/        real engine outputs, small and original
├── src-tauri/
│   ├── src/{commands,services,ports,adapters}/
│   └── tauri.conf.json
├── src/                       frontend
│   ├── components/  stores/  ipc/  editor/  pdf/  i18n/  styles/
├── docs/
├── .githooks/
└── .github/workflows/         CI: format, lint, tests on three operating systems
```

## Cross-platform rules

- Paths are handled as `PathBuf` / `OsString`, never concatenated as text. Tests include spaces and non-ASCII characters in project paths.
- Child processes are started without a shell and with explicit encoding.
- Engine discovery looks in the user's setting, then `PATH`, then well-known install folders per platform; if none is found, the app explains how to install one.
- No platform-specific code outside `adapters/`.
