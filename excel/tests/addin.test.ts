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
    xml.replaceAll('DefaultValue="LINDBLAD"', 'DefaultValue="WRONG"'),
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
  const ids = Array.from(source.matchAll(/^  ([A-Z_0-9]+): f\.\w+,/gm), (m) => m[1]);
  assert.equal(metadata.functions.length, 41);
  assert.deepEqual(ids.sort(), metadata.functions.map((f) => f.id).sort());
});

await test("Given Office readiness, when wasm loads, then runtime associates every implementation", async (): Promise<void> => {
  let ready: (() => Promise<void>) | undefined;
  const registered = new Map<string, unknown>();
  const bytes = readFileSync(new URL("target/wasm/ricemath_lindblad_wasm.wasm", root));
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        ready = fn;
      },
    },
    CustomFunctions: {
      associate: (id: string, fn: unknown): void => {
        registered.set(id, fn);
      },
      Error,
      ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
    },
    fetch: (): Promise<Response> => Promise.resolve(new Response(bytes)),
  });
  const { associations } = await import("../src/register.ts");
  assert.ok(ready);
  await ready();
  assert.deepEqual(Object.fromEntries(registered), associations);
  assert.throws((): unknown => associations.DESTROY(0), /d/);
});
await test("Given build tools and wasm, when built, then all deployment artifacts exist", (): void => {
  const out = mkdtempSync(join(tmpdir(), "lindblad-build-"));
  const result = spawnSync(process.execPath, ["excel/tools/addin.mjs", "build", out], {
    cwd: root,
    encoding: "utf8",
    timeout: 30000,
  });
  assert.equal(result.status, 0, result.stderr);
  for (const path of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/lindblad.js",
    "excel/src/ricemath_lindblad_wasm.wasm",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(out, path)).length, path);
  }
});
