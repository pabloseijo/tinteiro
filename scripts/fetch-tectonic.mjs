import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmod, copyFile, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const version = "0.17.0";
// SHA-256 digests published for the pinned upstream release assets.
const assets = {
  "x86_64-pc-windows-msvc": [
    "x86_64-pc-windows-msvc.zip",
    "f61ce51f0b0ade1015b7de7ef368541c5424e9756ecbd0d7af97d6d48030845f",
  ],
  "aarch64-apple-darwin": [
    "aarch64-apple-darwin.tar.gz",
    "a3f1cac7c5678f01661a92212f58480ae3b0634115d880dbc59e2953ded45667",
  ],
  "x86_64-apple-darwin": [
    "x86_64-apple-darwin.tar.gz",
    "7c90ef5b6ddb1eb1937e4337add5237b79338e4b9676459fa91187d24d6cdf80",
  ],
  "x86_64-unknown-linux-gnu": [
    "x86_64-unknown-linux-gnu.tar.gz",
    "1a715688baf591e650c8aeb160ae934e181685eecbb38b317de30b269ac5d606",
  ],
  "aarch64-unknown-linux-gnu": [
    "aarch64-unknown-linux-musl.tar.gz",
    "b10954a95404f3ab2328d2fa59a5ebab8e657f893fab096f98be8db7c0c979b8",
  ],
};

const root = fileURLToPath(new URL("..", import.meta.url));
const target =
  process.argv[2] ??
  execFileSync("rustc", ["--print", "host-tuple"], { cwd: root, encoding: "utf8" }).trim();
if (!Object.hasOwn(assets, target))
  throw new Error(`No pinned Tectonic release asset for ${target}`);

const [suffix, expected] = assets[target];
const name = `tectonic-${version}-${suffix}`;
const url = `https://github.com/tectonic-typesetting/tectonic/releases/download/tectonic%40${version}/${name}`;
const response = await fetch(url);
if (!response.ok) throw new Error(`Download failed: HTTP ${response.status} for ${name}`);
const bytes = Buffer.from(await response.arrayBuffer());
if (createHash("sha256").update(bytes).digest("hex") !== expected) {
  throw new Error(`SHA-256 mismatch for ${name}`);
}

const directory = await mkdtemp(join(tmpdir(), "tinteiro-tectonic-"));
try {
  const archive = join(directory, name);
  await writeFile(archive, bytes);
  const win = suffix.endsWith(".zip");
  const executable = win ? "tectonic.exe" : "tectonic";
  if (win && process.platform !== "win32") {
    execFileSync("unzip", ["-j", archive, executable, "-d", directory]);
  } else {
    execFileSync("tar", ["-xf", archive, "-C", directory, executable]);
  }

  const binaries = join(root, "src-tauri", "binaries");
  const output = join(binaries, `tinteiro-tectonic-${target}${win ? ".exe" : ""}`);
  await mkdir(binaries, { recursive: true });
  await copyFile(join(directory, executable), output);
  if (!win) await chmod(output, 0o755);
  console.log(`Verified and extracted Tectonic ${version} for ${target}.`);
} finally {
  await rm(directory, { recursive: true, force: true });
}
