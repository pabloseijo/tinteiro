// Generates the README charts as static SVGs in the Catppuccin Latte (light) and Mocha (dark)
// palettes used by the app (see src/styles/tokens.css). Run with `node scripts/build-readme-charts.mjs`.
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const outDir = join(root, "website", "static", "img", "readme");
mkdirSync(outDir, { recursive: true });

const THEMES = {
  light: {
    bg: "#eff1f5",
    panel: "#e6e9ef",
    border: "#ccd0da",
    borderStrong: "#bcc0cc",
    text: "#4c4f69",
    muted: "#5c5f77",
    faint: "#8c8fa1",
    accent: "#1e66f5",
    onAccent: "#ffffff",
    success: "#40a02b",
    warning: "#df8e1d",
    error: "#d20f39",
    info: "#209fb5",
    command: "#8839ef",
  },
  dark: {
    bg: "#1e1e2e",
    panel: "#181825",
    border: "#313244",
    borderStrong: "#45475a",
    text: "#cdd6f4",
    muted: "#a6adc8",
    faint: "#6c7086",
    accent: "#89b4fa",
    onAccent: "#11111b",
    success: "#a6e3a1",
    warning: "#f9e2af",
    error: "#f38ba8",
    info: "#74c7ec",
    command: "#cba6f7",
  },
};

const FONT = "-apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif";

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

function frame(t, w, h, title, desc, body) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-labelledby="t d" font-family="${FONT}">
<title id="t">${esc(title)}</title>
<desc id="d">${esc(desc)}</desc>
<rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="14" fill="${t.bg}" stroke="${t.border}"/>
${body}
</svg>
`;
}

// ---------------------------------------------------------------------------------------------
// Chart 1 + 2: capability matrix and the coverage score derived from it.
// 1 = yes, 0.5 = partial, 0 = no. Based on each project's public documentation; keep in sync with
// the README note and correct anything that becomes outdated.
// ---------------------------------------------------------------------------------------------
const TOOLS = ["Tinteiro", "Overleaf", "TeXstudio", "VS Code + LaTeX Workshop", "TeXworks"];
const ROWS = [
  ["Files stay on your disk", [1, 0, 1, 1, 1]],
  ["No account required", [1, 0, 1, 1, 1]],
  ["Works offline after setup", [1, 0, 1, 1, 1]],
  ["No compile-time limits", [1, 0.5, 1, 1, 1]],
  ["Nothing else to install", [1, 1, 0, 0, 0]],
  ["Real-time collaboration", [1, 1, 0, 0.5, 0]],
  ["End-to-end encrypted sharing", [1, 0, 0, 0, 0]],
  ["Visual (WYSIWYG-style) mode", [1, 1, 0, 0, 0]],
  ["Built-in PDF preview + SyncTeX", [1, 1, 1, 1, 1]],
  ["No telemetry by default", [1, 0, 1, 0, 1]],
  ["Open-source license", [1, 0.5, 1, 0.5, 1]],
  ["Native desktop app", [1, 0, 1, 1, 1]],
];

function mark(t, cx, cy, v) {
  if (v === 1) {
    return `<circle cx="${cx}" cy="${cy}" r="9" fill="${t.success}"/><path d="M${cx - 4.5} ${cy + 0.5} l3.2 3.2 l5.8 -6.6" fill="none" stroke="${t.onAccent}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`;
  }
  if (v === 0.5) {
    return `<circle cx="${cx}" cy="${cy}" r="8.5" fill="none" stroke="${t.warning}" stroke-width="2"/><path d="M${cx} ${cy - 8.5} A8.5 8.5 0 0 1 ${cx} ${cy + 8.5} Z" fill="${t.warning}"/>`;
  }
  return `<circle cx="${cx}" cy="${cy}" r="8.5" fill="none" stroke="${t.faint}" stroke-width="2"/><path d="M${cx - 3.5} ${cy - 3.5} l7 7 M${cx + 3.5} ${cy - 3.5} l-7 7" stroke="${t.faint}" stroke-width="2" stroke-linecap="round"/>`;
}

