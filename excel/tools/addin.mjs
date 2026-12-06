import {
  readFileSync,
  writeFileSync,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const base = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(base, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  const scalar = type.replaceAll("[]", "");
  if (!["number", "string", "boolean", "Model", "Complex"].includes(scalar))
    fail(`Unsupported type ${type}`);
  return {
    type: ["Model", "Complex"].includes(scalar) ? "any" : scalar,
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(base, "excel/src"))
    .filter((p) => p.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\):\s*([\w\[\]]+)/g,
    )) {
      const [, raw, name, args, result] = match;
      const doc = raw
        .split("\n")
        .map((s) => s.replace(/^\s*\* ?/, "").trim())
        .join("\n")
        .trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = args
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const [key, type] = p.split(":").map((s) => s.trim());
          const text = new RegExp(`@param ${key}([^\\n]*)`).exec(doc)?.[1]?.trim();
          if (!text) fail(`${id}: @param ${key} needs text`);
          return { name: key, description: text, ...shape(type) };
        });
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length || new Set(functions.map((f) => f.id)).size !== functions.length)
    fail("Missing or duplicate function ids");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(join(base, "excel/generated"), { recursive: true });
    writeFileSync(join(base, path), expected);
    return;
  }
  const actual = read(path).split("\n");
  const lines = expected.split("\n");
  let id = data.functions[0].id;
  for (let i = 0; i < Math.max(actual.length, lines.length); i++) {
    id = /"id": "([^"]+)"/.exec(lines[i] ?? "")?.[1] ?? id;
    if (actual[i] !== lines[i]) fail(`${id}: ${path} differs at line ${i + 1}`);
  }
}
// Validate the XML subset used by this manifest, rejecting unsupported declarations.
function xmlTree(xml) {
  const stack = [];
  const nodes = [];
  let roots = 0;
  const tokens = xml.replace(/<\?xml[^?]*\?>|<!--[\s\S]*?-->/g, "").match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml.replace(/<\?xml[^?]*\?>|<!--[\s\S]*?-->/g, "")) fail("Malformed XML");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("Text outside XML root");
      if (stack.length) stack.at(-1).text += token;
      if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/i.test(token))
        fail("Invalid XML entity");
      continue;
    }
    const end = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (end) {
      if (stack.pop()?.name !== end[1]) fail("Malformed XML closing tag");
      continue;
    }
    const tag = /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*"[^"<&]*")*)\s*\/?>$/.exec(token);
    if (!tag) fail("Malformed XML tag");
    const attrs = {};
    for (const [, key, value] of tag[2].matchAll(/([\w:.-]+)\s*=\s*"([^"]*)"/g)) {
      if (key in attrs) fail("Duplicate XML attribute");
      attrs[key] = value;
    }
    const node = { name: tag[1], attrs, text: "" };
    if (!stack.length && ++roots > 1) fail("Multiple XML roots");
    nodes.push(node);
    if (!token.endsWith("/>")) stack.push(node);
  }
  if (stack.length || roots !== 1) fail("Unclosed XML");
  return nodes;
}
function resources() {
  return new Map([
    ["excel/src/functions.html", "excel/src/functions.html"],
    ["excel/src/register.js", "excel/src/register.ts"],
    ["excel/generated/functions.json", "excel/generated/functions.json"],
  ]);
}
function checkManifest() {
  const nodes = xmlTree(read("excel/manifest.xml"));
  const text = (name) => nodes.find((n) => n.name === name)?.text.trim();
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(text("Id") ?? ""))
    fail("Invalid GUID Id");
  if (text("Version") !== JSON.parse(read("excel/package.json")).version + ".0")
    fail("Manifest Version mismatch");
  const ns = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  if (!ns || !nodes.some((n) => n.attrs.id === ns && n.attrs.DefaultValue === "LINDBLAD"))
    fail("Namespace must be LINDBLAD");
  const ids = new Set(nodes.map((n) => n.attrs.id).filter(Boolean));
  for (const node of nodes) {
    if (node.attrs.resid && !ids.has(node.attrs.resid))
      fail(`Missing resource ${node.attrs.resid}`);
    for (const value of [node.attrs.DefaultValue, node.attrs.Override]) {
      if (!value?.startsWith("https://")) continue;
      const url = new URL(value);
      const source = resources().get(url.pathname.slice(1));
      if (url.origin !== "https://localhost:3000" || !source || !existsSync(join(base, source)))
        fail(`Missing build resource ${value}`);
    }
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(base, out);
  execFileSync(
    "tsc",
    ["-p", join(base, "excel/tsconfig.json"), "--rootDir", base, "--outDir", dest],
    { stdio: "inherit" },
  );
  const files = new Map([
    ...resources(),
    ["wasm/js/lindblad.js", "wasm/js/lindblad.js"],
    ["excel/manifest.xml", "excel/manifest.xml"],
    ["package.json", "excel/package.json"],
  ]);
  files.delete("excel/src/register.js");
  const wasm = "target/wasm/ricemath_lindblad_wasm.wasm";
  if (!existsSync(join(base, wasm))) fail(`Missing required wasm module: ${wasm}`);
  files.set("excel/src/ricemath_lindblad_wasm.wasm", wasm);
  for (const [path, source] of files) {
    mkdirSync(dirname(join(dest, path)), { recursive: true });
    copyFileSync(join(base, source), join(dest, path));
  }
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build" && arg) build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
