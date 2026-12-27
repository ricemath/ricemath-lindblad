// A missing tool or Rust target fails the gate before any build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const repo = fileURLToPath(new URL('../..', import.meta.url));
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'nm', 'node', 'pyright', 'python3', 'ruff', 'rustup',
  'staticcheck', 'tsc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];
const guardedSteps = [
  'C lint v1',
  'JavaScript lint v1',
  'Python lint v1',
  'no_std build for a microcontroller target (thumbv7em-none-eabihf)',
  'Go: build, vet, standard library only (go/)',
  'Go: gofumpt -l and goimports -l print nothing',
  'Go: staticcheck and golangci-lint',
  'Go: tests with the race detector, benchmarks once',
  'Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x',
  'C library: header names equal the exported symbols',
  'C library: header is valid C99 and C++11',
  'C library: C99 smoke test',
  'C library: example of docs/c-api.md, static and shared library, output as in the document',
  'WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build',
  'WebAssembly: example of docs/wasm.md, output as in the document',
  'Python: ruff check and ruff format --check (python/)',
  'Python: public package types are complete',
  'Python: package tests under pytest (ctypes over the C library)',
];

function writeExecutable(directory, name, body) {
  const path = join(directory, name);
  writeFileSync(path, `#!/bin/bash\n${body}\n`);
  chmodSync(path, 0o755);
}

function runGate({ missingTool, missingTarget, rustupFailure = false, missingPytest = false, source }) {
  const root = mkdtempSync(join(tmpdir(), 'lindblad-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    // The gate resolves its own directory before the tool check. The stub path has no system dirname.
    writeExecutable(bin, 'dirname', [
      'case "$1" in',
      '  */*) printf \'%s\\n\' "${1%/*}" ;;',
      '  *) printf \'%s\\n\' . ;;',
      'esac',
    ].join('\n'));
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'rustup') {
        const listed = targets.filter((name) => name !== missingTarget);
        body = rustupFailure ? 'exit 9' : `printf '%s\\n' ${listed.join(' ')}`;
      } else if (tool === 'cargo') {
        body = 'echo "unexpected cargo invocation" >&2; exit 73';
      } else if (tool === 'python3' && missingPytest) {
        body = 'exit 1';
      }
      writeExecutable(bin, tool, body);
    }
    let script = gate;
    if (source !== undefined) {
      mkdirSync(join(root, 'tools'));
      script = join(root, 'tools', 'gate.sh');
      writeFileSync(script, source);
    }
    return spawnSync('/bin/bash', [script], {
      env: { HOME: root, PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function assertEarlyFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  const output = `${result.stdout}${result.stderr}`;
  assert.equal(result.status, 1, output);
  assert.equal(output.includes(message), true, output);
  assert.equal(output.includes('SKIPPED'), false, output);
  assert.equal(output.includes('GATE GREEN'), false, output);
  assert.equal(output.includes('unexpected cargo invocation'), false, output);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before a build`, () => {
    assertEarlyFailure(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}

for (const target of targets) {
  test(`missing Rust target ${target} fails before a build`, () => {
    assertEarlyFailure(
      runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed`,
    );
  });
}

test('missing pytest fails before a build', () => {
  assertEarlyFailure(runGate({ missingPytest: true }), 'required Python module pytest is not installed');
});

test('Rust target discovery failure is diagnosed', () => {
  assertEarlyFailure(runGate({ rustupFailure: true }), 'cannot list installed Rust targets');
});

function stepBody(source, title) {
  const marker = `step "${title}"`;
  const start = source.indexOf(marker);
  assert.ok(start >= 0, marker);
  const next = source.indexOf('\nstep "', start + marker.length);
  return source.slice(start, next === -1 ? source.length : next);
}

