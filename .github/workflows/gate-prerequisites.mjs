// Given a missing prerequisite, when the real gate runs, then it must fail clearly.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const targets = ['thumbv7em-none-eabihf', 'aarch64-unknown-linux-gnu', 'wasm32-unknown-unknown'];
const tools = ['rustup', 'rustc', 'cargo', 'grep', 'python3', 'gcc', 'g++', 'clang-tidy',
  'cppcheck', 'node', 'tsc', 'ruff', 'cc', 'c++', 'go', 'gofumpt', 'goimports',
  'staticcheck', 'golangci-lint', 'maturin', 'aarch64-linux-gnu-gcc', 'find', 'sort',
  'cmp', 'awk', 'diff', 'head', 'mkdir', 'dirname',
  'perl', 'podchecker', 'perlcritic', 'perltidy', 'prove'];
const grep = '/usr/bin/grep';

function run({ missingTarget, missingTool, rustupFailure = false, sharedTsc = false }) {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const tool of [...tools, 'qemu-aarch64']) {
      if (tool === missingTool) continue;
      const directory = tool === 'tsc' && sharedTsc
        ? join(root, '.local/share/ricemath-js-tools/node_modules/.bin') : bin;
      mkdirSync(directory, { recursive: true });
      const path = join(directory, tool);
      if (tool === 'grep') {
        symlinkSync(grep, path);
        continue;
      }
      let body = 'exit 0';
      if (tool === 'rustup') {
        body = rustupFailure ? 'exit 9' : `printf '%s\\n' ${targets.filter(t => t !== missingTarget).join(' ')}`;
      }
      if (tool === 'cargo') body = 'echo "unexpected cargo invocation" >&2; exit 73';
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    return spawnSync('/bin/bash', [gate], {
      cwd: resolve(root),
      env: { HOME: root, PATH: bin },
      encoding: 'utf8',
      timeout: 2000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function check(result, message) {
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 1);
  const output = result.stdout + result.stderr;
  assert.ok(output.includes(message), output);
  assert.doesNotMatch(output, /SKIPPED|gate: green|unexpected cargo invocation/);
}

for (const target of targets) {
  test(`missing Rust target ${target} fails before a build`, () => {
    check(run({ missingTarget: target }), `required Rust target ${target} is not installed`);
  });
}
for (const tool of tools) {
  test(`missing tool ${tool} fails before a build`, () => {
    check(run({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
test('missing QEMU fails before a build', () => {
  check(run({ missingTool: 'qemu-aarch64' }), 'required tool qemu-aarch64-static or qemu-aarch64 is not installed');
});
test('Rust target discovery failure is diagnosed', () => {
  check(run({ rustupFailure: true }), 'cannot list installed Rust targets');
});
test('shared TypeScript installation is found before checking subsequent tools', () => {
  check(run({ sharedTsc: true, missingTool: 'ruff' }), 'required tool ruff is not installed');
});

// Given POD output, when the gate checks it, then only diagnostics cause failure.
const gateSource = readFileSync(gate, 'utf8');
const podChecks = gateSource.slice(
  gateSource.indexOf("for f in $(find perl -type f -name '*.pm' | sort); do"),
  gateSource.indexOf('step "Perl: perlcritic'),
);

function runPodChecks(output, status = 0) {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-pod-'));
  try {
    mkdirSync(join(root, 'perl'));
    writeFileSync(join(root, 'perl/Error.pm'), '=head1 NAME\n\nError - example\n\n=cut\n');
    const prefix = output === undefined ? ''
      : `podchecker() { printf '%s\\n' '${output}'; return ${status}; }\n`;
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', prefix + podChecks], {
      cwd: root, encoding: 'utf8', timeout: 2000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('successful POD validation of Error.pm passes', () => {
  const result = runPodChecks();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const severity of ['WARNING', 'ERROR']) {
  test(`POD ${severity} diagnostic fails even with a successful checker exit`, () => {
    const diagnostic = `*** ${severity}: invalid POD at line 1 in file perl/Error.pm`;
    const result = runPodChecks(diagnostic);
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.ok(result.stderr.includes(diagnostic));
  });
}
test('unsuccessful POD checker exit fails without a diagnostic prefix', () => {
  const result = runPodChecks('podchecker failed', 2);
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.ok(result.stderr.includes('podchecker failed'));
});

// Given a read-only home, when Go analyzers run, then caches use the build directory.
test('Go analyzer caches stay in the checkout build directory', () => {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-go-cache-'));
  try {
    mkdirSync(join(root, 'go'));
    const checks = gateSource.slice(
      gateSource.indexOf('step "Go: staticcheck and golangci-lint"'),
      gateSource.indexOf('step "Go: tests with the race detector'),
    );
    const result = spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', `
      step() { :; }
      staticcheck() { test "$STATICCHECK_CACHE" = "${root}/target/staticcheck"; }
      golangci-lint() { test "$GOLANGCI_LINT_CACHE" = "${root}/target/golangci-lint"; }
      ${checks}
    `], {
      cwd: root, encoding: 'utf8', timeout: 2000,
      env: { ...process.env, STATICCHECK_CACHE: '/unwritable', GOLANGCI_LINT_CACHE: '/unwritable' },
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