function matrix(t) {
  const w = 900;
  const labelW = 290;
  const colW = (w - labelW - 24) / TOOLS.length;
  const top = 96;
  const rowH = 38;
  const h = top + ROWS.length * rowH + 64;
  let b = `<text x="24" y="38" font-size="20" font-weight="700" fill="${t.text}">How Tinteiro compares</text>
<text x="24" y="60" font-size="13" fill="${t.muted}">Capability matrix based on each project's public documentation</text>`;
  b += `<rect x="${labelW + 0 * colW}" y="74" width="${colW}" height="${ROWS.length * rowH + 28}" rx="10" fill="${t.accent}" fill-opacity="0.14"/>`;
  TOOLS.forEach((name, i) => {
    const cx = labelW + i * colW + colW / 2;
    const lines = name === "VS Code + LaTeX Workshop" ? ["VS Code +", "LaTeX Workshop"] : [name];
    lines.forEach((ln, j) => {
      const y = lines.length === 1 ? 98 : 90 + j * 15;
      b += `<text x="${cx}" y="${y}" font-size="13" font-weight="${i === 0 ? 700 : 600}" text-anchor="middle" fill="${i === 0 ? t.accent : t.muted}">${esc(ln)}</text>`;
    });
  });
  ROWS.forEach(([label, vals], r) => {
    const y = top + 18 + r * rowH;
    if (r % 2 === 1) {
      b += `<rect x="12" y="${y - 12}" width="${w - 24}" height="${rowH}" rx="8" fill="${t.panel}" fill-opacity="0.55"/>`;
    }
    b += `<text x="24" y="${y + 12 - 2}" font-size="14" fill="${t.text}">${esc(label)}</text>`;
    vals.forEach((v, i) => {
      b += mark(t, labelW + i * colW + colW / 2, y + 7, v);
    });
  });
  const ly = h - 26;
  b += `${mark(t, 28, ly, 1)}<text x="44" y="${ly + 4}" font-size="12" fill="${t.muted}">Yes</text>`;
  b += `${mark(t, 96, ly, 0.5)}<text x="112" y="${ly + 4}" font-size="12" fill="${t.muted}">Partial or limited</text>`;
  b += `${mark(t, 250, ly, 0)}<text x="266" y="${ly + 4}" font-size="12" fill="${t.muted}">No</text>`;
  return frame(
    t,
    w,
    h,
    "Capability matrix: Tinteiro versus Overleaf, TeXstudio, VS Code with LaTeX Workshop and TeXworks",
    "A table of twelve capabilities showing yes, partial or no for each tool. Tinteiro covers all twelve.",
    b,
  );
}

function coverage(t) {
  const w = 900;
  const totals = TOOLS.map((name, i) => ({
    name,
    value: ROWS.reduce((acc, [, vals]) => acc + vals[i], 0),
  })).sort((a, b) => b.value - a.value);
  const max = ROWS.length;
  const labelW = 250;
  const barX = labelW + 16;
  const barMax = w - barX - 90;
  const top = 92;
  const rowH = 52;
  const h = top + totals.length * rowH + 40;
  let b = `<text x="24" y="38" font-size="20" font-weight="700" fill="${t.text}">Capabilities covered</text>
<text x="24" y="60" font-size="13" fill="${t.muted}">Yes counts 1, partial counts 0.5, out of ${max} capabilities in the matrix</text>`;
  totals.forEach((row, i) => {
    const y = top + i * rowH;
    const isT = row.name === "Tinteiro";
    const len = Math.max(6, (row.value / max) * barMax);
    b += `<text x="24" y="${y + 24}" font-size="14" font-weight="${isT ? 700 : 500}" fill="${isT ? t.accent : t.text}">${esc(row.name)}</text>`;
    b += `<rect x="${barX}" y="${y + 6}" width="${barMax}" height="26" rx="8" fill="${t.panel}"/>`;
    b += `<rect x="${barX}" y="${y + 6}" width="${len}" height="26" rx="8" fill="${isT ? t.accent : t.borderStrong}"/>`;
    b += `<text x="${barX + barMax + 14}" y="${y + 24}" font-size="14" font-weight="700" fill="${isT ? t.accent : t.muted}">${row.value % 1 === 0 ? row.value : row.value.toFixed(1)} / ${max}</text>`;
  });
  return frame(
    t,
    w,
    h,
    "Capabilities covered per tool",
    `Bar chart of the capability score out of ${max}: ${totals.map((r) => `${r.name} ${r.value}`).join(", ")}.`,
    b,
  );
}