const matlabSteps = [
  'MATLAB: generated files match the C header',
  'MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)',
  'MATLAB: MEX gateway C lint',
  'MATLAB: mkoctfile --mex build and Octave tests',
];
const matlabSkips = [
  [],
  ['  else echo "SKIPPED: MATLAB: $tool is not installed"; fi'],
  [
    '  echo "SKIPPED: MATLAB: mkoctfile is not installed"',
    '  else echo "SKIPPED: MATLAB: clang-tidy is not installed"; fi',
    '  else echo "SKIPPED: MATLAB: cppcheck is not installed"; fi',
  ],
  ['  echo "SKIPPED: MATLAB: octave or mkoctfile is not installed"'],
];
const matlabTools = ['mh_style', 'mh_lint', 'mh_metric', 'mkoctfile', 'octave',
  'gcc', 'clang-tidy', 'cppcheck', 'cargo', 'python3', 'mkdir', 'grep'];

function runMatlab(source, { missing = [], failure, ci = true } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'lindblad-matlab-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'target', 'matlab'), { recursive: true });
    for (const tool of matlabTools) {
      if (missing.includes(tool)) continue;
      const body = [
        `printf 'CALL:${tool} %s\\n' "$*" >&2`,
        tool === 'mkoctfile' ? 'if [ "${1-}" = -p ]; then echo /include; fi' : ':',
        `exit ${tool === failure ? 9 : tool === 'grep' && !ci ? 1 : 0}`,
      ].join('\n');
      writeExecutable(bin, tool, body);
    }
    const program = [
      'set -euo pipefail',
      'step() { :; }',
      'J="-j 2"',
      ...matlabSteps.map((title) => stepBody(source, title)),
    ].join('\n');
    return spawnSync('/bin/bash', ['-c', program], {
      cwd: root,
      env: { HOME: root, PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function assertMatlabContract(source) {
  const skips = (text) => text.split('\n').filter((line) => line.includes('SKIPPED: MATLAB:'));
  const present = source.includes('step "MATLAB:');
  assert.deepEqual(skips(source), present ? matlabSkips.flat() : []);
  if (!present) return;
  for (const [index, title] of matlabSteps.entries()) {
    assert.deepEqual(skips(stepBody(source, title)), matlabSkips[index], title);
  }
  const result = runMatlab(source);
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  for (const command of [
    'python3 -I tools/matlab/gen_mex.py --check',
    'mh_style --ci matlab/', 'mh_lint --ci matlab/', 'mh_metric --ci matlab/',
    'gcc -std=c99', 'clang-tidy ', 'cppcheck ',
    'cargo build --offline --locked -j 2 --release -p ricemath-lindblad-capi',
    'mkoctfile --mex',
    'cargo run --offline --locked -j 2 --quiet -p ricemath-lindblad-wasm --example fixture_results',
    'octave ',
  ]) {
    assert.ok(result.stderr.includes(`CALL:${command}`), command);
  }
  assert.ok(result.stderr.includes('matlab/src/mex_core.c'));
  assert.ok(result.stderr.includes('run_tests()'));
  assert.equal(result.stdout.includes('SKIPPED'), false, result.stdout);
  const absent = runMatlab(source, { missing: matlabTools.slice(0, 5) });
  assert.ifError(absent.error);
  assert.equal(absent.status, 0, `${absent.stdout}${absent.stderr}`);
  assert.ok(absent.stderr.includes('CALL:python3 -I tools/matlab/gen_mex.py --check'));
  assert.deepEqual(absent.stdout.split('\n').filter((line) => line.startsWith('SKIPPED')), [
    'SKIPPED: MATLAB: mh_style is not installed',
    'SKIPPED: MATLAB: mh_lint is not installed',
    'SKIPPED: MATLAB: mh_metric is not installed',
    'SKIPPED: MATLAB: mkoctfile is not installed',
    'SKIPPED: MATLAB: octave or mkoctfile is not installed',
  ]);
}

function assertGateContract(source) {
  assert.equal(source.includes('have_go'), false, source);
  assert.equal(source.includes('have()'), false, source);
  const skipped = source.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.deepEqual(skipped.filter((line) => !/SKIPPED: (MATLAB|Excel|XLL|ARM64):/.test(line)), [
    'if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"',
    'if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"',
    '  echo "SKIPPED: setuptools or wheel is not installed"',
    '  echo "SKIPPED: Perl: perlcritic is not installed"',
    '  echo "SKIPPED: Perl: perltidy is not installed"',
    '  echo "SKIPPED: Perl: FFI::Platypus 2.00 is not installed"',
    '  echo "SKIPPED: Perl: Test2::V0 is not installed"',
  ]);
  for (const title of guardedSteps) {
    const body = stepBody(source, title);
    assert.equal(body.includes('have '), false, title);
    assert.equal(body.includes('rustup target list'), false, title);
    assert.equal(/SKIPPED:(?! no C files| no JavaScript files)/.test(body), false, `${title}\n${body}`);
  }
  assertMatlabContract(source);
  assertExcelContract(source);
  const race = stepBody(source, 'Go: tests with the race detector, benchmarks once');
  assert.equal(race.includes('CGO_ENABLED=0'), false, race);
  assert.equal(race.includes('CGO_ENABLED=1'), true, race);
}

const excelSteps = [
  'Excel: functions.json matches the JSDoc',
  'Excel: tsc --strict --noEmit',
  'Excel: eslint (typescript-eslint strict) and prettier --check',
  'Excel: manifest check',
  'Excel: custom functions under Node over the wasm module',
  'Excel: add-in build',
];
const excelSkips = [
  ['else echo "SKIPPED: Excel: node or excel/tools/addin.mjs is missing"; fi'],
  ['  else echo "SKIPPED: Excel: @types/node is not installed (test type check)"; fi',
    'else echo "SKIPPED: Excel: tsc is not installed"; fi'],
  ['else echo "SKIPPED: Excel: eslint or typescript-eslint is not installed"; fi',
    'else echo "SKIPPED: Excel: prettier is not installed"; fi'],
  ['else echo "SKIPPED: Excel: node or excel/manifest.xml is missing"; fi'],
  ['  echo "SKIPPED: Excel: node is not installed"',
    '  echo "SKIPPED: Excel: wasm32-unknown-unknown target is not installed"'],
  ['else echo "SKIPPED: Excel: node, tsc or excel/tools/addin.mjs is missing"; fi'],
];
function assertExcelContract(source) {
  const skips = (text) => text.split('\n').filter((line) => line.includes('SKIPPED: Excel:'));
  const present = source.includes('step "Excel:');
  assert.deepEqual(skips(source), present ? excelSkips.flat() : []);
  if (present) for (const [index, title] of excelSteps.entries()) {
    assert.deepEqual(skips(stepBody(source, title)), excelSkips[index], title);
  }
}

// Given absent optional Excel tools, when only Excel runs, then skips end in GATE GREEN.
// Given malformed lint exceptions, when lint runs without eslint, then file and line are reported.
function runExcel(comment) {
  const root = mkdtempSync(join(tmpdir(), 'lindblad-excel-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'excel'));
    if (comment !== undefined) writeFileSync(join(root, 'excel', 'invalid.ts'), `${comment}\n`);
    const python = spawnSync('python3', ['-c', 'import sys; print(sys.executable)'], { encoding: 'utf8' });
    assert.equal(python.status, 0, python.stderr);
    writeExecutable(bin, 'python3', `exec '${python.stdout.trim()}' "$@"`);
    const source = readFileSync(gate, 'utf8');
    return spawnSync('/bin/bash', ['-euc', [
      'step() { :; }', 'excel_start=$SECONDS', `JS_TOOLS='${root}'`,
      ...excelSteps.map((title) => stepBody(source, title)),
      "printf '\\nGATE GREEN\\n'",
    ].join('\n')], { cwd: root, env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000 });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
test('Excel optional tools skip without relaxing mandatory prerequisites', () => {
  const result = runExcel();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  for (const tool of ['tsc', 'eslint or typescript-eslint', 'prettier', 'node']) {
    assert.ok(result.stdout.includes(`SKIPPED: Excel: ${tool} is not installed`), result.stdout);
  }
  assert.ok(result.stdout.endsWith('GATE GREEN\n'), result.stdout);
});
for (const comment of ['// eslint-disable-next-line', '// eslint-disable-next-line no-console']) {
  test(`Excel rejects malformed exception: ${comment}`, () => {
    const result = runExcel(comment);
    assert.ifError(result.error);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /excel\/invalid.ts:1: lint exception needs a rule and -- <reason>/);
  });
}
test('Excel skip cannot be moved to a mandatory step', () => {
  const source = readFileSync(gate, 'utf8');
  const skip = excelSkips[0][0];
  assert.throws(() => assertGateContract(source.replace(skip, 'fi').replace(
    'step "C lint v1"', `step "C lint v1"\n${skip}`,
  )));
});

test('named steps do not skip a missing tool or Rust target', () => {
  assertGateContract(readFileSync(gate, 'utf8'));
});

function pinProgram() {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "workflow actions are pinned by full commit hash"');
  assert.ok(start >= 0);
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(end > start);
  return [
    'step() { printf "\\n== %s\\n" "$*"; }',
    'fail() { printf "gate: ERROR: %s\\n" "$*" >&2; exit 1; }',
    source.slice(start, end),
  ].join('\n');
}

function runPin(directory) {
  return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', pinProgram()], {
    cwd: directory,
    encoding: 'utf8',
    timeout: 5000,
  });
}

function withWorkflow(files, check) {
  const root = mkdtempSync(join(tmpdir(), 'lindblad-pin-'));
  try {
    const folder = join(root, '.github', 'workflows');
    mkdirSync(folder, { recursive: true });
    for (const [name, text] of Object.entries(files)) {
      writeFileSync(join(folder, name), text);
    }
    check(runPin(root));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const hash = 'a'.repeat(40);

test('a folder with no workflow passes the pin step', () => {
  withWorkflow({}, (result) => {
    assert.ifError(result.error);
    const output = `${result.stdout}${result.stderr}`;
    assert.equal(result.status, 0, output);
  });
});

test('this repository workflow passes the pin step', () => {
  const result = runPin(repo);
  assert.ifError(result.error);
  const output = `${result.stdout}${result.stderr}`;
  assert.equal(result.status, 0, output);
});

test('an unpinned uses line fails the pin step', () => {
  withWorkflow({ 'ci.yml': '      - uses: actions/checkout@v4\n' }, (result) => {
    assert.ifError(result.error);
    const output = `${result.stdout}${result.stderr}`;
    assert.equal(result.status, 1, output);
    assert.equal(output.includes('@v4'), true, output);
    assert.equal(output.includes('GATE GREEN'), false, output);
    assert.equal(output.includes('SKIPPED'), false, output);
  });
});

test('a pinned uses line passes the pin step', () => {
  const text = [
    `      - uses: actions/checkout@${hash} # v4`,
    `      - uses: actions/setup-go/tool@${hash} # v5.0.2`,
    '      # uses: actions/checkout@v4',
    '',
  ].join('\n');
  withWorkflow({ 'ci.yml': text }, (result) => {
    assert.ifError(result.error);
    const output = `${result.stdout}${result.stderr}`;
    assert.equal(result.status, 0, output);
  });
});

test('a full hash without a tag fails the pin step', () => {
  withWorkflow({ 'ci.yml': `      - uses: actions/checkout@${hash}\n` }, (result) => {
    assert.ifError(result.error);
    const output = `${result.stdout}${result.stderr}`;
    assert.equal(result.status, 1, output);
  });
});

test('one unpinned line fails when another line is pinned', () => {
  const text = [
    `      - uses: actions/checkout@${hash} # v4`,
    '      - uses: actions/setup-node@v4',
    '',
  ].join('\n');
  withWorkflow({ 'ci.yml': text }, (result) => {
    assert.ifError(result.error);
    const output = `${result.stdout}${result.stderr}`;
    assert.equal(result.status, 1, output);
    assert.equal(output.includes('@v4'), true, output);
  });
});

test('an unpinned yaml file is outside the yml pin check', () => {
  withWorkflow({ 'ci.yaml': '      - uses: actions/checkout@v4\n' }, (result) => {
    assert.ifError(result.error);
    const output = `${result.stdout}${result.stderr}`;
    assert.equal(result.status, 0, output);
  });
});

function releaseProgram() {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.ok(start >= 0);
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(end > start);
  return [
    'step() { printf "\\n== %s\\n" "$*"; }',
    source.slice(start, end),
  ].join('\n');
}

function runRelease(edit) {
  const root = mkdtempSync(join(tmpdir(), 'lindblad-release-'));
  try {
    for (const name of ['CITATION.cff', '.zenodo.json']) {
      writeFileSync(join(root, name), edit(name, readFileSync(join(repo, name), 'utf8')));
    }
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', releaseProgram()], {
      cwd: root,
      encoding: 'utf8',
      timeout: 10000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('the real release files pass the release step', () => {
  const result = runRelease((name, text) => text);
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
});

test('a filled doi in .zenodo.json fails the release step', () => {
  const result = runRelease((name, text) =>
    name === '.zenodo.json' ? text.replace('"doi": ""', '"doi": "10.1/x"') : text);
  assert.ifError(result.error);
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
});

test('a filled doi in CITATION.cff fails the release step', () => {
  const result = runRelease((name, text) =>
    name === 'CITATION.cff' ? `${text}doi: "10.1/x"\n` : text);
  assert.ifError(result.error);
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
});

// Given gate-setup.sh, when read, then it installs no tool: the gate image has every tool.
test('gate-setup.sh installs no tool', () => {
  const setup = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8');
  for (const word of [
    'apt-get', 'sudo', 'npm install', 'go install', 'pip install', 'rustup', 'cmake',
    'git clone', 'cargo install', 'curl', 'wget',
  ]) {
    assert.equal(setup.includes(word), false, 'setup installs with ' + word);
  }
  assert.equal(setup.includes('cargo fetch --locked --manifest-path "$folder/Cargo.toml"'), true);
});

const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046';

// Given each gate job, when read, then it runs in the shared image by digest with a full checkout.
for (const file of ['ci.yml', 'release.yml']) {
  test(`${file} gate job uses the shared image by digest, fetch-depth 0 and safe.directory`, () => {
    const workflow = readFileSync(join(repo, '.github/workflows/' + file), 'utf8');
    const lines = workflow.split('\n');
    assert.ok(lines.includes(`      image: ${gateImage}`), 'image is not the pinned digest');
    assert.match(workflow, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n/);
    assert.ok(lines.includes('          fetch-depth: 0'), 'checkout is not a full checkout');
    assert.ok(
      lines.includes('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"'),
      'safe.directory line is missing',
    );
    assert.ok(lines.includes('      - run: nice -n 10 tools/gate.sh'), 'gate step is missing');
    for (const word of ['dtolnay/rust-toolchain', 'setup-node', 'setup-go', 'rustup toolchain install']) {
      assert.equal(workflow.includes(word), false, 'job installs with ' + word);
    }
  });
}

// Given the release workflow, when inspected, then it provisions and runs the complete gate.
test('release workflow installs pinned tools and runs the prerequisite tests and gate', () => {
  const workflow = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  const setup = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.ok(setup.includes('pyright==1.1.414 ruff==0.17.6 pytest==9.0.2'));
  for (const line of [
    'name: gate',
    'on:',
    '  push:',
    "    branches: [main, 'dev-*', 'release/**']",
    "    tags: ['**']",
    '  pull_request:',
    'concurrency:',
    '  group: gate-${{ github.ref }}',
    "  cancel-in-progress: ${{ !startsWith(github.ref, 'refs/tags/') && !startsWith(github.ref, 'refs/heads/release/') }}",
    'permissions:',
    '  contents: read',
    '  gate:',
    '    runs-on: ubuntu-24.04',
    '      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1',
    '          rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt',
    '          rustup default 1.100.1',
    '      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0',
    '          node-version: 22',
    '      - uses: actions/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7.1.0',
    "          go-version: '1.26.11'",
    '          cache: false',
    '      - run: bash .github/workflows/gate-setup.sh',
    '      - run: node --test .github/workflows/gate-prerequisites.mjs',
    '      - run: nice -n 10 tools/gate.sh',
  ]) {
    assert.ok(workflow.split('\n').includes(line), line);
  }
  assert.equal(workflow.includes('dtolnay/rust-toolchain'), false);
});


// Given the existing gate, when MATLAB tooling steps are added, then only their specified skips pass.
// This shell fixture models optional tooling, not numerical oracle values.
const matlabFixture = `
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric; do
  if command -v "$tool" >/dev/null 2>&1; then
    if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab/
    else "$tool" --brief matlab/; fi
  else echo "SKIPPED: MATLAB: $tool is not installed"; fi
done
step "MATLAB: MEX gateway C lint"
if ! command -v mkoctfile >/dev/null 2>&1; then
  echo "SKIPPED: MATLAB: mkoctfile is not installed"
else
  gcc -std=c99 -c matlab/src/mex_core.c -o /dev/null
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy matlab/src/mex_core.c
  else echo "SKIPPED: MATLAB: clang-tidy is not installed"; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck matlab/src/mex_core.c
  else echo "SKIPPED: MATLAB: cppcheck is not installed"; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if ! command -v octave >/dev/null 2>&1 || ! command -v mkoctfile >/dev/null 2>&1; then
  echo "SKIPPED: MATLAB: octave or mkoctfile is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-lindblad-capi
  mkoctfile --mex matlab/src/mex_core.c
  cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/matlab/fixture_results.tsv
  octave --eval "exit(run_tests())"
fi
`;

function withMatlab(fixture = matlabFixture) {
  return readFileSync(gate, 'utf8').replace(/\nstep "MATLAB:[\s\S]*?(?=\nprintf '\\nGATE GREEN)/, '')
    .replace("printf '\\nGATE GREEN", `${fixture}\nprintf '\\nGATE GREEN`);
}

test('representative MATLAB gate passes the prerequisite contract', () => {
  assertGateContract(withMatlab());
});

// Given forbidden skips, when the contract is checked, then each mutation fails.
for (const line of [
  'echo "SKIPPED: unrelated tool"',
  'echo "SKIPPED: MATLAB: unknown tool is not installed"',
  'echo "SKIPPED: MATLAB: generation is unavailable"',
]) {
  test(`rejects ${line}`, () => {
    assert.throws(() => assertGateContract(`${withMatlab()}\n${line}\n`));
  });
}

test('removing an existing optional skip fails the contract', () => {
  assert.throws(() => assertGateContract(withMatlab().replace(
    '  echo "SKIPPED: Perl: perlcritic is not installed"', '',
  )));
});


// Given a removed mandatory check, when that tool is missing, then the prerequisite proof fails.
test('a missing mandatory tool check cannot pass the prerequisite proof', () => {
  const source = readFileSync(gate, 'utf8').replace('nm node pyright python3', 'nm pyright python3');
  assert.throws(() => assertEarlyFailure(
    runGate({ missingTool: 'node', source }), 'required tool node is not installed',
  ));
});

// Given MATLAB tools, when a required command is removed, then the contract fails.
for (const command of [
  'python3 -I tools/matlab/gen_mex.py --check',
  '"$tool" --ci matlab/',
  'gcc -std=c99 -c matlab/src/mex_core.c -o /dev/null',
  'clang-tidy matlab/src/mex_core.c',
  'cppcheck matlab/src/mex_core.c',
  'cargo build --offline --locked $J --release -p ricemath-lindblad-capi',
  'mkoctfile --mex matlab/src/mex_core.c',
  'cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results',
  'octave --eval "exit(run_tests())"',
]) {
  test(`MATLAB contract requires ${command}`, () => {
    assert.throws(() => assertGateContract(withMatlab(matlabFixture.replace(command, ':'))));
  });
}

test('MATLAB generation cannot be conditional on optional tooling', () => {
  assert.throws(() => assertGateContract(withMatlab().replace(
    'python3 -I tools/matlab/gen_mex.py --check',
    'if command -v octave >/dev/null 2>&1; then python3 -I tools/matlab/gen_mex.py --check; fi',
  )));
});

test('an allowed MATLAB skip cannot be moved into generation', () => {
  const line = '  echo "SKIPPED: MATLAB: mkoctfile is not installed"';
  const source = withMatlab().replace(line, ':').replace(
    'python3 -I tools/matlab/gen_mex.py --check',
    `python3 -I tools/matlab/gen_mex.py --check\n${line}`,
  );
  assert.throws(() => assertGateContract(source));
});

// Given each optional tool absence, when MATLAB steps run, then only the affected work skips.
for (const tool of matlabTools.slice(0, 5).concat(['clang-tidy', 'cppcheck'])) {
  test(`MATLAB handles missing ${tool} without skipping generation`, () => {
    const source = readFileSync(gate, 'utf8');
    const result = runMatlab(source.includes('step "MATLAB:') ? source : withMatlab(), {
      missing: [tool],
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    const skipped = tool === 'octave' ? 'octave or mkoctfile' : tool;
    const expected = [`SKIPPED: MATLAB: ${skipped} is not installed`];
    if (tool === 'mkoctfile') expected.push('SKIPPED: MATLAB: octave or mkoctfile is not installed');
    assert.deepEqual(result.stdout.split('\n').filter((line) => line.startsWith('SKIPPED')), expected);
    assert.ok(result.stderr.includes('CALL:python3 -I tools/matlab/gen_mex.py --check'));
    for (const other of ['mh_style', 'mh_lint', 'mh_metric']) {
      assert.equal(result.stderr.includes(`CALL:${other} --ci matlab/`), other !== tool);
    }
    assert.equal(result.stderr.includes('CALL:octave '), !['octave', 'mkoctfile'].includes(tool));
    assert.equal(result.stderr.includes('CALL:gcc '), tool !== 'mkoctfile');
  });
}

test('older miss_hit tools use --brief', () => {
  const source = readFileSync(gate, 'utf8');
  const result = runMatlab(source.includes('step "MATLAB:') ? source : withMatlab(), { ci: false });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  for (const tool of ['mh_style', 'mh_lint', 'mh_metric']) {
    assert.ok(result.stderr.includes(`CALL:${tool} --brief matlab/`));
  }
});

// Given installed tooling that fails, when MATLAB steps run, then failure propagates.
for (const tool of ['python3', 'mh_style', 'mh_lint', 'mh_metric', 'gcc', 'clang-tidy',
  'cppcheck', 'cargo', 'mkoctfile', 'octave']) {
  test(`MATLAB propagates ${tool} failure`, () => {
    const source = readFileSync(gate, 'utf8');
    const result = runMatlab(source.includes('step "MATLAB:') ? source : withMatlab(), { failure: tool });
    assert.ifError(result.error);
    assert.equal(result.status, 9, `${result.stdout}${result.stderr}`);
    assert.equal(result.stdout.includes('GATE GREEN'), false, result.stdout);
  });
}
