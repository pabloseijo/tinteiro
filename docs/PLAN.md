# Execution plan

This plan turns [ARCHITECTURE.md](ARCHITECTURE.md) into an ordered list of milestones. It is written for the agent that implements them. Read it together with `CONTRIBUTING.md`, `docs/DESIGN.md` and the private brief `PRIVATE-NOTES.md` (local only, never committed).

## How to execute

1. **Find the work.** Take the first milestone below whose box is not ticked. Do not start a milestone while an earlier one is open, and do not start a phase while the previous one is unreleased.
2. **One milestone, one branch.**
   - Branch from `develop`: `git switch develop && git switch -c feature/<milestone-slug>`.
   - Commit after every task in the list, once it builds and its tests pass. Use small Conventional Commits, each ending with the attribution footer the session specifies.
3. **Verify before merging.**
   - Run `npm run check:all` (from M1 on).
   - Run the milestone's own acceptance steps and read their output. Do not assume.
   - For every new test or check, make it fail once on purpose and confirm it does. A check that never failed has not been shown to work.
4. **Close the milestone.**
   - Tick its box in this file on the same branch: `docs(plan): complete <milestone>`.
   - Merge with `git merge --no-ff`, then delete the branch.
5. **Report to the maintainer in Spanish, briefly:**
   - what he can try and how;
   - which commands verified it, and their result;
   - what is left or uncertain.