// ---------------------------------------------------------------------------------------------
// Chart 3: performance budgets (design targets from docs/ARCHITECTURE.md).
// ---------------------------------------------------------------------------------------------
const BUDGETS = [
  ["< 1.5 s", "Cold start", "to the project list"],
  ["< 16 ms", "Typing latency", "per keystroke"],
  ["< 300 ms", "PDF swap", "after compile, 25 pages"],
  ["< 300 MB", "Idle memory", "with one project open"],
];

function budgets(t) {
  const w = 900;
  const h = 250;
  const gap = 16;
  const cardW = (w - 48 - gap * (BUDGETS.length - 1)) / BUDGETS.length;
  const accents = [t.accent, t.command, t.info, t.success];
  let b = `<text x="24" y="38" font-size="20" font-weight="700" fill="${t.text}">Built to feel instant</text>
<text x="24" y="60" font-size="13" fill="${t.muted}">Design budgets from docs/ARCHITECTURE.md, targeted on a mid-range laptop</text>`;
  BUDGETS.forEach(([big, title, sub], i) => {
    const x = 24 + i * (cardW + gap);
    b += `<rect x="${x}" y="84" width="${cardW}" height="140" rx="12" fill="${t.panel}" stroke="${t.border}"/>`;
    b += `<rect x="${x}" y="84" width="${cardW}" height="6" rx="3" fill="${accents[i]}"/>`;
    b += `<text x="${x + cardW / 2}" y="150" font-size="32" font-weight="800" text-anchor="middle" fill="${accents[i]}">${esc(big)}</text>`;
    b += `<text x="${x + cardW / 2}" y="180" font-size="15" font-weight="700" text-anchor="middle" fill="${t.text}">${esc(title)}</text>`;
    b += `<text x="${x + cardW / 2}" y="201" font-size="12" text-anchor="middle" fill="${t.muted}">${esc(sub)}</text>`;
  });
  return frame(
    t,
    w,
    h,
    "Tinteiro performance budgets",
    "Four design budgets: cold start under 1.5 seconds, typing latency under 16 milliseconds, PDF swap under 300 milliseconds and idle memory under 300 megabytes.",
    b,
  );
}

