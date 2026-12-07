import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const wasm = process.env.RICEMATH_LINDBLAD_WASM;
assert.ok(wasm, "RICEMATH_LINDBLAD_WASM must name the built module");
const doc = readFileSync(new URL("docs/excel.md", root), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(after: number, fence: string): string[] {
  const lines = doc.slice(after).split("\n");
  const start = lines.indexOf(fence);
  assert.notEqual(start, -1, `block ${fence} is missing`);
  const end = lines.indexOf("```", start + 1);
  assert.notEqual(end, -1, `block ${fence} is not closed`);
  return lines.slice(start + 1, end);
}

await test("Given the example, when run, then each output line equals the text block", (): void => {
  const at = doc.indexOf(marker);
  assert.notEqual(at, -1, "marker is missing");
  const expected = block(at, "```text");
  const run = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { cwd: root, encoding: "utf8", timeout: 20000 },
  );
  assert.equal(run.status, 0, run.stderr);
  const actual = run.stdout.trimEnd().split("\n");
  for (const [i, line] of expected.entries()) {
    assert.equal(actual[i], line, `docs/excel.md output line ${String(i + 1)} differs`);
  }
  assert.equal(actual.length, expected.length, "number of output lines differs");
});

await test("Given the document, when read, then the ts block equals the source", (): void => {
  const source = readFileSync(new URL("excel/examples/example.ts", root), "utf8");
  const at = doc.indexOf(marker);
  assert.equal(block(at, "```ts").join("\n"), source.trimEnd());
});

await test("Given functions.json, when compared, then the document names every id", (): void => {
  const json: unknown = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  );
  const list = (json as { functions: { id: string }[] }).functions;
  assert.equal(list.length, 41);
  for (const { id } of list) {
    assert.ok(doc.includes(`LINDBLAD.${id}\``), `docs/excel.md does not name ${id}`);
  }
});

await test("Given the document, when read, then it has its sections and no TODO", (): void => {
  for (const title of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  assert.match(doc, /owner steps/);
  assert.ok(!doc.includes("TODO"));
});