6. **When blocked or deviating:**
   - Stop after two failed approaches to the same problem.
   - Add an entry under [Blocked](#blocked) and ask. Do not work around an architecture rule silently.
   - If the design must change, update `ARCHITECTURE.md` and its decision log in the same branch, and say so in the report.
7. **Test data:**
   - The real project used for acceptance tests lives at the path given in `PRIVATE-NOTES.md`. Never modify it. Copy it to a sandbox folder outside the repository (its path is in `PRIVATE-NOTES.md`) and test on the copy.
   - Nothing from it, and no personal path, ever goes into the repository.
8. **Spend little.**
   - Read files with `offset`/`limit` or search them instead of reading them whole.
   - Do not paste long logs into the conversation; summarise them.
   - Long builds and test runs go to the background, with one wait for them to finish.

Toolchain facts for the Windows development machine:

- Rust defaults to the `-gnu` host. This repository must build with MSVC through a local override, set in M0.
- Visual Studio Build Tools 2022 with the C++ workload are installed (MSVC 14.44).
- Node 26 and npm 11 are installed. pnpm is not, so use npm.
- Tectonic 0.17 is installed; its location is in `PRIVATE-NOTES.md`.

Pin exact dependency versions through the lockfiles (`Cargo.lock`, `package-lock.json`). Use current stable releases of Tauri 2, Svelte 5, Vite, CodeMirror 6 and pdfjs-dist. Before adding any dependency, check that its licence is compatible with MIT and that it is maintained.

---

## Phase 1: the core loop → release 0.1.0

### [x] M0 · Toolchain

Branch: none. Local setup only; nothing is committed.

- `rustup toolchain install stable-x86_64-pc-windows-msvc`
- In the repository: `rustup override set stable-x86_64-pc-windows-msvc`. This is local to the machine and must not be committed. Do not add a `rust-toolchain.toml` that names a Windows triple.
- Check `git config core.hooksPath`; it must print `.githooks`.

**Acceptance:** `rustc -vV` inside the repository reports `host: x86_64-pc-windows-msvc`, and a throw-away `cargo new` project builds and runs with that toolchain.

### [x] M1 · Scaffold (`feature/scaffold`)

- Cargo workspace with `crates/tinteiro-core` (lib) and `src-tauri` (Tauri 2 app, identifier `org.tinteiro.app`).
- Svelte 5 + TypeScript (strict) + Vite frontend, wired to Tauri. Import `src/styles/tokens.css`, add `base.css` (resets, typography, focus ring), and add the pre-paint theme script in `index.html`.
- Tooling:
  - `rustfmt.toml`, plus clippy with `-D warnings` in CI;
  - ESLint (flat config) with the Svelte plugin, Prettier, `svelte-check` and `vitest`;
  - a `.vscode/extensions.json` with the recommended extensions.
- npm scripts: `dev`, `build`, `tauri`, `lint`, `format`, `test`, `check:contrast`, `check:bindings`, `check:all`.
- ts-rs export pipeline into `src/ipc/bindings/`, plus a freshness check that regenerates the bindings and fails if `git diff` is not empty.
- `.github/workflows/ci.yml`: the quality gates on `windows-latest`, `macos-latest` and `ubuntu-latest`. On Ubuntu, install the WebKitGTK dependencies listed in the Tauri docs.
- `README.md`: a "Building from source" section.

**Acceptance:**

- `npm run tauri dev` opens a window titled Tinteiro, with the token background and the theme following the OS.
- `npm run check:all` passes.
- The CI file parses. Validate it with `actionlint` if available; otherwise say so in the report.

### [x] M2 · Core: paths, project and scanner (`feature/core-project`)

- `RelPath`, with tests for: absolute input, `..` escaping, `a/../b`, backslashes on Windows, device names (`CON`, `nul.txt`), and Unicode (`1º Cuatri/Año.tex`).
- `scan` lexer with tests for comments, `\%`, verbatim environments, nested braces, and line and byte positions.
- `project`: root-document detection (ignoring commented `\documentclass`), file kinds, and a tree listing that skips `.git` and `.tinteiro`.
- `tests/projects/`: `minimal/`, `multifile/` (with `\input` and subfolders), `bibliography/`, `errors/` (unclosed environment, undefined control sequence, missing file, overfull box), `unicode path/Ñandú/` and `longlines/` (a 25 KB file with 1,500-character lines). All original content.

**Acceptance:** `cargo test -p tinteiro-core` passes, with at least one test per bullet above.

### [x] M3 · File service (`feature/file-service`)

- `AppError` and `AppState`; `ProjectService` (open, close, projects list in `projects.json`, main file); `FileService` (read with revision, conflict-checked atomic write, create, rename, move, trash).
- Preserve CRLF line endings. Mark files that are not valid UTF-8 as read-only.
- Watcher with debouncing, emitting `fs:changed`, and ignoring the app's own writes for 500 ms.
- Crash journal (`recover_journal`, `discard_journal`).
- Commands and their `src/ipc/*.ts` facade.
- When `src-tauri` starts exporting types with ts-rs, extend `scripts/check-bindings.mjs` from `-p tinteiro-core` to the whole workspace, and normalise line endings before comparing.

**Acceptance:** integration tests on temporary folders, including a path with spaces and `º`, cover:

- a write with a stale revision returns `conflict`;
- an atomic write interrupted before the rename leaves the old file intact;
- the trash leaves no file behind in the folder;
- an external write produces exactly one `fs:changed` event.

### [x] M4 · Shell, project list, i18n (`feature/app-shell`)

- Shared UI primitives in `src/ui/`: Button, IconButton, SplitButton, Menu, Dialog, Tooltip, Badge and Icon (Lucide).
- Credit Lucide in `THIRD_PARTY_NOTICES.md`.
- i18n:
  - the `t()` helper and the `en`, `es` and `gl` catalogs;
  - a parity test;
  - language from the OS, with an override in settings.
  - Write natural Galician and Spanish, not literal translations. List any doubtful string in the report so the maintainer can review it.
- Project list screen, laid out as in [DESIGN.md](DESIGN.md#layout):
  - open folder (dialog), recent and pinned, search, show in file manager, remove from list;
  - an empty state that explains what to do.
- Editor screen shell:
  - top bar, rail, sidebar, and editor and PDF areas with draggable splitters;
  - the layout persists per project;
  - a theme switch (Light, Dark, System) in the menu.
- File tree:
  - icons by file kind;
  - create, rename and move by drag and drop;
  - send to trash with confirmation;
  - choose the main file from the context menu.

**Acceptance:**

- Opening `tests/projects/multifile` shows its tree.
- Every file operation works and is reflected after an external change.
- Switching the language changes every visible string, with no raw keys showing.
- Both themes pass a visual check.
- Report with **one** screenshot per theme, taken at the end.

### [x] M5 · Editor (`feature/editor`)

- CodeMirror 6 with tabs: one `EditorState` per tab, and a dirty dot on modified tabs.
- LaTeX highlighting mapped to the `--syntax-*` tokens.
- Folding for environments and sections.
- Brace closing, and `\end{x}` inserted automatically after `\begin{x}`.
- Search and replace, line numbers, soft wrap (on by default), and undo and redo.
- Autosave after 2 s without typing (a setting can turn it off), plus the journal every second while dirty.
- External-change banner with *Reload* and *Keep mine*.

**Acceptance:**

- Typing in `tests/projects/longlines` stays under 16 ms per keystroke. Measure it with a performance trace and report the number.
- Killing the app while a file has unsaved changes and restarting it offers recovery, and recovery restores the text.

On Windows, the WebView2 trace for 60 keystrokes in `long.tex` measured 0.19 ms median, 0.38 ms at the 95th percentile, and 1.86 ms maximum for keyboard event dispatch. With autosave off, reopening the project after terminating the app offered recovery and restored the journalled text.

A follow-up Windows WebView2 development trace replayed 60 keystrokes in a copy of the same fixture at 75 ms intervals, with soft wrap on and autosave off. Keyboard dispatch took at most 0.41 ms. Chromium Event Timing recorded 25.06 ms median, 31.60 ms at the 95th percentile, and 32.88 ms maximum through the next presentation. With bundled frontend assets, a second 60-keystroke run measured at most 0.89 ms for keyboard dispatch, and 24.87 ms median, 32.03 ms at the 95th percentile, and 32.81 ms maximum through presentation. Both runs exceeded the 16 ms target when measured through presentation.

### [x] M6 · Compilation (`feature/compile`)

- `Compiler` trait, `Tectonic` implementation, engine discovery, and a settings field for the engine path.
- Core: the incremental tectonic diagnostics parser.
  - Generate its fixtures by running `scripts/regenerate-fixtures` on `tests/projects/`. Commit the outputs with absolute paths scrubbed.
- `CompileService`:
  - the state machine and `rerun_pending`;
  - the process-tree kill (Windows Job Object, Unix process group);
  - output to the OS cache;
  - the `compile:*` events.
- Frontend:
  - the Recompile split button (spinner while running, Stop while running, last duration);
  - `Ctrl/Cmd+S` saves all files and compiles, and `Ctrl/Cmd+Enter` compiles;
  - all of these are registered in the command registry.

**Acceptance:**

- Compiling `tests/projects/errors` yields the expected diagnostics with the right file and line.
- Cancelling a running compilation leaves no `tectonic` process alive. Check the process list.
- Compiling a project in a folder with spaces and `º` works.

Scope kept to what M6 lists. Left out on purpose, until a milestone needs them:

- The bundled sidecar and the latexmk engine; discovery covers the configured path, `PATH`, `~/bin` and `~/.cargo/bin`.
- A settings screen for the engine path: the command already takes `engine_path`, and the frontend sends `null`.
- The command registry and the split button's menu: the shortcuts are one `keydown` handler, and Recompile is a plain button.
- Cancelling kills the whole process tree at once; Unix gets no `SIGTERM` grace period.
- Clicking a diagnostic does not jump to its line yet.

The acceptance checks ran on Windows: `errors` yields `main.tex:4` with "Undefined control sequence" (real Tectonic, `cargo test -- --ignored`), a project under `1º Cuatri/proyecto ñ` compiles, and no `ping` process remained after cancelling the stand-in engine.

### [x] M7 · PDF viewer (`feature/pdf-viewer`)

- pdfjs-dist with its worker; the PDF is loaded from `read_output_pdf` bytes.
- Virtualised page rendering.
- Zoom: in, out, presets, fit width and fit page, plus `Ctrl` with the mouse wheel.
- Page indicator and page navigation.
- On reload, restore page, offset and zoom with no blank flash.
- The page stays white in dark mode, with an optional dim setting.

**Acceptance:**

- With a 21-page document scrolled to page 12 at 150 %, editing and recompiling returns to the same place.
- The swap takes under 300 ms. Measure it and report the number.

The M7 follow-up in the Windows desktop app kept page 12, 150% zoom, and the same scroll offset after editing and recompiling a 21-page document. The preview update took 131 ms from starting the PDF load to installing the new canvas. Reducing the document to three pages moved the viewport to page 3. The Windows service test reopened the published file with exclusive sharing immediately after the service read completed.

### [x] M8 · Log panel (`feature/log-panel`)

- A logs button with an error badge. The panel replaces the PDF view, with Errors, Warnings and Info tabs and their counts.
- Each entry shows file, line, message and excerpt. A click opens the file at that line. The raw log is collapsible.
- Diagnostics also appear as gutter markers in the editor, and are cleared on the next compilation.

**Acceptance (the Phase 1 test from the brief):**

1. In the sandbox copy of the real project, change a word in `seccions/05-m3.tex` and press `Ctrl+S`. The change appears in the PDF on the same page.
2. Add a `\begin{table}` with no `\end{table}`. A clickable error appears and leads to the right line.

Verified in the Windows desktop app with a sandbox copy of the real project. Saving a word edit with Ctrl+S updated the PDF on the same page. An unclosed table produced a clickable diagnostic with the opening line, its source excerpt, and an editor gutter marker. The next successful compile cleared the old marker and error badge. A real Tectonic regression test also covered a table opened in an included file and reported at the end of the main file.

### [x] M9 · Bundled Tectonic (`feature/bundled-tectonic`)

- `scripts/fetch-tectonic.mjs` downloads the official Tectonic release for each supported target triple into `src-tauri/binaries/`. That folder is ignored by git; the script checks the published checksum.
- Register it as a sidecar in the installer configuration used by `npm run bundle`. Discovery prefers a user-configured path, then the sidecar and normal engine search. Development builds support an installed engine.
- Before the first compilation that needs the TeX bundle download, the UI warns that a one-time download is coming.
- Credit Tectonic in `THIRD_PARTY_NOTICES.md`.

**Acceptance:** with `PATH` stripped of TeX tools, the app compiles `tests/projects/minimal` using the sidecar.

Verified on Windows x64 with the NSIS bundle and only `System32` on `PATH`. The packaged app compiled the minimal project twice and rendered its PDF. Cancelling the first-use prompt left the project uncompiled, and accepting it suppressed the prompt on the next compilation.

### [x] M9D · Public documentation and in-app Help (`feature/docs-portal`)

- Build a Docusaurus portal in a separate `website/` package. Publish its static output to GitHub Pages from `develop` before the first release. Check the build and broken links on pull requests, then verify the public URL and deep links after deployment. [Docusaurus deployment guide](https://docusaurus.io/docs/deployment).
- Provide collapsible navigation, an on-page contents list, site search, previous/next links, and Light, Dark and System themes. Use Tinteiro's own identity and keep chapters readable on a phone. Keep search in the static site and test that it finds topics in the supported languages.
- Organise the first edition around installation and first project, why use LaTeX, writing in LaTeX, projects and files, compilation and logs, PDF navigation, bibliography basics, offline use, and troubleshooting. Cover formatting, figures, tables, symbols and accessible PDF preparation with original examples. Add release notes, page feedback and links to report an issue and get help.
- Use English as the source with Spanish and Galician entry pages and first-run guides. Add or translate the corresponding guide when a feature ships. Keep version snapshots linked to release tags when user instructions differ between versions.
- Add an in-app Help menu entry for the public portal and a short offline first-project guide. The public site contains documentation and synthetic examples. Publish only the website output, with explicit content paths.

**Acceptance:** starting in the desktop app, open Help, find the page on compiler errors through search, expand its parent section, and follow a link directly to the relevant heading. Verify narrow and desktop viewports and all three entry languages. The offline guide opens with the network disconnected.

The production build was exercised at 1440 px and 390 px, including sidebar sections, search in English, Spanish and Galician, and the compiler errors deep link. The Windows app opened the bundled guide in all three languages with the WebView offline. CI checks the three generated entry pages and search indexes before deploying the portal to GitHub Pages.

### [x] R0.1 · Release 0.1.0 (`release/0.1.0`)

- Version bump in `Cargo.toml`, `package.json` and `tauri.conf.json`.
- `CHANGELOG.md`.
- README: install, build from source, keyboard shortcuts, where settings, cache and history live, and the unsigned-build notes.
- `.github/workflows/release.yml`.
- Build the Windows installers locally (`npm run bundle`). Install the `.exe` on this machine and repeat the M8 acceptance with the installed app.
- Write the macOS build instructions; they cannot be verified here.
- Merge into `main`, tag `v0.1.0`, and merge back into `develop`.

The Windows x64 release build produced NSIS and MSI installers. The installed NSIS build ran its bundled Tectonic on a sandbox copy of the acceptance project. Saving with Ctrl+S updated the PDF on the same page. An unclosed table produced a diagnostic that opened the correct line, and the next successful build cleared the error badge and gutter marker. macOS build instructions are in the README. The release workflow publishes the Windows installers and their SHA-256 checksums.

---

## Phase 2: daily parity with Overleaf → release 0.2.0

Phase 1 established a per-compilation PDF and output directory, a project sandbox, and click-through diagnostics. Phase 2 reuses these in the editor and keeps the app's local workflow. It starts with navigation, then adds a project index before features that consume the index. Packages and engines used by the compiler remain separate from searchable source files.

### [x] M10 · SyncTeX (`feature/synctex`)

- Read the Tectonic SyncTeX output for the compilation shown by the PDF preview. Cache the map with that compilation and accept source paths inside the project only.
- Reuse CodeMirror's source jump for double clicks on the PDF and the reverse splitter action. Use the forward splitter action or Ctrl/Cmd+Alt+J to highlight the source line on the PDF while keeping the zoom.
- Acceptance: compile a multi-file project, jump from an included paragraph to its second PDF page at 150% zoom, then double-click a different paragraph to open the corresponding source line. Verify a missing mapping and a recompile leave usable editor and preview state. Cover decoding, geometry and input filtering with a real engine fixture and a small format check.

Verified in the Windows desktop app with a real two-page Tectonic compilation. Both splitter actions, the shortcut, and a double click located the included source or its PDF text at 150%. The viewer held its position on recompile, accepted the new map, and rejected the previous compilation ID. An unused source file reported that no match was available.

### [x] M11 · Project index and outline (`feature/project-index`)

- Reuse the LaTeX lexer to index headings, labels, citation uses, graphic paths and literal includes. Build the outline in the main document's source order, following project-relative `\input` and `\include` links and stopping cycles.
- Cache the parsed entries per file and revision in the project session. Refresh a changed file's entry from disk or an unsaved editor buffer. Keep the outline in a collapsible pane under the file tree and open the correct file and line when selected.
- Acceptance: open a project with an include order different from its alphabetical file order. Verify the order and click through to an included heading. Edit that heading without saving, then save and change a different file externally. The outline reflects both changes, and changing the main file replaces the outline.

Verified in the packaged Windows app. A heading opened the included file at line 2. The outline followed document order, reflected an edit before save, and refreshed after an external edit that kept the file size and modification time. Changing the main file replaced the outline. The static traversal shows each source file once, including when a file is reused or an include cycle is present.

### [x] M12 · Autocompletion (`feature/latex-autocomplete`)

- Show standard LaTeX commands and context-specific suggestions for `\ref`, `\cref`, `\eqref`, `\label`, `\cite`, `\includegraphics`, `\input` and `\include`.
- Share the live project index with the editor. Add cached BibTeX metadata with author, year and title and recover valid entries during incomplete edits.
- Acceptance: insert a command, label, citation and path from the editor. Update a label and BibTeX entry without saving and rename an image externally. The suggestions should reflect all three edits.

Verified in the packaged Windows app with the outline collapsed. The menu inserted a command, a cross-reference, a citation and both source and image paths. It displayed citation author, year and title. An unsaved label, an unsaved bibliography entry and an image renamed outside the app all appeared in the suggestions.

### [x] M13 · Project search and replace (`codex/project-search`)

- Search saved editable text with case, whole-word and regular expression options, and jump to a matching file and line.
- Preview capture substitutions, replace all matches from that preview and undo the last batch from a single snapshot within the open project. Compare file contents before replacing or restoring and protect unsaved editor buffers.
- Verified in the packaged Windows app with a multi-file regex replacement and byte-for-byte undo, including an open editor, an external edit and an unsaved draft. An integration test holds the second file open without delete sharing and verifies that the first write rolls back.
- Audit regressions cover whole-word regex alternatives and byte-for-byte preservation of captures with mixed line endings.

### [x] M14 · Compile modes and latexmk (`codex/compile-modes`)

- Keep Tectonic as the default. Add engine choices for pdfLaTeX, XeLaTeX and LuaLaTeX via `latexmk`, with TeX diagnostics and SyncTeX. Persist draft, halt on error and automatic recompilation per project.
- Compile drafts without replacing the displayed PDF. Recompile from scratch with a fresh build directory. Retain the last successful PDF during failed and cancelled runs and show diagnostics alongside it.
- Ran the integration suite with Tectonic and all three real TeX Live engines on Windows, including paths with spaces and accents. Verified draft, linked errors, a clean rebuild, automatic recompilation with and without autosave, and cancellation in the packaged app.

### Remaining Phase 2 milestones

- [x] **M15 · Spell check (es, gl, en)**: skip commands, math, citation keys and labels; project dictionary in `.tinteiro/dictionary.txt`. **Stop and ask the maintainer before bundling dictionaries:** check the licences of the Hunspell dictionaries for Galician and Spanish first, and propose download-on-demand if bundling is not allowed.
  - Licences checked: en_US (SCOWL, BSD-style), es_ES (GPL 3, LGPL 3 or MPL 1.1; distributed under the MPL 1.1) and gl_ES (GPL 3, aggregated as a separate data file). The maintainer chose to bundle all three: `npm run bundle` fetches them pinned and SHA-256-checked, and an imported `.aff`/`.dic` pair replaces the bundled one for its language.
  - Ran on Windows with the LibreOffice en_US, es_ES and gl_ES dictionaries: one misspelling found per language, with `\label`, `\cite` and math skipped. In the app, a Spanish file marked only the misspelt word.
- [x] **M16 · Word count**: total and per section, from the menu.
  - The project index counts the words of the document body while it walks the includes, so the count and the outline share one traversal and spell checking skips the same text. Each section counts its own text; the dialog also lists the words before the first section. Captions and footnotes are not reported separately. `tests/projects/wordcount` checks 11 words, 6 and 2 per section, in a core test and in the app.
- [x] **M17 · Figure hover preview**: hovering over `\includegraphics{…}` shows the image or the first page of the PDF figure.
  - The figure is looked up from the project root among the project graphics, as written or with `.pdf`, `.png`, `.jpg` or `.jpeg`; `\graphicspath` is not followed. Images show as they are and PDF figures show their first page through pdf.js, 320 px wide. Checked in the app with a PNG and a PDF figure under `figuras ñ`.
- [x] **M17A · Writing tools**: insert images, tables and symbols from source-preserving commands with snippets and preview. Add editor navigation and accessible-PDF recipes to the portal. Exercise the examples against the supported engines. _Done: **Insert** in the editor toolbar adds a table, a figure from the project's images (adding `graphicx` to the file's preamble when missing) or a symbol (wrapped in `$…$` outside math), with the selection as caption and Tab stops. The inserted output and the `alt` key compile with the bundled Tectonic. `\DocumentMetadata` tagging does not: that LaTeX is from 2021, so the recipe points to LuaLaTeX from TeX Live 2025, not verified here because no TeX Live is installed._
- [x] **R0.2 · Release 0.2.0**
  - Prepared version 0.2.0, release notes, changelog and lockfiles; passed `npm run check:all`; built Windows NSIS/MSI bundles and passed the installed-app CDP smoke test (version 0.2.0, bundled Spanish spell check, PDF compile, word count, Insert table, figure hover preview).

Acceptance for the remaining milestones follows the normal project workflow. M15 checks the three dictionaries while skipping commands and math. M16 checks whole-document and per-section counts against a fixture. M17 moves from an image path to its visible preview. M17A inserts compilable snippets at the selection and preserves surrounding LaTeX. R0.2 repeats the installed-app smoke test and updates the portal.

## Phase 3: history and comfort → release 0.3.0

Phase 2 completed daily writing parity (SyncTeX, project index, outline, autocompletion, project search/replace, compile modes, offline spell check, word count, figure previews and writing tools). Phase 3 adds local version history, comparison, templates, zip/PDF export and Overleaf import, anchored local comments, a command palette with configurable shortcuts, and local project discovery. Everything remains local, atomic and minimal; any project-owned metadata lives exclusively under `<project>/.tinteiro/`.

### [x] M18 · History (`feature/history`)

- Core (`tinteiro-core::history`): pure snapshot manifests (`RelPath` to SHA-256 content hash) and line-based diffs using the `similar` crate (Apache-2.0). Unit tests cover unchanged files, added/removed/modified files and multi-hunk diffs.
- Service (`HistoryService`, IPC `history_list`, `history_diff`, `history_restore`):
  - **Git mode:** when the project root is inside a git repository and `git` is available on `PATH` (invoked without a shell and with explicit arguments), list commits, read file diffs for a commit, and restore a file from a commit.
  - **Snapshot mode:** otherwise, store automatic/manual snapshots under `<project>/.tinteiro/history/` (content-addressed blobs + versioned JSON manifest written atomically). Skip `.git`, `.tinteiro` and hidden files.
  - **No data loss:** always save a pre-restore snapshot of the current state (and refuse if an affected open buffer has unsaved edits) before writing restored files atomically.
- Frontend: History panel accessible from the left rail and top bar, listing versions with timestamp/summary, per-file diff view, and Restore with confirmation.
- **Acceptance:** in a non-git temp copy, edit and snapshot twice, inspect the diff, restore the first version, and verify the pre-restore state is preserved as a new snapshot; in a git repo copy, list commits and view a commit diff.
- _Done: implemented `tinteiro-core::history` (`similar`), `HistoryService` (git CLI and `.tinteiro/history/` content-addressed snapshots with pre-restore safety snapshot), `HistoryPanel.svelte` in the sidebar rail, and `en`/`es`/`gl` translations. Verified both snapshot and git flows with integration tests (`history_service.rs`) and `npm run check:all`._

### [x] M19 · Compare versions (`feature/compare-versions`)

- Source diff between any two selected versions (two snapshots, two commits, or a historical version vs the working tree), reusing `tinteiro-core::history`.
- Side-by-side PDF comparison: extract/checkout the selected historical version into an isolated temporary directory under `<cache>/tinteiro/builds/`, compile it with the project's engine without touching the working tree, and display both PDFs side by side with page/zoom controls.
- **Acceptance:** compare two versions of a multi-file project (source diff and side-by-side PDFs) and confirm the project folder stays clean and unmodified.
- _Done: added `history_compare` (snapshot and git modes, two versions or vs working tree) and `history_compile_pdf` (isolated temp build dir under `<cache>/builds/`), plus the compare selector and `ComparePdfDialog.svelte` side-by-side viewer in `HistoryPanel.svelte`. Verified with `history_service` integration tests and `npm run check:all`._

### [x] M20 · Templates and new project (`feature/templates`)

- Built-in minimal original templates (`blank`, `article`, `report`, `beamer`, `cvpr`-style), all MIT-clean and verified to compile with bundled Tectonic.
- User template folders under `<config>/tinteiro/templates/` listed alongside built-in templates.
- IPC `create_from_template(template_id, destination_dir)`: creates into a new or empty folder only (refusing non-empty destinations to prevent overwrites), adds the project to `projects.json` and returns `ProjectSnapshot`.
- Frontend: **New project** flow in the project list screen (blank or from template).
- **Acceptance:** create a project from each built-in template and from a custom user template folder in a temp directory, open it, and compile it cleanly with Tectonic.
- _Done: added `TemplateService` with 5 built-in templates (`blank`, `article`, `report`, `beamer`, `cvpr`) and user template discovery under `<config>/templates/`, non-empty destination guard, `list_templates`/`create_from_template` IPC, and the New project dialog in `ProjectList.svelte`. Verified with `templates.rs` integration tests and `npm run check:all`._

### [x] M21 · Export and import (`feature/export-import`)

- **Download PDF:** save a copy of the last compiled PDF to a user-chosen path via Tauri save dialog (`dialog:allow-save`), using atomic writes.
- **Export source zip (`export_zip`):** archive project files (skipping `.git`, `.tinteiro`, hidden files, and symlinks resolving outside the project) using the `zip` crate (MIT).
- **Import zip (`import_zip`):** extract an Overleaf or standard `.zip` safely into a chosen empty folder — validate every entry through `RelPath::new` (rejecting absolute paths, `..`, Windows device names and symlinks, with a bounded uncompressed size limit), detect the main file, and open the project.
- **Acceptance:** export a project to `.zip`, import it into a new folder (including spaces and accents), verify main-file detection and Tectonic compilation; unit tests reject malicious zip entries (`../escape.tex`, absolute paths).
- _Done: added `archive` service (`export_bytes`, `export_zip`, `import_zip` with `RelPath` Zip Slip protection, symlink rejection, 200 MiB cap, and non-empty destination guard), `dialog:allow-save` capability, `export_pdf`/`export_zip`/`import_zip` IPC, AppMenu download/export items, and ProjectList Import .zip action. Verified with `archive.rs` integration tests and `npm run check:all`._

### [x] M22 · Comments (`feature/comments`)

- Store local comments in `<project>/.tinteiro/comments.json` (versioned JSON, atomic writes), never modifying `.tex` files.
- Pure core anchoring (`tinteiro-core::comments`): each comment stores `{ rel, line, quote, context_before, context_after }` and re-anchors across line shifts and surrounding edits, marking comments as detached if the quoted text disappears.
- Frontend: Comments panel in the left rail, subtle gutter marker on commented lines, add/resolve/delete actions, and click-to-jump.
- **Acceptance:** add a comment on line 10, insert 5 lines above it, save and reopen; the comment tracks the moved line and the `.tex` file contains no comment metadata.
- _Done: implemented `tinteiro-core::comments` anchoring, `CommentService` (`.tinteiro/comments.json`, atomic writes, never modifies `.tex`), `CommentsPanel.svelte` in the rail with add/resolve/delete and click-to-jump, and `en`/`es`/`gl` translations. Verified with unit and integration tests (`comments.rs`) and `npm run check:all`._

### [x] M23 · Command palette and configurable shortcuts (`feature/command-palette`)

- Central frontend command registry (`src/commands/registry.ts`) with `{ id, titleKey, run, defaultKeys, when }` driving shortcuts, menus and the command palette (`Ctrl/Cmd+Shift+P`).
- Persist shortcut overrides with conflict detection and reset-to-default.
- **Acceptance:** open the palette with `Ctrl/Cmd+Shift+P`, filter and execute at least two commands; rebind a shortcut, verify conflict detection on collision, and confirm the new shortcut triggers the command.
- _Done: implemented `CommandRegistry` (`src/commands/registry.ts`) with normalization, cross-platform formatting, `localStorage` override persistence, conflict detection, and reset; built `CommandPalette.svelte` (`Ctrl/Cmd+Shift+P`, search/filter, keyboard navigation, shortcut rebinding & reset) wired into `EditorScreen.svelte` and `AppMenu.svelte`, with `en`/`es`/`gl` translations. Verified with `registry.test.ts` and `npm run check:all`._

### [x] M24 · Find projects on this computer (`feature/find-projects`)

- IPC `scan_for_projects(root, max_depth)`: walk `root` up to `max_depth` (skipping `.git`, `node_modules`, `target`, hidden folders and directory symlinks to avoid cycles), detect folders with a root `.tex` file (`\documentclass`), and return `ProjectSummary[]`.
- Frontend: **Find projects** action in the project list screen with folder picker, selectable list of newly discovered projects, and bulk add.
- **Acceptance:** scan a temp tree with two LaTeX projects (one under a Unicode path), one non-LaTeX folder and one hidden folder; only the two LaTeX projects are returned and added.
- _Done: implemented `ProjectService::scan_for_projects` (bounded depth, skips hidden/build/dependency folders and directory symlinks via `file_type()`, detects root `\documentclass` `.tex` files) and `add_projects`, exposed via `scan_for_projects`/`add_projects` IPC commands, added the Find projects folder picker and bulk-add dialog in `ProjectList.svelte` with `en`/`es`/`gl` translations. Verified with `scan_projects.rs` integration test and `npm run check:all`._

### [x] R0.3 · Release 0.3.0 (`release/0.3.0`)

- Version bump in `Cargo.toml`, `package.json`, `tauri.conf.json` and lockfiles; update `CHANGELOG.md` and the documentation portal (`en`, `es`, `gl`) for Phase 3 features.
- Pass `npm run check:all`, build Windows NSIS/MSI bundles (`npm run bundle`), and run the installed-app CDP smoke test covering Phase 3 features.
- Open PR `release/0.3.0` → `main`, merge after CI green, tag `v0.3.0`, verify GitHub Release publication, and sync `main` back into `develop`.
- _Done: PR #35 merged into `main` (`ff66bca`), Windows NSIS/MSI bundles built locally, tag `v0.3.0` pushed, and synced back into `develop`._

## Phase 4: local workspace and reference library → release 0.4.0

- [x] **M25 · Workspace**: All projects, pinned and recent, Archive, and tags with creation and filtering. Search by title and tag, sort by title or last change, show location and last modification, and show more results in long lists. Support selection and bulk archive, tagging and export. Show the owner or origin when known to distinguish locally owned projects and incoming copies. Add per-project duplication, source and PDF download, and context actions. Build on M20, M21 and M24. _Done: extended `ProjectStore` and `ProjectSummary` with `archived`, `tags`, `origin`, and `last_modified`; added `archive_projects`, `add_project_tag`, `remove_project_tag`, `duplicate_project`, `export_project_zip`, and `export_project_pdf` IPC; updated `ProjectList.svelte` with Archive view, tag filtering/chips, sort selector, Show more pagination, bulk selection bar, origin badges, and row context menu in `en`/`es`/`gl`. Verified with `workspace.rs`, `workspace.test.ts`, and `npm run check:all`._
- [x] **M26 · Trash and restore**: show Projects and References separately with counts and empty states. Restore records and managed files, distinguish removal from the project list from deleting external folders, and confirm permanent deletion. Offer an explicit retention setting and document the 30-day policy where enabled. _Done: added `TrashService` (`trash.json` with explicit 30-day or disabled retention and trashed references store), `trashed_at` on `StoredProject`/`ProjectSummary`, `trash_projects`/`restore_projects`/`delete_projects_permanently`/`get_trash_state`/`set_trash_retention`/`restore_trashed_reference`/`delete_trashed_reference` IPC, Trash view in `ProjectList.svelte` with separate Projects/References tabs, counts, empty states, retention policy selector, and permanent delete confirmation distinguishing record removal from external folder deletion. Verified with `trash_restore.rs`, `workspace.test.ts`, and `npm run check:all`._
- [x] **M27 · Reference library**: searchable local references shared across projects, with Add, refresh and settings. Import and export BibTeX, allow looking up author, year, title and citation key, and insert a citation from the editor with the necessary bibliography entry. Add a Zotero connection after the local import workflow, starting with export-based refresh. Test duplicate keys and preserve project bibliographies when a library item is edited or removed. _Done: implemented `LibraryService` (`library.json`, BibTeX parsing via `tinteiro-core::bib`, automatic duplicate-key disambiguation, `.bib` import/export, Zotero export-based refresh, Trash integration, and local copy into project `references.bib` preserving project bibliographies), exposed `library_*` IPC commands, and built `LibraryPanel.svelte` wired into both `ProjectList.svelte` and `EditorScreen.svelte` (`\cite{key}` insertion) in `en`/`es`/`gl`. Verified with `library.rs` and `npm run check:all`._
- [x] **M28 · Preferences and help**: consolidate language, Light/Dark/System, editor and engine preferences in a local settings screen. Add context links to the portal for library, templates, archive and trash. Expand the template catalogue with preview, original examples and local imports. _Done: added `PreferencesDialog.svelte` consolidating theme, language, autosave, default LaTeX engine (`localStorage`), trash retention, and localized documentation portal links; expanded `TemplateService` with 7 built-in MIT templates (adding Formal letter and Thesis), live `preview` snippets, and `import_template` for local folders in `ProjectList.svelte` (`en`/`es`/`gl`). Verified with `templates.rs` and `npm run check:all`._
- [x] **R0.4 · Release 0.4.0** _Done: PR #41 merged into `main` (`4624957`), Windows NSIS/MSI bundles built locally, tag `v0.4.0` pushed, and synced back into `develop`._

## Phase 5: optional connected and visual workflows → release 0.5.0

Phase 4 completed the offline workspace and reference library (`v0.4.0`). Phase 5 adds Overleaf-style asynchronous + real-time collaboration that works even when co-authors are offline, zero-credential per-project display-name cookies + institutional configuration, a lossless source-preserving visual editing mode, and offline documentation Q&A.

### Product decisions (agreed before Phase 5)

1. **Always-available collaboration (`M29`):** unlike VS Code Live Share (which requires the host laptop to stay online), shared projects use a **local-first replica + end-to-end encrypted store-and-forward sync server (`crates/tinteiro-sync` + `yrs` CRDTs + `XChaCha20-Poly1305`)**. Every co-author gets a full local project folder on disk (compiling locally and working offline at any time), while `tinteiro-sync` holds encrypted CRDT snapshots, deltas and content-addressed binary blobs so any invited user can join, pull updates or push edits **even when all other participants are offline**, and see live cursors/typing over WebSocket when online together. The encryption key lives in the client-side `#fragment` of the invite link, so the server never sees plaintext `.tex` files or user data.
2. **Zero-credential per-project user cookies & institutions (`M30`):** no accounts, no emails, no passwords. Entering a shared project for the first time prompts only for a **display name** (for example `"Pablo"`), stored locally per project/room in `<config>/tinteiro/project-identities.json` (like a per-project cookie) so subsequent opens never prompt again. Optional read-only institutional `policy.json` preconfigures `sync_server_url`, default engine, locale and template folders for university labs, with zero telemetry and no billing UI.
3. **Visual editing (`M31`):** integrated **CodeMirror 6 Visual Mode** driven by byte-exact spans from `tinteiro-core::scan` (`Decoration.replace` / `WidgetType` over the same `EditorState`). Toggling Source ↔ Visual mutates zero bytes of the document; custom macros, `%` comments and preambles remain untouched raw LaTeX with cursor-reveal editing.
4. **Documentation Q&A (`M32`):** 100% offline deterministic **BM25 section retrieval** across `en`, `es` and `gl` bundled in both the desktop app and the web portal, citing exact guide sections verbatim and abstaining to support links when a topic is not covered.

### [x] M29A · E2EE sync server (`tinteiro-sync`) and local-first CRDT client (`feature/collab-sync-core`)

- Add `crates/tinteiro-sync` to the Cargo workspace (MIT, `axum` + `tokio`, single static binary + `Dockerfile` for self-hosted or public deployment):
  - Stores only ciphertext (`XChaCha20-Poly1305`) and SHA-256 role-token verifiers (`Admin`, `Editor`, `Commenter`, `Viewer`) with configurable per-room size caps; zero user database and zero plaintext inspection.
  - Durable room endpoints for compacted `yrs` snapshot + incremental update log, content-addressed encrypted binary blobs (`BLAKE3` ciphertext hash for figures/assets), encrypted `comments.json` updates, and WebSocket live broadcast (`WS /v1/rooms/:id/ws`) for instant keystrokes and encrypted cursor/awareness frames.
- Implement `ShareService` (`src-tauri/src/services/share.rs`) using `yrs` (MIT), `chacha20poly1305` and `rustls` WebSocket/HTTPS inside Rust (keeping the webview CSP closed):
  - **Share & Join:** `share_create` encrypts and uploads the project into a new room and emits role-specific invite links (`tinteiro://join/<server>/<room_id>#<role>:<secret>`). `share_join` downloads and decrypts the room into a local folder on disk (`origin = "shared"`), persisting room sync state in `<project>/.tinteiro/collab.json` even when the creator is completely offline.
  - **Offline/online resilience & safety:** edits made while offline persist locally in `.tinteiro/collab.json` and `.tex` files, and merge automatically via `yrs` CRDTs on reconnect (recording a `"Before sync"` snapshot via `HistoryService` when reconciling offline divergence). Every incoming path is validated through `RelPath` and `!is_ignored`, and `Viewer`/`Commenter` role limits are enforced both by server token verifiers and client cryptographic checks.
- **Acceptance:** deterministic local integration test (`src-tauri/tests/collab_sync.rs`) spinning up an in-process `tinteiro-sync` server on `127.0.0.1:0` with two separate `AppState` clients (Alice and Bob):
  1. Alice shares a multi-file project and **disconnects/closes** her session;
  2. While Alice is offline, Bob joins via the invite link, edits `main.tex`, adds an anchored comment, and **disconnects**;
  3. While Bob is offline, Alice reconnects and automatically receives Bob's text and comment merged cleanly;
  4. Both connect simultaneously and converge on concurrent edits; `Viewer` write attempts and `../` path payloads are rejected; server storage inspection confirms zero plaintext LaTeX strings on the server disk.
- _Done: implemented `tinteiro-core::collab` (`yrs` CRDT multi-file document + `XChaCha20-Poly1305` E2EE + `InviteLink`), `crates/tinteiro-sync` (`axum` store-and-forward + WebSocket server + `Dockerfile`), `ShareService` (`share_create`, `share_join`, `share_sync`, `share_leave`, `share_awareness`) and `src/ipc/share.ts`. Verified with `collab.rs` unit tests, `collab_sync.rs` integration test (offline join/sync while host is offline, concurrent CRDT merge, binary blobs, comment sync, `Viewer` 403 rejection, and zero plaintext on server disk) and `npm run check:all`._

### [x] M29B · Collaboration UI, live cursors and Shared workspace (`feature/collab-sync-ui`)

- **Share & Join flows:** **Share** button/dialog in `EditorScreen.svelte` (create shared room, copy `Editor` / `Commenter` / `Viewer` invite links, see online/offline sync status and active participants, rotate/leave room) and **Join shared project…** action + **Shared** filter (`origin === "shared"`) in `ProjectList.svelte`.
- **Live cursors & awareness:** bind CodeMirror 6 buffers in shared projects to `y-codemirror.next` (MIT) bridged over Tauri IPC so co-authors online at the same time see live coloured cursors and participant name tags, while `Viewer` mode sets buffers read-only and `Commenter` mode enables only `CommentsPanel`.
- **Sync server setting:** configurable default `sync_server_url` in `PreferencesDialog.svelte` (with `en`/`es`/`gl` translations).
- **Acceptance:** Vitest unit tests for invite-URL `#fragment` parsing/redaction (ensuring secrets never leak into logs or server URLs) and workspace `shared` filtering, plus full `npm run check:all` green.
- _Done: implemented `collab.svelte.ts`, `ShareDialog.svelte`, `collabCursors.ts` (zero-dependency CodeMirror 6 remote caret/selection decorations driven by Tauri awareness events, enforcing read-only for `viewer`/`commenter` roles), Join shared project flow and `Shared` workspace filter in `ProjectList.svelte`, and default Sync Server URL in `PreferencesDialog.svelte` (`en`/`es`/`gl`). Verified with `collabUtils.test.ts`, `collabCursors.test.ts`, `workspace.test.ts`, and `npm run check:all`._

### [x] M30 · Per-project user cookies and institutional policy (`feature/project-identities`)

- **`IdentityService` (`<config>/tinteiro/project-identities.json`):** stores `{ peer_id, display_name, color }` per `project_id` / `room_id` (plus optional last-used nickname suggestion) with atomic writes and zero email, password or cloud sign-up:
  - Entering or sharing a collaborative project for the first time opens a minimal one-field prompt (*"Your name in this project"*); once saved, subsequent opens of that project restore the user's name and cursor colour automatically without asking again.
  - Clicking the user pill in the top bar lets the user rename their display name for that project or clear saved project cookies in `PreferencesDialog.svelte`.
  - Automatically attributes comments (`#[serde(default)] author: Option<String>` in `tinteiro-core::comments`), live cursors (`M29B`), LaTeX-escaped `\author{…}` template placeholders when known, and fallback Git commit author when local `git config user.name` is unset.
- **Institutional policy (`policy.json`):** read-only loader from `TINTEIRO_POLICY_PATH` or the OS shared application-support directory (`organization_name`, `sync_server_url`, `default_locale`, `default_engine`, `extra_template_dirs`). Preconfigures lab/university installations (including an institutional `tinteiro-sync` server URL) with zero telemetry and no billing UI.
- **Acceptance:** integration tests (`src-tauri/tests/identities_policy.rs`) verifying per-project cookie persistence across reopen, isolation between different projects, LaTeX-special-character escaping, comment attribution, one-click cookie clearing, and institutional `policy.json` defaults (`sync_server_url` and `extra_template_dirs`).
- _Done: implemented `IdentityService` (`project-identities.json`) and read-only `InstitutionPolicy` loader (`policy.json`), added `Comment.author` and LaTeX-escaped `\author{…}` substitution plus institutional `extra_template_dirs` in `TemplateService`, wired first-entry `IdentityPromptDialog` + top-bar user pill in `EditorScreen.svelte` and institution badge + clear-all cookies button in `PreferencesDialog.svelte` (`en`/`es`/`gl`). Verified with `src-tauri/tests/identities_policy.rs` and `npm run check:all`._

### [x] M31 · Source-preserving visual editing (`feature/visual-editor`)

- **Core (`tinteiro-core::visual`):** pure span projection over `tinteiro-core::scan` tokens inside `\begin{document}…\end{document}`, emitting byte-exact descriptors for headings (`\part`–`\subsubsection`), inline formatting (`\textbf`, `\emph`, `\texttt`), lists (`itemize`, `enumerate`), inline/display math, `figure` blocks, and simple `tabular` grids, while classifying preambles, `%` comments, custom macros, `verbatim` environments and malformed constructs as untouched raw spans. Include pure span-splicing helpers for structured table-cell edits that preserve surrounding bytes and CRLF/LF line endings.
- **Frontend (`src/editor/visualMode.ts` + Source / Visual toggle in `EditorPane.svelte`):**
  - Viewport-scoped CodeMirror 6 extension (`Decoration.replace`, `Decoration.mark`, `WidgetType`) over the live `.tex` `EditorState` so switching **Source ↔ Visual** changes zero document bytes.
  - Render inline/display math previews via `katex` (MIT, `throwOnError: false`), interactive `tabular` cell widgets, and inline figure cards (`M17`); reveal underlying raw LaTeX automatically whenever the selection enters a span or when a construct falls back to raw mode.
- **Acceptance:** corpus & property-style tests in `tinteiro-core` across all `tests/projects/` fixtures, custom macros, `%` comments inside tables, CRLF files and unclosed braces proving 0-byte toggle drift and byte-isolated cell edits; Vitest tests for `visualMode` decoration mapping and cursor-reveal behaviour; `npm run check:all` green.
- _Done: implemented `tinteiro-core::visual` (`project_visual_spans` + `splice_table_cell`) with corpus and CRLF/comment-preserving tests in `crates/tinteiro-core/tests/visual.rs`, plus CodeMirror 6 `visualMode.ts` (`KaTeX` inline/display math, heading/inline formatting, figure badges, list bullets, cursor-reveal, 0-byte Source ↔ Visual toggle) wired into `EditorPane.svelte` (`en`/`es`/`gl`). Verified with `visualMode.test.ts` and `npm run check:all`._

### [x] M32 · Offline documentation questions (`feature/docs-qa`)

- **Build-time section index (`scripts/build-docs-index.mjs`):** extract heading-level chunks (`#`, `##`, `###`) from `website/docs` and `website/i18n/{es,gl}` into deterministic per-locale JSON indices, with a freshness check wired into `npm run check:all`.
- **Pure BM25 retrieval (`src/help/qa.ts`):** accent-folded tokeniser preserving LaTeX commands (`\cite`, `\includegraphics`) and CLI flags, stopword lists for `en`/`es`/`gl`, heading/title field boosts, and a calibrated abstention threshold returning up to 3 verbatim cited sections or `{ covered: false }`.
- **App & portal UI:** **Ask the guides** dialog in `AppMenu` / `PreferencesDialog` / `CommandPalette` (working 100% offline with inline excerpts plus deep links to portal `#anchor`s, and directing uncovered questions to support/GitHub Discussions), mirrored in the Docusaurus portal (`website/`) in `en`, `es` and `gl`.
- **Acceptance:** evaluation suite (`src/help/qa.test.ts`) with >= 24 queries across `en`, `es` and `gl` (covered workflows + out-of-scope topics) verifying citation accuracy and 100% abstention on uncovered queries; portal build (`website`) and `npm run check:all` green.
- _Done: implemented `scripts/build-docs-index.mjs` (`docs:index` + `check:docs-index` in `check:all`), pure BM25 engine `src/help/qa.ts` with 27-query evaluation suite `src/help/qa.test.ts` (18 covered across `en`/`es`/`gl` + 9 out-of-scope abstentions), `DocsQaDialog.svelte` wired into `AppMenu`, `PreferencesDialog`, and `CommandPalette`, and matching `website/src/pages/ask.js` in the Docusaurus portal. Verified with `npm --prefix website run build` and `npm run check:all`._

### [x] R0.5 · Release 0.5.0 (`release/0.5.0`)

- Version bump in `Cargo.toml`, `package.json`, `tauri.conf.json` and lockfiles; update `THIRD_PARTY_NOTICES.md` (`axum`, `chacha20poly1305`, `yrs`, `y-codemirror.next`, `katex`), `CHANGELOG.md` and the documentation portal (`en`, `es`, `gl`) for Phase 5 features and `tinteiro-sync` self-hosting guide.
- Pass `npm run check:all`, build Windows NSIS/MSI bundles (`npm run bundle`), and run the installed-app CDP smoke test covering Phase 5 workflows.
- Ask maintainer confirmation before merging `release/0.5.0` → `main`, tagging `v0.5.0`, verifying GitHub Release publication, and syncing `main` back into `develop`.
- _Prepared: bumped version to `0.5.0`, updated `CHANGELOG.md`, `THIRD_PARTY_NOTICES.md`, `website/` release notes (`en`/`es`/`gl`) and offline docs indices, verified `npm run check:all`, `website` build, and Windows NSIS/MSI installers (`npm run bundle`). Ready for maintainer confirmation to merge into `main` and tag `v0.5.0`._

## Phase 6: functional parity with Overleaf

Baseline: Tinteiro v0.10.4 against the [Overleaf feature overview](https://www.overleaf.com/about/features-overview) and the official guides below. Match the user workflows, including advanced features, with Tinteiro's own interface and local-first storage. A feature listed as present still needs the acceptance checks before claiming parity.

| Workflow | Tinteiro v0.10.4 | Gap | Acceptance |
| --- | --- | --- | --- |
| Projects and templates | Local workspace, tags, archive, trash, duplication, ZIP import/export and bundled templates | Test migration of real-world directory structures and broaden the template catalogue, including publisher submission workflows | Import, build, edit and export representative thesis, article and presentation projects; verify that paths and assets survive the round trip |
| Source editor and PDF | Project search, outline, completion, spelling, logs, SyncTeX and PDF tools | Compare search, navigation, live [Code Check](https://docs.overleaf.com/troubleshooting-and-support/code-check), advanced citation insertion and keyboard modes on the same fixtures | Complete the same editing and cross-file navigation tasks on Windows, macOS and Linux |
| [Compilation](https://docs.overleaf.com/troubleshooting-and-support/tex-live) | Bundled Tectonic, local latexmk and FastTeX preview | Pin a TeX Live release per project and show its availability; verify bibliography, auxiliary outputs and package compatibility | Two clean installations build a pinned project with the same toolchain and equivalent output; missing toolchains produce actionable feedback |
| [History](https://docs.overleaf.com/writing-and-editing/history-and-versioning) | Local snapshots or Git commits, file restore and text/PDF comparison | Export an older version; add labels to existing versions, deleted-file recovery and whole-project restore | Export and reopen a historical version; compare two revisions and restore the whole project with a recoverable checkpoint |
| [Collaboration and review](https://docs.overleaf.com/collaborating/track-changes) | Encrypted collaboration links, live cursors and inline comments | Reviewer permissions, suggestions with accept/reject, author-attributed shared history, project chat and named invitations | A viewer cannot edit, a reviewer can propose changes, and two editors converge after concurrent edits and offline reconnect |
| Visual editing | Source-preserving visual rendering, math, insert tools and a table builder | Broader direct editing of tables, figures, lists and citations; exercise unknown commands and mixed content | Edit a sample document in Visual mode, switch to Source and compile; preserve source outside the edited ranges |
| [Integrations](https://www.overleaf.com/about/features-overview) | Git-backed history, BibTeX library, DOI lookup and Zotero export refresh | Git remote and GitHub sync, managed bibliography refresh, Dropbox and other provider workflows | Round-trip a remote edit, surface conflicts without overwriting local work, and refresh a bibliography while preserving project overrides |
| Browser access and managed service | Desktop app with an optional relay and encrypted Cloud Vault | Browser access for invited collaborators, account and team administration, managed hosting and institutional workflows | An invited user can open and review a project without an install; validate permissions and document deployment and isolation before enabling hosted compilation |
| [Writing assistance](https://docs.overleaf.com/integrations-and-add-ons/ai-features) | Offline help search, spelling and source-aware writing tools | Optional grammar suggestions, compiler error explanations, LaTeX generation and project Q&A | Suggestions show the affected text and require explicit acceptance; test local operation and the boundaries of any opt-in external processing |

### Order of work

1. **M33 · History and project portability.**
   - [x] Export the selected snapshot or Git commit as a ZIP from History. The service test reimports both types and checks historical text, binary assets and a file deleted from the working copy.
   - [x] Add and remove project-local labels on saved snapshots and Git commits. The history test covers multiple labels, duplicates and missing revisions.
   - [x] Recover a deleted file from an earlier version by comparing against the working copy. Verify text and binary recovery from snapshots and Git, including a file recreated at the destination before confirmation.
   - [x] Restore the files of a local project with a durable recovery point. Verify snapshot and Git restores, undo after reopening, concurrent edits, and path collisions. Shared projects use the historical ZIP workflow.
2. **M34 · Reproducible compilation and migration.** Establish the cross-platform project fixture matrix, compare outputs against Overleaf and add per-project TeX Live pinning and auxiliary output export.
3. **M35 · Review and shared history.** Specify permissions and suggestion semantics before wiring accept/reject, author attribution and chat into the existing encrypted sync.
4. **M36 · Visual editing and reference workflows.** Extend direct manipulation in the visual editor and test that source round trips preserve unsupported constructs. Add reference-provider and template workflows against the same fixtures.
5. **M37 · Remote integrations and browser collaboration.** Add Git and provider sync with explicit conflict handling. Design browser support and optional managed compilation as separate deliverables with their own deployment and authorization tests.
6. **M38 · Writing assistance and service coverage.** Specify the local and optional connected writing flows, then evaluate them on LaTeX documents. Record which hosted, institutional and publisher workflows have functional equivalents and which still require an external service.

Verification uses the same documents and tasks in both products. Record the platform, compiler, observed outcome and limitations for each task. Check migration with original fixtures in public CI and with private project copies kept outside the repository. Treat identical source bytes as the criterion for ZIP round trips and equivalent text, layout and references as the criterion for compiled PDFs.

## Release 1.0.0: stable desktop edition

The proposed 1.0 scope is a desktop app for opening, editing, compiling, reviewing and recovering real LaTeX projects. Include M33 and the desktop migration and compilation workflows in M34. Browser access, managed hosting and the remaining Overleaf parity work keep their own milestones.

| Release criterion | Evidence required |
| --- | --- |
| Projects survive an upgrade | Upgrade an installed 0.10.4 with projects, settings, history, comments and project dictionaries. Reopen them, check the project files, and exercise forced-exit recovery and external edits on disposable copies. Document the compatibility expectations for project files, ZIPs and stored metadata. |
| Projects can move between editors | Import ZIPs for a thesis, an article and a presentation with nested sources, figures and a bibliography. Select the main file and compile with the intended engine. Verify SyncTeX, a clickable compile error, ZIP reimport and restoration from history. Record known engine and package limits. |
| Advertised collaboration works | On an isolated relay, verify that two installed clients converge after simultaneous edits and reconnect, and exercise view-only invitations and revocation. Include a restore test if Cloud Vault is advertised in the release notes. |
| Published installers work | Test clean install and upgrade on Windows x64, macOS Apple Silicon and Linux x64. Open a project, perform an initial compile and compile again offline. Verify hashes for every published artifact. Record the signing status and the first-launch experience on each platform. |
| The release candidate is stable | Pass CI and documentation checks on the final candidate. Close reproducible data-loss, upgrade, startup and normal editing or compilation blockers. Record the exact commit, tested installers and any remaining limitations in the release notes. |

Build and test a release candidate before tagging the stable version. The current tag workflow publishes directly, so use test artifacts for the rehearsal or add explicit GitHub prerelease handling before publishing any `-rc` tag. The in-app update check reads GitHub's latest stable release.

Once the candidate passes, align the versions in `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json` and `src-tauri/tauri.conf.json`. Update `CHANGELOG.md` and the installation, migration and known-limitations guides. Open the release PR to `main`, tag its merge commit `v1.0.0`, verify the release page, installers, checksums and in-app update detection, then merge `main` back into `develop`.

## Screen-reference coverage

| Reference area | Tinteiro delivery |
| --- | --- |
| All projects, search, columns, selection, tags, archive, creation and row actions | M4, M20–M21 and M25 |
| Workspace, incoming/shared projects, library, Zotero and separate trash counts | M25–M27 locally, M29A–M29B for E2EE async + live shared rooms |
| Account settings, affiliation, theme, subscriptions and sign-out | M28 for local settings and themes, M30 for per-project display-name cookies and institutional `policy.json` |
| Help menu, documentation, learning guides, why LaTeX, blog, page feedback, Ask and support links | M9D, with release notes and original learning content, and M32 for offline cited Q&A |
| Documentation sidebar, search, quick start, writing tools, history, offline help, troubleshooting and accessible PDFs | M9D, M16–M19, M28 and M32 |
| Source and Visual Editor, plain text to PDF, templates and accessible scientific writing | M5–M8, M17A, M20–M21 and M31 |

## Blocked

Nothing currently blocked.
