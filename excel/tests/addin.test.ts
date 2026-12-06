import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "lindblad-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
}
await test("Given JSDoc, when checked, then 41 functions match and changed parameter names its function", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const file = join(dir, "excel/src/functions.ts");
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace("Matrix dimension,", "Changed dimension,"),
  );
  const result = run(dir, "functions-json", "--check");
  assert.equal(result.status, 1);
  assert.match(String(result.stderr), /COMPLEX_EXPM.*line/);
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace("Changed dimension, unitless integer in 1..256.", ""),
  );
  assert.match(String(run(dir, "functions-json").stderr), /COMPLEX_EXPM.*param/);
});
await test("Given a manifest, when validated, then wrong namespace, missing resources and malformed XML fail", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "check-manifest").status, 0);
  const file = join(dir, "excel/manifest.xml");
  const xml = readFileSync(file, "utf8");
  for (const bad of [
    xml.replace("LINDBLAD", "WRONG"),
    xml.replace("functions.html", "missing.html"),
    xml.replace("</Hosts>", "</Wrong>"),
  ]) {
    writeFileSync(file, bad);
    assert.equal(run(dir, "check-manifest").status, 1);
  }
});
await test("Given metadata, when runtime map is read, then every one of the 41 ids has exactly one implementation", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const source = readFileSync(new URL("excel/src/register.ts", root), "utf8");
  const ids = Array.from(source.matchAll(/^  ([A-Z_]+): f\.\w+,/gm), (m) => m[1]);
  assert.equal(metadata.functions.length, 41);
  assert.deepEqual(ids.sort(), metadata.functions.map((f) => f.id).sort());
});