// ---------------------------------------------------------------------------------------------
// Chart 4: where your documents live.
// ---------------------------------------------------------------------------------------------
function dataflow(t) {
  const w = 900;
  const h = 330;
  const box = (x, y, bw, bh, label, sub, color) =>
    `<rect x="${x}" y="${y}" width="${bw}" height="${bh}" rx="10" fill="${t.panel}" stroke="${color}" stroke-width="2"/>` +
    `<text x="${x + bw / 2}" y="${y + bh / 2 - (sub ? 2 : -5)}" font-size="14" font-weight="700" text-anchor="middle" fill="${t.text}">${esc(label)}</text>` +
    (sub
      ? `<text x="${x + bw / 2}" y="${y + bh / 2 + 16}" font-size="11.5" text-anchor="middle" fill="${t.muted}">${esc(sub)}</text>`
      : "");
  const arrow = (x1, y1, x2, y2, color, dash = false) =>
    `<path d="M${x1} ${y1} L${x2} ${y2}" stroke="${color}" stroke-width="2.2" fill="none"${dash ? ' stroke-dasharray="6 5"' : ""} marker-end="url(#a${color.slice(1)})"/>`;
  const markers = [t.faint, t.accent, t.success]
    .map(
      (c) =>
        `<marker id="a${c.slice(1)}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 z" fill="${c}"/></marker>`,
    )
    .join("");
  let b = `<defs>${markers}</defs>
<text x="24" y="38" font-size="20" font-weight="700" fill="${t.text}">Where your documents live</text>
<text x="24" y="60" font-size="13" fill="${t.muted}">Local-first by design, collaboration is opt-in and encrypted on your device</text>`;

  // Left lane: cloud editor.
  b += `<text x="215" y="94" font-size="13" font-weight="700" text-anchor="middle" fill="${t.faint}">TYPICAL CLOUD EDITOR</text>`;
  b += box(40, 112, 150, 56, "You", "browser tab", t.faint);
  b += box(40, 232, 350, 64, "Vendor servers", "your files, compiles and history", t.error);
  b += arrow(115, 168, 115, 226, t.faint);
  b += arrow(140, 226, 140, 174, t.faint);
  b += `<text x="220" y="204" font-size="11.5" fill="${t.muted}">upload and edit</text>`;

  b += `<line x1="450" y1="84" x2="450" y2="${h - 24}" stroke="${t.border}" stroke-dasharray="4 5"/>`;

  // Right lane: Tinteiro.
  b += `<text x="675" y="94" font-size="13" font-weight="700" text-anchor="middle" fill="${t.accent}">TINTEIRO</text>`;
  b += box(480, 112, 160, 56, "You", "desktop app", t.accent);
  b += box(480, 232, 190, 64, "Your disk", "plain .tex folders", t.success);
  b += arrow(560, 168, 560, 226, t.success);
  b += box(704, 112, 170, 56, "Relay (optional)", "ciphertext only", t.border);
  b += arrow(640, 140, 698, 140, t.accent, true);
  b += `<text x="704" y="196" font-size="11.5" fill="${t.muted}">end-to-end encrypted</text>`;
  b += `<text x="704" y="214" font-size="11.5" fill="${t.muted}">keys never leave your devices</text>`;
  return frame(
    t,
    w,
    h,
    "Where your documents live: cloud editor versus Tinteiro",
    "In a typical cloud editor your files live on the vendor's servers. In Tinteiro they live on your disk, and the optional relay only handles encrypted data.",
    b,
  );
}

// ---------------------------------------------------------------------------------------------
// Chart 5: feature cards grid.
// ---------------------------------------------------------------------------------------------
const ICONS = {
  bolt: '<path d="M13 2 L4 14 h7 l-1 8 l9 -12 h-7 z"/>',
  pencil: '<path d="M4 20 l1 -5 L16 4 l4 4 L9 19 z M14 6 l4 4"/>',
  doc: '<path d="M6 3 h8 l4 4 v14 H6 z M14 3 v4 h4 M9 12 h6 M9 16 h6"/>',
  book: '<path d="M5 4 h13 v15 H7 a2 2 0 0 0 -2 2 z M5 4 v17 M9 8 h6"/>',
  lock: '<rect x="6" y="11" width="12" height="9" rx="2"/><path d="M8 11 V8 a4 4 0 0 1 8 0 v3"/>',
  grid: '<rect x="4" y="4" width="7" height="7" rx="1.5"/><rect x="13" y="4" width="7" height="7" rx="1.5"/><rect x="4" y="13" width="7" height="7" rx="1.5"/><rect x="13" y="13" width="7" height="7" rx="1.5"/>',
  folder:
    '<path d="M3 7 a2 2 0 0 1 2 -2 h4 l2 2 h8 a2 2 0 0 1 2 2 v9 a2 2 0 0 1 -2 2 H5 a2 2 0 0 1 -2 -2 z"/>',
  globe:
    '<circle cx="12" cy="12" r="9"/><path d="M3 12 h18 M12 3 a14 14 0 0 1 0 18 a14 14 0 0 1 0 -18"/>',
};

