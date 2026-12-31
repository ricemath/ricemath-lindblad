// Missing prerequisites must stop the gate before any build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const repo = fileURLToPath(new URL('../..', import.meta.url));
const source = readFileSync(gate, 'utf8');
const tools = `aarch64-linux-gnu-gcc ar as awk bash c++ cargo cat cc chmod clang-tidy
cmp cobc cp cppcheck cut diff dirname dotnet eslint find g++ gcc gfortran git go
gofumpt goimports golangci-lint grep head jar java javac javadoc kotlinc ld ln make
maturin mh_lint mh_metric mh_style mkdir mkfifo mkoctfile mktemp nm node octave perl
perlcritic perltidy php pkg-config podchecker prettier prove pyright python3
qemu-aarch64 R readelf readlink Rscript ruff rustc rustup sed sh sort staticcheck
swift swiftc tail tar tee touch tsc uname wine x86_64-w64-mingw32-gcc`.split(/\s+/);
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown',
  'aarch64-unknown-linux-gnu', 'x86_64-pc-windows-gnu'];

function writeExecutable(directory, name, body) {
  const path = join(directory, name);
  writeFileSync(path, `#!/bin/bash\n${body}\n`);
  chmodSync(path, 0o755);
}

function runGate({ missing = [], rustupFailure = false, scoped = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'lindblad-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    mkdirSync(join(root, '.local/share/ricemath-js-tools/node_modules/@types/node'), { recursive: true });
    for (const tool of tools) {
      if (missing.includes(tool)) continue;
      let body = 'exit 0';
      if (tool === 'dirname') body = 'printf "%s\\n" "${1%/*}"';
      if (tool === 'rustup') body = rustupFailure ? 'exit 9' :
        `printf '%s\\n' ${targets.filter((name) => !missing.includes(name)).join(' ')}`;
      if (tool === 'cargo') body = [
        'case "$1" in',
        ...['fmt', 'clippy'].map((name) => `${name}) exit ${missing.includes(name) ? 1 : 0} ;;`),
        '*) echo unexpected-build >&2; exit 73 ;;', 'esac',
      ].join('\n');
      for (const [program, modules] of Object.entries({
        python3: ['pytest', 'pip', 'venv'], perl: ['FFI::Platypus', 'Test2::V0'],
        Rscript: ['testthat', 'codetools'], php: ['ffi'],
      })) {
        if (tool !== program) continue;
        body = modules.filter((name) => missing.includes(name)).map((name) =>
          `[[ "$*" != *'${name}'* ]] || exit 1`).concat('exit 0').join('\n');
      }
      writeExecutable(bin, tool, body);
    }
    if (missing.includes('@types/node')) rmSync(join(root, '.local/share/ricemath-js-tools/node_modules/@types/node'));
    // Execute the actual startup prefix. No build or whole-gate command runs in these tests.
    const boundary = source.indexOf('\npython3 -I tools/parts.py --write');
    assert.ok(boundary > 0);
    writeFileSync(join(root, 'tools/gate.sh'), source.slice(0, boundary) + '\nprintf "PREFLIGHT PASSED\\n"\n');
    return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
      env: { HOME: root, PATH: bin, ...(scoped ? { SKYBUILD_REVIEW_BASE: 'test' } : {}) },
      encoding: 'utf8', timeout: 5000,
    });
  } finally { rmSync(root, { recursive: true, force: true }); }
}

function assertEarlyFailure(result, names) {
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  const output = result.stdout + result.stderr;
  assert.equal(result.status, 1, output);
  for (const name of names) assert.ok(output.includes(`MISSING TOOL: ${name}\n`), output);
  assert.doesNotMatch(output, /SKIPPED|GATE GREEN|unexpected-build|PREFLIGHT PASSED|== /);
}

// Given a missing prerequisite, when the gate starts, then it names it and exits 1 before a step.
for (const name of [...tools, ...targets, 'fmt', 'clippy', 'pytest', 'pip', 'venv',
  'FFI::Platypus', 'Test2::V0', 'testthat', 'codetools', 'ffi', '@types/node']) {
  test(`missing prerequisite ${name} stops before a build`, () => {
    assertEarlyFailure(runGate({ missing: [name] }), [name]);
  });
}
test('all missing prerequisites are reported together', () => {
  const missing = ['node', 'maturin', 'octave', 'pytest', 'testthat'];
  assertEarlyFailure(runGate({ missing }), missing);
});
test('scoped review checks prerequisites before running any step', () => {
  assertEarlyFailure(runGate({ missing: ['node'], scoped: true }), ['node']);
});
test('Rust target discovery failure is diagnosed', () => {
  assertEarlyFailure(runGate({ rustupFailure: true }), ['Rust target list']);
});
test('all prerequisites present passes without the maturin or build Python modules', () => {
  const result = runGate();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.ok(result.stdout.endsWith('PREFLIGHT PASSED\n'));
  assert.doesNotMatch(source, /import (maturin|build)\b/);
});

function stepBody(text, title) {
  const marker = `step "${title}"`;
  const start = text.indexOf(marker);
  assert.ok(start >= 0, marker);
  const next = text.indexOf('\nstep "', start + marker.length);
  return text.slice(start, next === -1 ? text.length : next);
}

