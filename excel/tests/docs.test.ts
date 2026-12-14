import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/lindblad.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const root = new URL("../../", import.meta.url);
const wasm = process.env.RICEMATH_LINDBLAD_WASM;
assert.ok(wasm, "RICEMATH_LINDBLAD_WASM must name the built module");
const show = (v: number): string => String(Number(v.toPrecision(12)));
const cells = (r: Value): string =>
  typeof r === "number" ? show(r) : r.map((l) => l.map(show).join(" ")).join(" | ");
const doc = readFileSync(new URL("docs/excel.md", root), "utf8");
setEngine(await load(readFileSync(wasm)));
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
    const start = doc.indexOf(`### \`${id}\``);
    assert.notEqual(start, -1, `section ${id} is missing`);
    const end = doc.indexOf("\n### ", start + 1);
    const section = doc.slice(start, end < 0 ? doc.indexOf("\n## Errors", start) : end);
    assert.ok(section.includes(`=LINDBLAD.${id}(`), `example ${id} is missing`);
    assert.ok(section.includes("  ```text\n"), `checked example ${id} is missing`);
    assert.ok(doc.includes(`](#${id.toLowerCase()})`), `index link ${id} is missing`);
  }
});

await test("Given the document, when read, then it has its sections and no TODO", (): void => {
  for (const title of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  assert.ok(!doc.includes("TODO"));
});

type Value = number | number[][];

const modelFunctions = new Set([
  "LINDBLAD_RHS",
  "LIOUVILLIAN",
  "EFFECTIVE_HAMILTONIAN",
  "EVOLVE_ADAPTIVE",
  "JUMP_PROBABILITIES",
  "APPLY_JUMP",
  "PROPAGATOR",
  "EVOLVE_EXACT",
  "TWO_TIME_CORRELATION",
  "CORRELATION_SERIES",
  "EVOLVE_RK4",
  "EVOLVE_RK4_DRIVEN",
  "STEADY_STATE",
  "NO_JUMP_EVOLVE",
  "JUMP_TRAJECTORY",
]);

function evaluate(text: string): Value {
  let at = 0;
  const skip = (): void => {
    while (text[at] === " ") at += 1;
  };
  const value = (): Value => {
    skip();
    if (text[at] === "{") {
      at += 1;
      const rows: number[][] = [[]];
      for (;;) {
        skip();
        const ch = text[at] ?? "}";
        at += 1;
        if (ch === "}") return rows;
        if (ch === ";") rows.push([]);
        else if (ch !== ",") {
          at -= 1;
          (rows[rows.length - 1] ?? []).push(value() as number);
        }
      }
    }
    const word = /^[A-Z_0-9]+\(/.exec(text.slice(at));
    if (word) {
      at += word[0].length;
      const args: Value[] = [];
      for (;;) {
        skip();
        const ch = text[at] ?? ")";
        at += 1;
        if (ch === ")") break;
        if (ch !== ",") {
          at -= 1;
          args.push(value());
        }
      }
      const name = word[0].slice(0, -1);
      const supplied: unknown[] = [...args];
      if (modelFunctions.has(name)) {
        const [d, h, jumps, rates] = args;
        assert.ok(
          typeof d === "number" && Array.isArray(h) && Array.isArray(jumps) && Array.isArray(rates),
        );
        supplied.splice(0, 4, { d, h: h.flat(), jumps: jumps.flat(), rates: rates.flat() });
      }
      if (name === "COHERENT_KET" && args.length === 3) {
        supplied.splice(1, 2, { re: args[1], im: args[2] });
      }
      const fn = (f as unknown as Record<string, (...a: unknown[]) => Value>)[
        word[0].slice(0, -1).toLowerCase()
      ];
      assert.ok(fn, `unknown function ${word[0]}`);
      return fn(...supplied);
    }
    const num = /^-?[0-9.]+/.exec(text.slice(at));
    assert.ok(num, `bad formula text at ${String(at)}`);
    at += num[0].length;
    return Number(num[0]);
  };
  return value();
}

await test("Given each function example, when replayed, then the output equals the page", (): void => {
  const pattern =
    /\n {2}```text\n {2}(=LINDBLAD\.[^\n]*)\n {2}```\n\n {2}```text\n {2}([^\n]*)\n {2}```/g;
  let count = 0;
  for (const found of doc.matchAll(pattern)) {
    const formula = found[1] ?? "";
    const expected = found[2] ?? "";
    assert.equal(cells(evaluate(formula.replace("=LINDBLAD.", ""))), expected, formula);
    count += 1;
  }
  assert.equal(count, 41, "each public function needs one example");
});

await test("Given the complete quick-start formula, when replayed, then its result matches", (): void => {
  const found =
    /For a complete cell example, enter `(=LINDBLAD\.[^`]+)`. The result is ([0-9.]+)\./.exec(doc);
  assert.ok(found, "complete quick-start formula is missing");
  assert.equal(
    cells(evaluate((found[1] ?? "").replace("=", "").replaceAll("LINDBLAD.", ""))),
    found[2],
  );
});
