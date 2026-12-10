import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "vitest";
import { updateManifest } from "./build-update-manifest.mjs";

test("lists every signed installer and refuses a release without one signature", () => {
  const dir = mkdtempSync(join(tmpdir(), "manifest-"));
  const assets = ["a-setup.exe", "a.msi", "a.app.tar.gz", "a.AppImage", "a.deb"];
  for (const name of assets) {
    writeFileSync(join(dir, name), "");
    writeFileSync(join(dir, `${name}.sig`), `signature of ${name}\n`);
  }

  const manifest = updateManifest(dir, "v1.2.3");
  expect(manifest.version).toBe("1.2.3");
  expect(manifest.platforms["linux-x86_64-deb"]).toEqual({
    signature: "signature of a.deb",
    url: "https://github.com/pabloseijo/tinteiro/releases/download/v1.2.3/a.deb",
  });
  expect(Object.keys(manifest.platforms)).toHaveLength(assets.length);

  rmSync(join(dir, "a.msi.sig"));
  expect(() => updateManifest(dir, "v1.2.3")).toThrow("No signed .msi");
});