// Given the gate scripts, when inspected, then no script skips a missing prerequisite.
test('gate and called scripts contain no missing-tool skips', () => {
  for (const path of ['tools/gate.sh', 'tools/lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
    assert.doesNotMatch(readFileSync(join(repo, path), 'utf8'), /SKIPPED|no maturin:/, path);
  }
  assert.ok(source.indexOf('export RICEMATH_REPO_TESTS=1') < source.indexOf('step "cargo test"'));
});
for (const comment of ['// eslint-disable-next-line', '// eslint-disable-next-line no-console']) {
  test(`Excel rejects malformed exception: ${comment}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'lindblad-excel-lint-'));
    try {
      mkdirSync(join(root, 'excel'));
      writeFileSync(join(root, 'excel/invalid.ts'), `${comment}\n`);
      const body = readFileSync(join(repo, 'tools/lint.sh'), 'utf8').split('lint_excel() {\n')[1].split('\n}')[0];
      const result = spawnSync('/bin/bash', ['-euc', body], { cwd: root, encoding: 'utf8', timeout: 5000 });
      assert.ifError(result.error);
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, /excel\/invalid.ts:1: lint exception needs a rule and -- <reason>/);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });
}

test('Excel gate retains its ESLint configuration and fails on findings or a missing tool', () => {
  const source = readFileSync(gate, 'utf8');
  const body = stepBody(source, 'Excel: eslint (typescript-eslint strict)');
  const command = 'eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests';
  assert.ok(body.split('\n').includes(command));
  for (const status of [0, 9, undefined]) {
    const root = mkdtempSync(join(tmpdir(), 'lindblad-excel-eslint-'));
    try {
      const bin = join(root, 'bin');
      mkdirSync(bin);
      if (status !== undefined) writeExecutable(bin, 'eslint', [
        'printf "ARG:%s\\n" "$@"', `exit ${status}`,
      ].join('\n'));
      const result = spawnSync('/bin/bash', ['-euc', [
        'step() { :; }', body, 'echo ESLINT_PASSED',
      ].join('\n')], { cwd: root, env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000 });
      assert.ifError(result.error);
      assert.equal(result.status, status ?? 127, result.stdout + result.stderr);
      assert.equal(result.stdout.includes('ESLINT_PASSED'), status === 0);
      if (status !== undefined) assert.deepEqual(result.stdout.split('\n').filter((line) => line.startsWith('ARG:')), [
        'ARG:--config', 'ARG:excel/eslint.config.mjs', 'ARG:--max-warnings', 'ARG:0',
        'ARG:excel/src', 'ARG:excel/tests',
      ]);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }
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

const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';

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
    // Only the gate job is checked: the publish jobs of release.yml keep their own toolchain steps.
    const gateJob = workflow.includes('\n  publish-crate:')
      ? workflow.slice(0, workflow.indexOf('\n  publish-crate:'))
      : workflow;
    for (const word of ['dtolnay/rust-toolchain', 'setup-node', 'setup-go', 'rustup toolchain install']) {
      assert.equal(gateJob.includes(word), false, 'gate job installs with ' + word);
    }
  });
}

// Given the gate workflow, when inspected, then it runs the prerequisite tests and the gate in the shared image.
test('gate workflow runs the prerequisite tests and the gate in the shared image', () => {
  const workflow = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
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
    '    container:',
    `      image: ${gateImage}`,
    '    steps:',
    '      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1',
    '        with:',
    '          fetch-depth: 0',
    '      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    '      - run: bash .github/workflows/gate-setup.sh',
    '      - run: node --test .github/workflows/gate-prerequisites.mjs',
    '      - run: nice -n 10 tools/gate.sh',
  ]) {
    assert.ok(workflow.split('\n').includes(line), line);
  }
});


// Given the existing gate, when MATLAB tooling steps are added, then only their specified skips pass.
// This shell fixture models optional tooling, not numerical oracle values.
const matlabFixture = `
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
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
    '  echo "SKIPPED: Perl: FFI::Platypus 2.00 is not installed"', '',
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
  const line = '  echo "SKIPPED: MATLAB: octave or mkoctfile is not installed"';
  const source = withMatlab().replace(line, ':').replace(
    'python3 -I tools/matlab/gen_mex.py --check',
    `python3 -I tools/matlab/gen_mex.py --check\n${line}`,
  );
  assert.throws(() => assertGateContract(source));
});

// Given each optional tool absence, when MATLAB steps run, then only the affected work skips.
for (const tool of ['mkoctfile', 'octave']) {
  test(`MATLAB handles missing ${tool} without skipping generation`, () => {
    const source = readFileSync(gate, 'utf8');
    const result = runMatlab(source.includes('step "MATLAB:') ? source : withMatlab(), {
      missing: [tool],
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    const skipped = 'octave or mkoctfile';
    const expected = [`SKIPPED: MATLAB: ${skipped} is not installed`];
    assert.deepEqual(result.stdout.split('\n').filter((line) => line.startsWith('SKIPPED')), expected);
    assert.ok(result.stderr.includes('CALL:python3 -I tools/matlab/gen_mex.py --check'));
    assert.equal(result.stderr.includes('CALL:octave '), !['octave', 'mkoctfile'].includes(tool));
  });
}

// Given installed tooling that fails, when MATLAB steps run, then failure propagates.
for (const tool of ['python3', 'cargo', 'mkoctfile', 'octave']) {
  test(`MATLAB propagates ${tool} failure`, () => {
    const source = readFileSync(gate, 'utf8');
    const result = runMatlab(source.includes('step "MATLAB:') ? source : withMatlab(), { failure: tool });
    assert.ifError(result.error);
    assert.equal(result.status, 9, `${result.stdout}${result.stderr}`);
    assert.equal(result.stdout.includes('GATE GREEN'), false, result.stdout);
  });
}