function features(t) {
  const w = 900;
  const cards = [
    ["bolt", t.accent, "Instant compile", "Bundled Tectonic, FastTeX preview, latexmk support"],
    ["pencil", t.command, "Source + Visual", "CodeMirror 6 with live KaTeX math rendering"],
    ["doc", t.info, "PDF reader", "SyncTeX jump, spreads, search and compare"],
    ["book", t.warning, "Reference library", "BibTeX, DOI import and Zotero sync"],
    ["lock", t.success, "E2EE collaboration", "Live CRDT editing, comments and encrypted vault"],
    ["grid", t.accent, "Templates", "MIT-licensed starters, one-click open in Tinteiro"],
    ["folder", t.command, "Local-first", "Plain folders, recovery journal, version history"],
    ["globe", t.info, "Polished UX", "Latte and Mocha themes, English, Spanish, Galician"],
  ];
  const cols = 4;
  const gap = 14;
  const cw = (w - 48 - gap * (cols - 1)) / cols;
  const ch = 138;
  const h = 84 + 2 * ch + gap + 28;
  let b = `<text x="24" y="38" font-size="20" font-weight="700" fill="${t.text}">Everything in one native app</text>
<text x="24" y="60" font-size="13" fill="${t.muted}">No account, no cloud lock-in, no compile-time limits</text>`;
  cards.forEach(([icon, color, title, text], i) => {
    const x = 24 + (i % cols) * (cw + gap);
    const y = 80 + Math.floor(i / cols) * (ch + gap);
    b += `<rect x="${x}" y="${y}" width="${cw}" height="${ch}" rx="12" fill="${t.panel}" stroke="${t.border}"/>`;
    b += `<rect x="${x + 16}" y="${y + 16}" width="40" height="40" rx="10" fill="${color}" fill-opacity="0.16"/>`;
    b += `<g transform="translate(${x + 24} ${y + 24}) scale(1)" fill="none" stroke="${color}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">${ICONS[icon]}</g>`;
    b += `<text x="${x + 16}" y="${y + 82}" font-size="15" font-weight="700" fill="${t.text}">${esc(title)}</text>`;
    const words = text.split(" ");
    let line = "";
    const lines = [];
    for (const word of words) {
      if ((line + " " + word).trim().length > 27) {
        lines.push(line.trim());
        line = word;
      } else {
        line = `${line} ${word}`;
      }
    }
    lines.push(line.trim());
    lines.slice(0, 3).forEach((ln, j) => {
      b += `<text x="${x + 16}" y="${y + 102 + j * 15}" font-size="12" fill="${t.muted}">${esc(ln)}</text>`;
    });
  });
  return frame(
    t,
    w,
    h,
    "Tinteiro feature overview",
    "Eight feature cards: instant compile, source and visual editing, PDF reader, reference library, end-to-end encrypted collaboration, templates, local-first storage and a polished interface.",
    b,
  );
}

// ---------------------------------------------------------------------------------------------
// Chart 6: workflow in four steps.
// ---------------------------------------------------------------------------------------------
function workflow(t) {
  const w = 900;
  const h = 230;
  const steps = [
    ["Open", "a folder or a template", t.accent],
    ["Write", "in Source or Visual mode", t.command],
    ["Compile", "preview with SyncTeX", t.info],
    ["Share", "encrypted, only if you want", t.success],
  ];
  const gap = 28;
  const cw = (w - 48 - gap * (steps.length - 1)) / steps.length;
  let b = `<text x="24" y="38" font-size="20" font-weight="700" fill="${t.text}">From idea to PDF in four steps</text>
<text x="24" y="60" font-size="13" fill="${t.muted}">No sign-up and no project import: your folder is the project</text>`;
  steps.forEach(([title, sub, color], i) => {
    const x = 24 + i * (cw + gap);
    b += `<rect x="${x}" y="84" width="${cw}" height="120" rx="12" fill="${t.panel}" stroke="${t.border}"/>`;
    b += `<circle cx="${x + 34}" cy="122" r="18" fill="${color}"/>`;
    b += `<text x="${x + 34}" y="128" font-size="16" font-weight="800" text-anchor="middle" fill="${t.onAccent}">${i + 1}</text>`;
    b += `<text x="${x + 64}" y="128" font-size="18" font-weight="700" fill="${t.text}">${title}</text>`;
    b += `<text x="${x + 18}" y="170" font-size="12.5" fill="${t.muted}">${esc(sub)}</text>`;
    if (i < steps.length - 1) {
      const ax = x + cw + 5;
      b += `<path d="M${ax} 144 l${gap - 10} 0 m-6 -6 l6 6 l-6 6" fill="none" stroke="${t.faint}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`;
    }
  });
  return frame(
    t,
    w,
    h,
    "Tinteiro workflow",
    "Four steps: open a folder or template, write in source or visual mode, compile and preview with SyncTeX, and optionally share with end-to-end encryption.",
    b,
  );
}

