// Writes latest.json, which installed copies read to update themselves.
// Usage: node scripts/build-update-manifest.mjs <release-assets-dir> <tag>
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

// One entry per kind of installation; the updater picks the one matching its own.
const targets = {
  "windows-x86_64-nsis": "-setup.exe",
  "windows-x86_64-msi": ".msi",
  "darwin-aarch64": ".app.tar.gz",
  "linux-x86_64-appimage": ".AppImage",
  "linux-x86_64-deb": ".deb",
};

export function updateManifest(dir, tag) {
  const files = readdirSync(dir);
  const platforms = {};
  for (const [target, suffix] of Object.entries(targets)) {
    const file = files.find((name) => name.endsWith(suffix));
    if (!file || !files.includes(`${file}.sig`)) {
      throw new Error(`No signed ${suffix} asset for ${target}`);
    }
    platforms[target] = {
      signature: readFileSync(join(dir, `${file}.sig`), "utf8").trim(),
      url: `https://github.com/pabloseijo/tinteiro/releases/download/${tag}/${file}`,
    };
  }
  return { version: tag.replace(/^v/, ""), platforms };
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [dir, tag] = process.argv.slice(2);
  writeFileSync(join(dir, "latest.json"), JSON.stringify(updateManifest(dir, tag), null, 2));
}
