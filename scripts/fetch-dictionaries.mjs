// Downloads the Hunspell dictionaries the installers bundle, pinned to one LibreOffice commit.
import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const commit = "79195b017e6d70151337856c59e7d13d311d6630";
// SHA-256 digests of the files at that commit, saved under the names Tinteiro looks for.
const files = {
  "en/en_US.aff": ["en_US.aff", "e746c882dd6f303c2c46e7452804b9201115a6942cfeb15f18f8edf774d2e24e"],
  "en/en_US.dic": ["en_US.dic", "f0b1a234bd178bdd01875b2a392a9647f888b8fe879f79c52aae62c2759b3647"],
  "en/README_en_US.txt": [
    "LICENSE-en_US.txt",
    "168b4c01cb841f766a72f310b065c04d09cff46376c37a81d799593ce751c371",
  ],
  "es/es_ES.aff": ["es_ES.aff", "e73a9bf8e1383f4986a5dc9e2fbed49371c0c61f511c626d15586bd433c1cad9"],
  "es/es_ES.dic": ["es_ES.dic", "6975dddec3d5d2c676069537bc67b4b5f786c65c5d4cf6703a82acf779ac9ec1"],
  "es/LICENSE.md": [
    "LICENSE-es_ES.md",
    "2b70fd5cb8d3b34cc6ae322c969557a2270b99017594addb2531ef5ffd9e1b17",
  ],
  "gl/gl_ES.aff": ["gl_ES.aff", "76c848fc7704be8ea035926fb524b6379d572212f10eb8cb8e847e98442b2f3a"],
  "gl/gl_ES.dic": ["gl_ES.dic", "9c0b9128a73473fde3199e807a78252c39a3885db1d0db161a2b0fcd286c7a4b"],
  "gl/README": [
    "README-gl_ES.txt",
    "1cf732806d5e30c414c72034cc9ab07a56e4525fb76a31adefc7a3aa22bd05f8",
  ],
  "gl/GPLv3.txt": [
    "LICENSE-gl_ES.txt",
    "8ceb4b9ee5adedde47b31e975c1d90c73ad27b6b165a1dcd80c7c545eb65b903",
  ],
};

const out = fileURLToPath(new URL("../src-tauri/dictionaries/", import.meta.url));
await mkdir(out, { recursive: true });
for (const [source, [name, expected]] of Object.entries(files)) {
  const url = `https://raw.githubusercontent.com/LibreOffice/dictionaries/${commit}/${source}`;
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Download failed: HTTP ${response.status} for ${source}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (createHash("sha256").update(bytes).digest("hex") !== expected) {
    throw new Error(`SHA-256 mismatch for ${source}`);
  }
  await writeFile(out + name, bytes);
}
