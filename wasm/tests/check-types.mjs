// Given declarations and a built module, require exactly the runtime value and member names.
import assert from node:assert/strict;
import { readFileSync } from node:fs;
import * as runtime from ../js/lindblad.js;
const source = readFileSync(new URL(../js/lindblad.js, import.meta.url), utf8);
const types = readFileSync(new URL(../js/lindblad.d.ts, import.meta.url), utf8);
const pkg = JSON.parse(readFileSync(new URL(../js/package.json, import.meta.url), utf8));
const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const exports = names(source, /^export (?:async )?(?:const|class|function) (\w+)/gm);
assert.deepEqual(exports, Object.keys(runtime).sort());
assert.deepEqual(exports, names(types, /^export declare (?:const|class|function) (\w+)/gm));
const m = await runtime.load(readFileSync(process.argv[2] ?? target/wasm/ricemath_lindblad_wasm.wasm));
const body = types.match(/export interface Functions \{([^}]+)\}/s);
assert.ok(body, Functions
