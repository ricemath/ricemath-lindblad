// README test (node --test): the Node example of wasm/js/README.md runs on the built package and prints
// the output given in its comments; the section order, the links and the old repository name are checked.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const js = join(root, 'wasm', 'js');
const text = readFileSync(join(js, 'README.md'), 'utf8');
const lines = text.split('\n');

const sections = ['# @ricemath/lindblad, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

function headings() {
  let fence = false;
  return lines.filter(line => {
    if (line.startsWith('```')) fence = !fence;
    return !fence && /^#{1,2} /.test(line);
  });
}

test('sections are in the order of the row', () => {
  assert.deepEqual(headings(), sections);
});

test('every link starts with https:// and no line names ricemath-lindblad-rust', () => {
  lines.forEach((line, index) => {
    assert.equal(line.includes('ricemath-lindblad-rust'), false, `line ${index + 1} names ricemath-lindblad-rust: ${line}`);
    for (const match of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(match[1].startsWith('https://') || match[1].startsWith('#'), `line ${index + 1}: link ${match[1]} does not start with https://`);
    }
    for (const match of line.matchAll(/<(\w+:[^>]*)>/g)) {
      assert.ok(match[1].startsWith('https://') || match[1].startsWith('#'), `line ${index + 1}: link ${match[1]} does not start with https://`);
    }
  });
});

test('the first Node example runs on the built package and prints the output of its comments', () => {
  const start = lines.indexOf('## Quick start');
  const open = lines.indexOf('```js', start);
  const close = lines.indexOf('```', open + 1);
  assert.ok(start >= 0 && open > start && close > open, 'no Node example block');
  const code = lines.slice(open + 1, close);
  const expected = code.filter(line => /^\s*\/\/ -> /.test(line)).map(line => line.replace(/^\s*\/\/ -> /, ''));
  assert.ok(expected.length >= 2, 'the example gives no expected output');
  const copied = ['lindblad.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
  if (!copied.every(file => existsSync(join(js, file)))) {
    execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { cwd: root, stdio: ['ignore', 'pipe', 'inherit'] });
  }
  const work = mkdtempSync(join(tmpdir(), 'lindblad-readme-'));
  try {
    const installed = join(work, 'node_modules', '@ricemath', 'lindblad');
    mkdirSync(installed, { recursive: true });
    const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
    for (const file of [...pkg.files, 'package.json']) cpSync(join(js, file), join(installed, file));
    writeFileSync(join(work, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
    writeFileSync(join(work, 'example.mjs'), `${code.join('\n')}\n`);
    const out = execFileSync(process.execPath, [join(work, 'example.mjs')], { cwd: work, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
