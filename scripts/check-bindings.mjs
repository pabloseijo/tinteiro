// Fails when the committed TypeScript bindings differ from what the Rust types generate.
// Run with: node scripts/check-bindings.mjs
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const committed = join(root, "src", "ipc", "bindings");
const generated = mkdtempSync(join(tmpdir(), "tinteiro-bindings-"));

try {
  const run = spawnSync("cargo", ["test", "--workspace", "--lib", "--quiet", "export_bindings_"], {
    cwd: root,
    env: { ...process.env, TS_RS_EXPORT_DIR: generated },
    stdio: "inherit",
  });
  if (run.status !== 0) throw new Error("cargo test failed while generating the bindings");

  // Git may check the files out with CRLF on Windows; the content is what matters.
  const read = (file) => readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const names = (dir) => readdirSync(dir).sort();
  const expected = names(generated);
  const actual = names(committed);
  const problems = [];

  for (const name of expected) {
    if (!actual.includes(name)) problems.push(`missing from the repository: ${name}`);
    else if (read(join(generated, name)) !== read(join(committed, name)))
      problems.push(`out of date: ${name}`);
  }
  for (const name of actual) {
    if (!expected.includes(name)) problems.push(`no longer generated: ${name}`);
  }

  if (problems.length > 0) {
    console.error(problems.join("\n"));
    console.error("Run `cargo test --workspace` and commit src/ipc/bindings/.");
    process.exit(1);
  }
  console.log("TypeScript bindings are up to date.");
} finally {
  rmSync(generated, { recursive: true, force: true });
}
