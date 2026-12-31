// Isolated checks of the language selector and required tools; no native library is needed.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = fileURLToPath(new URL('..', import.meta.url));
function run(command, args, cwd, env) {
  const result = spawnSync(command, args, { cwd, env, encoding: 'utf8', timeout: 10000 });
  assert.ifError(result.error);
  return result;
}
function fixture(check) {
  if (!existsSync(join(root, 'tools'))) {
    console.log('tools/ is absent from this package; lint script test omitted');
    return;
  }
  assert.ok(existsSync(join(root, 'tools/lint.sh')), 'tools/lint.sh is missing');
  const directory = mkdtempSync(join(tmpdir(), 'lindblad-lint-'));
  try {
    for (const folder of ['tools', 'wasm', 'php', 'bin', 'home']) mkdirSync(join(directory, folder));
    copyFileSync(join(root, 'tools/lint.sh'), join(directory, 'tools/lint.sh'));
    writeFileSync(join(directory, 'wasm/base.js'), 'void 0;\n');
    writeFileSync(join(directory, 'php/base.php'), '<?php\n');
    const env = { HOME: join(directory, 'home'), PATH: join(directory, 'bin'), LC_ALL: 'C' };
    for (const tool of ['dirname', 'mktemp', 'mkfifo', 'mkdir', 'git', 'cut', 'sort', 'grep', 'cat', 'touch', 'rm', 'find', 'sed']) {
      const found = run('/bin/sh', ['-c', `command -v ${tool}`], directory, { PATH: '/usr/bin:/bin' });
      assert.equal(found.status, 0, tool);
      symlinkSync(found.stdout.trim(), join(directory, 'bin', tool));
    }
    const git = (...args) => {
      const result = run(join(directory, 'bin/git'), args, directory, env);
      assert.equal(result.status, 0, result.stderr);
    };
    git('init', '-q');
    git('add', 'tools', 'wasm', 'php');
    git('-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '-qm', 'initial');
    git('update-ref', 'refs/remotes/origin/main', 'HEAD');
    const stub = (name, status) => {
      const path = join(directory, 'bin', name);
      writeFileSync(path, `#!/bin/sh\nprintf '%s\\n' '${name}' "$@" >> '${directory}/calls'\necho CALL:${name} "$@"\nexit ${status}\n`);
      chmodSync(path, 0o755);
    };
    const lint = (...args) => run('/bin/sh', ['tools/lint.sh', ...args], directory, env);
    check({ directory, git, stub, lint, env });
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}
test('clean branch names no language', () => fixture(({ lint }) => {
  const result = lint();
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '');
}));
test('untracked language file selects and checks only that language', () => fixture(({ directory, stub, lint }) => {
  stub('node', 0);
  writeFileSync(join(directory, 'wasm/new.js'), 'void 1;\n');
  const result = lint();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /lint: wasm is done/);
  assert.doesNotMatch(result.stdout, /lint: php/);
  assert.match(readFileSync(join(directory, 'calls'), 'utf8'), /wasm\/new.js/);
}));
test('committed and tracked changes select only their language', () => fixture(({ directory, git, stub, lint }) => {
  stub('php', 0);
  writeFileSync(join(directory, 'php/base.php'), '<?php // changed\n');
  assert.match(lint().stdout, /lint: php is done/);
  git('add', 'php');
  git('-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '-qm', 'change');
  const result = lint();
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /lint: php is done/);
  assert.doesNotMatch(result.stdout, /lint: wasm/);
}));
test('finding exits one and names the language', () => fixture(({ stub, lint }) => {
  stub('node', 9);
  const result = lint('wasm');
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stdout, /lint: wasm has findings/);
}));
test('deleted tracked files do not reach the linter', () => fixture(({ directory, stub, lint }) => {
  stub('node', 0);
  rmSync(join(directory, 'wasm/base.js'));
  writeFileSync(join(directory, 'wasm/new.js'), 'void 1;\n');
  const result = lint();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const calls = readFileSync(join(directory, 'calls'), 'utf8');
  assert.match(calls, /wasm\/new.js/);
  assert.doesNotMatch(calls, /wasm\/base.js/);
}));
test('missing required tool fails', () => fixture(({ lint }) => {
  const result = lint('wasm');
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stdout, /node.*not found/);
  assert.match(result.stdout, /lint: wasm has findings/);
}));
test('all checks continue after failure and list checks without tools', () => fixture(({ stub, lint }) => {
  stub('node', 9);
  stub('php', 0);
  const listed = lint('--list');
  assert.equal(listed.status, 0, listed.stderr);
  assert.equal(listed.stdout, 'wasm\nphp\n');
  const result = lint('--all');
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stdout, /lint: wasm has findings/);
  assert.match(result.stdout, /lint: php is done/);
}));

for (const language of ['matlab', 'excel']) {
  const tools = language === 'matlab' ? ['mh_style', 'mh_lint', 'mh_metric', 'mkoctfile', 'gcc', 'clang-tidy', 'cppcheck'] : ['tsc', 'eslint', 'prettier'];
  for (const failure of [undefined, ...tools]) {
    test(`${language} invokes moved checks and propagates ${failure ?? 'no'} failure`, () => fixture(({ directory, stub, lint, env }) => {
      mkdirSync(join(directory, language));
      symlinkSync('/bin/bash', join(directory, 'bin/bash'));
      stub('python3', 0);
      env.RICEMATH_JS_TOOLS = join(directory, 'js');
      mkdirSync(join(directory, 'js/node_modules/@types/node'), { recursive: true });
      for (const tool of tools) stub(tool, tool === failure ? 9 : 0);
      const result = lint(language);
      assert.equal(result.status, failure === undefined ? 0 : 1, result.stdout + result.stderr);
      const calls = readFileSync(join(directory, 'calls'), 'utf8');
      for (const tool of tools.slice(0, failure === undefined ? tools.length : tools.indexOf(failure) + 1)) {
        assert.ok(calls.includes(tool), calls);
      }
      if (failure !== undefined) {
        assert.match(result.stdout, new RegExp(`lint: ${language} has findings`));
        for (const later of tools.slice(tools.indexOf(failure) + 1)) assert.ok(!calls.includes(later), calls);
      }
      if (language === 'excel' && failure === undefined) {
        assert.match(calls, /excel\/eslint.config.mjs/);
        assert.match(calls, /--max-warnings\n0/);
        assert.match(calls, /--check\nexcel/);
      }
    }));
  }
}
if (process.env.LINT_CLEAN_ENV !== '1') {
  test('script tests pass with empty HOME and system-only PATH', () => {
    const home = mkdtempSync(join(tmpdir(), 'lindblad-lint-home-'));
    try {
      const result = run(process.execPath, ['--test', fileURLToPath(import.meta.url)], root,
        { HOME: home, PATH: '/usr/bin:/bin', LINT_CLEAN_ENV: '1' });
      assert.equal(result.status, 0, result.stdout + result.stderr);
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
}
test('repository-only tests pass in a package without tools', () => {
  if (!existsSync(join(root, 'tools'))) {
    console.log('tools/ is absent from this package; package guard test omitted');
    return;
  }
  const directory = mkdtempSync(join(tmpdir(), 'lindblad-lint-package-'));
  try {
    mkdirSync(join(directory, 'tests'));
    const script = join(directory, 'tests/lint_script.mjs');
    copyFileSync(fileURLToPath(import.meta.url), script);
    const result = run(process.execPath, ['--test', script], directory,
      { HOME: directory, PATH: '/usr/bin:/bin', LINT_CLEAN_ENV: '1' });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout, /tools\/ is absent from this package/);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
