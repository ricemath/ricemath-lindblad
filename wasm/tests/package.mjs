// npm package test (node --test): npm pack of wasm/js, install the tarball offline, load() with no argument.
// Optional: RICEMATH_LINDBLAD_RESULTS names the native fixture results (else target/wasm/fixture_results.tsv,
// else they are made with the fixture_results example).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, stdio: ['ignore', 'pipe', 'inherit'] });

const copied = ['lindblad.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
if (!copied.every(file => existsSync(join(js, file)))) run('bash', [join(root, 'wasm', 'build-npm.sh')], root);

const view = new DataView(new ArrayBuffer(8));
const decode = text => text === '-' ? [] : text.split(';').map(hex => {
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
});
const bits = values => values.length ? Array.from(values, value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
}).join(';') : '-';

function fixtureRows() {
  let path = process.env.RICEMATH_LINDBLAD_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  const text = existsSync(path) ? readFileSync(path, 'utf8')
    : run('cargo', ['run', '--quiet', '-p', 'ricemath-lindblad-wasm', '--example', 'fixture_results'], root);
  return text.trimEnd().split('\n').filter(line => line.startsWith('R\t')).map(line => line.split('\t'));
}

test('build-npm.sh output: the module and the licence files are in wasm/js/ and are git-ignored', () => {
  for (const file of copied) assert.ok(existsSync(join(js, file)), `missing wasm/js/${file}`);
  assert.equal(readFileSync(join(root, 'LICENSE-MIT'), 'utf8'), readFileSync(join(js, 'LICENSE-MIT'), 'utf8'));
  const ignored = run('git', ['check-ignore', ...copied.map(file => `wasm/js/${file}`)], root).trim().split('\n');
  assert.equal(ignored.length, copied.length);
});

test('package.json: no private key, version of the root Cargo.toml, files list', () => {
  assert.equal('private' in pkg, false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(cargo);
  assert.equal(pkg.version, cargo[1]);
  assert.deepEqual([...pkg.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md',
    'lindblad.d.ts', 'lindblad.js', 'lindblad.wasm']);
  assert.equal(pkg.name, '@ricemath/lindblad');
  assert.equal(pkg.publishConfig.access, 'public');
});

test('package.json: repository, homepage, bugs and keywords name the GitHub repository of the root Cargo.toml', () => {
  const rootCargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = rootCargo.match(/^repository\s*=\s*"([^"]+)"/m);
  assert.ok(repo, 'root Cargo.toml has no repository field');
  assert.equal(pkg.repository?.url, `git+${repo[1]}.git`, 'package.json field repository.url');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field repository.directory');
  assert.ok(String(pkg.homepage ?? '').startsWith(repo[1]), 'package.json field homepage');
  assert.ok(String(pkg.bugs?.url ?? '').startsWith(repo[1]), 'package.json field bugs.url');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json field keywords');
  assert.ok(pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'), 'package.json field keywords');
});

test('npm pack tarball installs offline; load() and load(bytes) give the recorded results', async () => {
  const work = mkdtempSync(join(tmpdir(), 'lindblad-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], js));
    const listed = packed.files.map(file => file.path).sort();
    assert.deepEqual(listed, [...pkg.files, 'package.json'].sort(), 'tarball holds only the "files" list');
    const extracted = join(work, 'extracted');
    mkdirSync(extracted);
    run('tar', ['-xzf', join(work, packed.filename), '-C', extracted], work);
    for (const file of listed) {
      const bytes = readFileSync(join(extracted, 'package', file));
      assert.equal(bytes.includes('ricemath-lindblad-rust'), false, `tarball file ${file} names ricemath-lindblad-rust`);
    }
    const app = join(work, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      join(work, packed.filename)], app);
    // Resolve the package name from the install folder, not from this repository.
    writeFileSync(join(app, 'entry.mjs'), "export * from '@ricemath/lindblad';\n");
    const lib = await import(pathToFileURL(join(app, 'entry.mjs')).href);
    const installed = join(app, 'node_modules', '@ricemath', 'lindblad');
    const fromFile = await lib.load();
    const fromBytes = await lib.load(readFileSync(join(installed, lib.WASM_FILE)));
    const rows = fixtureRows().filter(([, type, , , , expected, status]) =>
      type === 'f64' && status === '0' && expected !== '-');
    assert.ok(rows.length > 0, 'no recorded f64 result');
    const [, , number, id, args, expected] = rows[0];
    for (const m of [fromFile, fromBytes]) {
      assert.equal(bits(m.f64.call(m.functionNames[Number(number)], decode(args))), expected, id);
    }
    assert.equal(fromFile.version, fromBytes.version);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