// ---------------------------------------------------------------------------------------------
// Chart 7: architecture overview.
// ---------------------------------------------------------------------------------------------
function architecture(t) {
  const w = 900;
  const h = 400;
  const box = (x, y, bw, bh, title, sub, color, fillOpacity = 0.12) =>
    `<rect x="${x}" y="${y}" width="${bw}" height="${bh}" rx="10" fill="${color}" fill-opacity="${fillOpacity}" stroke="${color}" stroke-width="1.6"/>` +
    `<text x="${x + bw / 2}" y="${y + bh / 2 - (sub ? 3 : -5)}" font-size="14" font-weight="700" text-anchor="middle" fill="${t.text}">${esc(title)}</text>` +
    (sub
      ? `<text x="${x + bw / 2}" y="${y + bh / 2 + 15}" font-size="11.5" text-anchor="middle" fill="${t.muted}">${esc(sub)}</text>`
      : "");
  let b = `<text x="24" y="38" font-size="20" font-weight="700" fill="${t.text}">Architecture at a glance</text>
<text x="24" y="60" font-size="13" fill="${t.muted}">A pure Rust core and a thin web interface, packaged with Tauri 2</text>`;
  b += `<rect x="24" y="80" width="852" height="86" rx="12" fill="none" stroke="${t.border}" stroke-dasharray="5 5"/>`;
  b += `<text x="40" y="100" font-size="11.5" font-weight="700" fill="${t.faint}">SYSTEM WEBVIEW</text>`;
  b += box(40, 110, 260, 44, "Svelte 5 + TypeScript", "screens, stores, i18n", t.accent);
  b += box(320, 110, 260, 44, "CodeMirror 6", "source and visual editing", t.command);
  b += box(600, 110, 260, 44, "pdf.js worker", "PDF rendering", t.info);

  b += `<path d="M450 166 V206" stroke="${t.faint}" stroke-width="2.2" marker-end="url(#ah)"/><path d="M450 206 V166" stroke="${t.faint}" stroke-width="2.2" marker-end="url(#ah)"/>`;
  b += `<text x="466" y="192" font-size="11.5" fill="${t.muted}">typed IPC commands and events (CSP: connect-src ipc:)</text>`;

  b += `<rect x="24" y="214" width="852" height="170" rx="12" fill="none" stroke="${t.border}" stroke-dasharray="5 5"/>`;
  b += `<text x="40" y="234" font-size="11.5" font-weight="700" fill="${t.faint}">RUST</text>`;
  b += box(40, 246, 200, 50, "src-tauri", "commands, services, adapters", t.accent);
  b += box(40, 316, 200, 50, "tinteiro-core", "pure parsers and indexes", t.success);
  b += box(290, 246, 200, 50, "tinteiro-fasttex", "instant-preview engine", t.command);
  b += box(290, 316, 200, 50, "tinteiro-sync", "E2EE collaboration relay", t.warning);
  b += box(540, 246, 150, 50, "Tectonic", "bundled engine", t.info);
  b += box(710, 246, 150, 50, "latexmk", "optional TeX Live", t.info);
  b += box(540, 316, 320, 50, "Your project folder", "atomic writes, journal, history", t.success);
  b += `<path d="M240 271 H284 M240 341 H284" stroke="${t.faint}" stroke-width="1.8"/>`;
  const defs = `<defs><marker id="ah" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L10 5 L0 10 z" fill="${t.faint}"/></marker></defs>`;
  return frame(
    t,
    w,
    h,
    "Tinteiro architecture",
    "The web interface (Svelte, CodeMirror, pdf.js) talks to the Rust layer through typed IPC. Rust contains the Tauri app, the pure core, FastTeX, the sync relay, and runs Tectonic or latexmk on your project folder.",
    defs + b,
  );
}

