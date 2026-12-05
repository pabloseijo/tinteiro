import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const checkOnly = process.argv.includes("--check");

const LOCALES = {
  en: path.join(root, "website", "docs"),
  es: path.join(root, "website", "i18n", "es", "docusaurus-plugin-content-docs", "current"),
  gl: path.join(root, "website", "i18n", "gl", "docusaurus-plugin-content-docs", "current"),
};

function slugifyAnchor(heading) {
  return heading
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[`*_~\\]/g, "")
    .replace(/[^a-z0-9\s-]/g, "")
    .trim()
    .replace(/\s+/g, "-");
}

function parseFrontmatter(raw) {
  const normalized = raw.replace(/\r\n/g, "\n");
  if (!normalized.startsWith("---\n")) {
    return { meta: {}, body: normalized };
  }
  const end = normalized.indexOf("\n---\n", 4);
  if (end < 0) return { meta: {}, body: normalized };
  const fmText = normalized.slice(4, end);
  const meta = {};
  for (const line of fmText.split("\n")) {
    const colon = line.indexOf(":");
    if (colon <= 0) continue;
    const key = line.slice(0, colon).trim();
    const val = line
      .slice(colon + 1)
      .trim()
      .replace(/^["']|["']$/g, "");
    meta[key] = val;
  }
  return { meta, body: normalized.slice(end + 5) };
}

function cleanMarkdown(text) {
  return text
    .replace(/```[\s\S]*?```/g, (block) =>
      block
        .replace(/^```[^\n]*\n?/, "")
        .replace(/\n?```$/, "")
        .trim(),
    )
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/[*_`>#]/g, "")
    .replace(/\s+/g, " ")
    .trim();
}

function chunkMarkdown(fileName, raw) {
  const { meta, body } = parseFrontmatter(raw);
  const baseSlug = (meta.slug || fileName.replace(/\.md$/i, "")).replace(/^\//, "");
  const slug = baseSlug === "index" ? "" : baseSlug;
  const pageTitle = meta.title || baseSlug;

  const chunks = [];
  let currentHeading = pageTitle;
  let currentAnchor = "";
  let lines = [];

  const flush = () => {
    const rawSection = lines.join("\n").trim();
    if (!rawSection) return;
    const cleaned = cleanMarkdown(rawSection);
    if (!cleaned) return;
    const excerpt = cleaned.length > 260 ? `${cleaned.slice(0, 257).trimEnd()}…` : cleaned;
    chunks.push({
      id: `${baseSlug}#${currentAnchor || "top"}`,
      slug,
      anchor: currentAnchor,
      pageTitle,
      heading: currentHeading,
      excerpt,
      body: cleaned,
    });
  };

  let inFence = false;
  for (const line of body.split("\n")) {
    if (line.trimStart().startsWith("```")) {
      inFence = !inFence;
      lines.push(line);
      continue;
    }
    const headingMatch = !inFence && /^(#{1,3})\s+(.+?)\s*$/.exec(line);
    if (headingMatch) {
      flush();
      lines = [];
      let rawHeading = headingMatch[2].trim();
      const explicitId = /\s*\{#([a-zA-Z0-9_-]+)\}\s*$/.exec(rawHeading);
      if (explicitId) {
        rawHeading = rawHeading.slice(0, explicitId.index).trim();
      }
      currentHeading = rawHeading.replace(/[`*_]/g, "").trim();
      currentAnchor =
        headingMatch[1].length === 1
          ? ""
          : explicitId
            ? explicitId[1]
            : slugifyAnchor(currentHeading);
    } else {
      lines.push(line);
    }
  }
  flush();

  return chunks;
}

function buildLocaleIndex(dir) {
  const files = fs
    .readdirSync(dir)
    .filter((f) => f.endsWith(".md"))
    .sort((a, b) => a.localeCompare(b));
  const chunks = [];
  for (const file of files) {
    const raw = fs.readFileSync(path.join(dir, file), "utf8");
    chunks.push(...chunkMarkdown(file, raw));
  }
  return chunks;
}

const outDirs = [path.join(root, "src", "help"), path.join(root, "website", "src", "data")];
for (const dir of outDirs) {
  fs.mkdirSync(dir, { recursive: true });
}

let stale = false;
for (const [locale, dir] of Object.entries(LOCALES)) {
  const chunks = buildLocaleIndex(dir);
  const serialized = `${JSON.stringify(chunks, null, 2)}\n`;
  for (const outDir of outDirs) {
    const target = path.join(outDir, `docs-index.${locale}.json`);
    if (checkOnly) {
      const existing = fs.existsSync(target) ? fs.readFileSync(target, "utf8") : "";
      if (existing !== serialized) {
        console.error(`Docs index is out of date: ${path.relative(root, target)}`);
        stale = true;
      }
    } else {
      fs.writeFileSync(target, serialized, "utf8");
      console.log(`Wrote ${chunks.length} sections -> ${path.relative(root, target)}`);
    }
  }
}

if (stale) {
  console.error("Run `npm run docs:index` to regenerate the offline documentation indices.");
  process.exit(1);
}