// ---------------------------------------------------------------------------------------------
// Animated hero banner (SMIL, plays inside an <img> on GitHub).
// ---------------------------------------------------------------------------------------------
function hero(t) {
  const w = 900;
  const h = 300;
  const snippets = [
    ["\\int_0^\\infty e^{-x^2}\\,dx", 60, 70, 0],
    ["\\sum_{n=1}^{\\infty}\\frac{1}{n^2}", 560, 56, 1.4],
    ["\\begin{theorem}", 640, 250, 2.6],
    ["\\cite{knuth1984}", 70, 244, 3.8],
    ["\\mathcal{L}(\\theta)", 380, 40, 0.8],
    ["\\nabla \\cdot \\mathbf{E}", 400, 270, 2.0],
  ];
  const words = ["Source or Visual", "Instant preview", "Encrypted collaboration", "Local-first"];
  let b = `<defs>
<linearGradient id="g" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="${t.accent}"/><stop offset="1" stop-color="${t.command}"/></linearGradient>
<radialGradient id="glow" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="${t.accent}" stop-opacity="0.22"/><stop offset="1" stop-color="${t.accent}" stop-opacity="0"/></radialGradient>
</defs>
<ellipse cx="450" cy="150" rx="380" ry="120" fill="url(#glow)"/>`;
  snippets.forEach(([text, x, y, delay]) => {
    b += `<text x="${x}" y="${y}" font-family="'Cascadia Code', Consolas, Menlo, monospace" font-size="15" fill="${t.faint}" opacity="0">${esc(text)}
<animate attributeName="opacity" values="0;0.75;0.75;0" keyTimes="0;0.2;0.8;1" dur="7s" begin="${delay}s" repeatCount="indefinite"/>
<animateTransform attributeName="transform" type="translate" values="0 8;0 -10" dur="7s" begin="${delay}s" repeatCount="indefinite"/></text>`;
  });
  b += `<text x="450" y="150" font-size="76" font-weight="800" text-anchor="middle" fill="url(#g)" letter-spacing="1">Tinteiro</text>`;
  b += `<rect x="330" y="166" width="240" height="5" rx="2.5" fill="url(#g)"><animate attributeName="width" values="0;240;240" keyTimes="0;0.4;1" dur="2.4s" fill="freeze"/><animate attributeName="x" values="450;330;330" keyTimes="0;0.4;1" dur="2.4s" fill="freeze"/></rect>`;
  b += `<text x="450" y="206" font-size="19" text-anchor="middle" fill="${t.text}">A fast, local-first LaTeX studio for the desktop</text>`;
  words.forEach((word, i) => {
    const dur = words.length * 2.5;
    const start = (i * 2.5) / dur;
    const end = ((i + 1) * 2.5) / dur;
    b += `<text x="450" y="248" font-size="16" font-weight="700" text-anchor="middle" fill="${t.accent}" opacity="0">${esc(word)}
<animate attributeName="opacity" values="0;0;1;1;0;0" keyTimes="0;${start};${Math.min(start + 0.02, end)};${Math.max(end - 0.03, start)};${end};1" dur="${dur}s" repeatCount="indefinite"/></text>`;
  });
  return frame(
    t,
    w,
    h,
    "Tinteiro: a fast, local-first LaTeX studio for the desktop",
    "Animated banner with the Tinteiro name and floating LaTeX snippets.",
    b,
  );
}

const CHARTS = {
  hero,
  features,
  workflow,
  architecture,
  "comparison-matrix": matrix,
  "capability-score": coverage,
  budgets,
  dataflow,
};
for (const [name, fn] of Object.entries(CHARTS)) {
  for (const [theme, tokens] of Object.entries(THEMES)) {
    writeFileSync(join(outDir, `${name}-${theme}.svg`), fn(tokens));
  }
}
console.log(`Wrote ${Object.keys(CHARTS).length * 2} charts to ${outDir}`);
