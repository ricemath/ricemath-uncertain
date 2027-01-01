// Given a missing prerequisite, when the real gate runs, then it must fail clearly.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const targets = ['thumbv7em-none-eabihf', 'aarch64-unknown-linux-gnu', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const tools = [
  'rustup', 'rustc', 'cargo', 'grep', 'python3', 'gcc', 'g++', 'clang-tidy', 'cppcheck', 'node',
  'tsc', 'ruff', 'cc', 'c++', 'go', 'gofmt', 'gofumpt', 'goimports', 'staticcheck',
  'golangci-lint', 'maturin', 'aarch64-linux-gnu-gcc', 'find', 'sort', 'cmp', 'awk', 'diff',
  'head', 'mkdir', 'dirname', 'basename', 'perl', 'podchecker', 'perlcritic', 'perltidy', 'prove',
  'cobc', 'java', 'javac', 'javadoc', 'jar', 'dotnet', 'bash', 'sh', 'sed', 'cat', 'cp', 'mv',
  'mktemp', 'tar', 'make', 'nice', 'env', 'git', 'pkg-config', 'cut', 'touch', 'tee', 'tail',
  'gzip', 'ls', 'rm', 'ld', 'as', 'ar', 'readelf', 'gfortran', 'fpm', 'R', 'Rscript', 'gprbuild', 'gprls', 'gnatprove', 'gnatcheck',
  'gnatformat', 'octave', 'mkoctfile', 'mh_style', 'mh_lint', 'mh_metric', 'eslint', 'prettier',
  'x86_64-w64-mingw32-gcc', 'wine', 'kotlinc', 'php', 'swift', 'swiftc', 'readlink',
];
const grep = '/usr/bin/grep';

function run({ missingTarget, missingTool, rustupFailure = false, sharedTsc = false, sharedGnatcheck = false, missingTools = [], staticQemu = false }) {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const tool of [...tools, 'qemu-aarch64', ...(staticQemu ? ['qemu-aarch64-static'] : [])]) {
      if (tool === missingTool || missingTools.includes(tool)) continue;
      const directory = tool === 'tsc' && sharedTsc
        ? join(root, '.local/share/ricemath-js-tools/node_modules/.bin')
        : tool === 'gnatcheck' && sharedGnatcheck ? join(root, '.local/opt/gnatcheck/gate-bin') : bin;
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
    check(run({ missingTarget: target }), `MISSING TOOL: Rust target ${target}`);
  });
}
for (const tool of tools) {
  test(`missing tool ${tool} fails before a build`, () => {
    check(run({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
test('missing QEMU fails before a build', () => {
  check(run({ missingTool: 'qemu-aarch64' }), 'MISSING TOOL: qemu-aarch64-static or qemu-aarch64');
});
test('Rust target discovery failure is diagnosed', () => {
  check(run({ rustupFailure: true }), 'cannot list installed Rust targets');
});
test('shared TypeScript installation is found before checking subsequent tools', () => {
  check(run({ sharedTsc: true, missingTool: 'ruff' }), 'MISSING TOOL: ruff');
});

test('all missing programs are named in one failed startup', () => {
  const result = run({ missingTools: ['ruff', 'maturin', 'gnatprove', 'qemu-aarch64'] });
  for (const tool of ['ruff', 'maturin', 'gnatprove']) check(result, `MISSING TOOL: ${tool}`);
  check(result, 'MISSING TOOL: qemu-aarch64-static or qemu-aarch64');
});
test('dedicated gnatcheck installation is found during startup', () => {
  const result = run({ sharedGnatcheck: true, missingTool: 'ruff' });
  check(result, 'MISSING TOOL: ruff');
  assert.doesNotMatch(result.stderr, /MISSING TOOL: gnatcheck/);
});
test('gate scripts contain no missing-tool SKIPPED fallback', () => {
  for (const path of ['tools/gate.sh', 'tools/gate.d/10-open-points.sh', 'tools/lint.sh',
    'tools/python/build_sdist.sh', 'tools/python/sdist_install_check.sh',
    'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'csharp/pack.sh']) {
    assert.doesNotMatch(readFileSync(new URL('../../' + path, import.meta.url), 'utf8'), /SKIPPED/);
  }
});

test('static QEMU satisfies the emulator alternative', () => {
  check(run({ missingTool: 'qemu-aarch64', staticQemu: true, missingTarget: targets[0] }),
    `MISSING TOOL: Rust target ${targets[0]}`);
});

// Given a missing module, when its actual prerequisite probe runs, then it fails by name.
for (const [program, name] of [
  ['python3', 'Python module pytest'], ['python3', 'Python module mpmath (version 1.3.0)'],
  ['python3', 'Python modules pip/venv'],
  ['perl', 'Perl module Test2::V0'], ['perl', 'Perl module Perl::Tidy'],
  ['Rscript', 'R packages testthat/codetools'], ['gprls', 'Ada library AUnit'],
  ['cargo', 'Rust component rustfmt'], ['cargo', 'Rust component clippy'],
  ['rustup', 'Rust toolchain $MSRV_TOOLCHAIN'],
]) {
  test(`missing ${name} stops its prerequisite probe`, () => {
    const source = readFileSync(gate, 'utf8');
    const probe = source.split('\n').find(line => line.startsWith(program + ' ') &&
      line.includes(`|| missing_tool "${name}"`));
    assert.ok(probe, name);
    const helpers = source.slice(source.indexOf('fail()'), source.indexOf('# Check every program'));
    const result = spawnSync('/bin/bash', ['-euc',
      helpers + `\nMSRV_TOOLCHAIN=1.85.0\n${program}() { return 1; }\n` + probe],
      { encoding: 'utf8', timeout: 2000 });
    check(result, `MISSING TOOL: ${name.replace('$MSRV_TOOLCHAIN', '1.85.0')}`);
  });
}

for (const [path, tool] of [
  ['kotlin/gate.sh', 'kotlinc'], ['php/gate.sh', 'php'],
  ['swift/gate.sh', 'swift'], ['vb/gate.sh', 'dotnet'], ['csharp/pack.sh', 'dotnet'],
]) {
  test(`${path} fails when ${tool} is absent`, () => {
    const root = mkdtempSync(join(tmpdir(), 'uncertain-language-gate-'));
    try {
      symlinkSync('/usr/bin/dirname', join(root, 'dirname'));
      const result = spawnSync('/bin/bash', [fileURLToPath(new URL('../../' + path, import.meta.url))],
        { env: { PATH: root }, encoding: 'utf8', timeout: 2000 });
      check(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

// Given POD output, when the gate checks it, then only diagnostics cause failure.
const gateSource = readFileSync(gate, 'utf8');
const lintSource = readFileSync(new URL('../../tools/lint.sh', import.meta.url), 'utf8');
const podStart = lintSource.indexOf("    for f in $(files perl '*.pm'); do");
const podEnd = lintSource.indexOf('    perlcritic --profile', podStart);
assert.ok(podStart > 0 && podEnd > podStart, 'standalone lint contains POD validation');
const podChecks = `files() { printf '%s\\n' perl/Error.pm; }
check_pod() {
${lintSource.slice(podStart, podEnd)}
}
check_pod
`;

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

// Given release files or workflow actions, when their real gate step runs, then invalid copies fail.
const repository = fileURLToPath(new URL('../../', import.meta.url));
function runReleaseStep(name, files) {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-release-'));
  try {
    for (const [path, text] of Object.entries(files)) {
      mkdirSync(resolve(root, path, '..'), { recursive: true });
      writeFileSync(join(root, path), text);
    }
    const start = gateSource.indexOf(`step "${name}"`);
    assert.notEqual(start, -1);
    const end = gateSource.indexOf('\nstep "', start + 1);
    // Allow interpreter startup under load while keeping each check below one minute.
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      'step() { :; }\n' + gateSource.slice(start, end)], {
      cwd: root, encoding: 'utf8', timeout: 10000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const releaseFiles = Object.fromEntries(['CITATION.cff', '.zenodo.json'].map(path =>
  [path, readFileSync(join(repository, path), 'utf8')]));
const releaseStep = 'release files: CITATION.cff and .zenodo.json';
function checkStep(result, status) {
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, status, result.stdout + result.stderr);
}

// Given a repository gate, when it tests the unpacked crate, then only repository mode is cleared.
for (const status of [0, 23]) {
  test(`unpacked package clears repository mode and preserves test exit ${status}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'uncertain-package-mode-'));
    try {
      const bin = join(root, 'bin');
      const packageName = 'ricemath-uncertain-test';
      mkdirSync(bin);
      mkdirSync(join(root, packageName));
      mkdirSync(join(root, 'target/package'), { recursive: true });
      const archive = spawnSync('tar', ['-czf', join(root, 'target/package', packageName + '.crate'),
        '-C', root, packageName], { encoding: 'utf8', timeout: 2000 });
      checkStep(archive, 0);
      writeFileSync(join(bin, 'cargo'), `#!/bin/bash
if [ "$1" = package ]; then exit 0; fi
[ "$1" = test ] || exit 81
[ "\${RICEMATH_REPO_TESTS+x}" != x ] || exit 82
[ "$CARGO_NET_OFFLINE" = true ] || exit 83
[ "$PACKAGE_TEST_MARKER" = retained ] || exit 84
for tool in python3 node git; do
  "$tool" --version >/dev/null 2>&1
  [ "$?" = 127 ] || exit 85
done
printf 'test result: ok. 1 passed; 0 failed\n'
exit ${status}
`);
      chmodSync(join(bin, 'cargo'), 0o755);
      const start = gateSource.indexOf('step "crates.io package: unpacked package tests');
      const end = gateSource.indexOf('\nstep "', start + 1);
      assert.ok(start > 0 && end > start);
      const result = spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
        'step() { :; }\n' + gateSource.slice(start, end)], {
        cwd: root, encoding: 'utf8', timeout: 10000,
        env: { ...process.env, PATH: bin + ':' + process.env.PATH,
          RICEMATH_REPO_TESTS: '1', CARGO_NET_OFFLINE: 'true', PACKAGE_TEST_MARKER: 'retained' },
      });
      checkStep(result, status === 0 ? 0 : 1);
      assert.match(result.stdout + result.stderr, status === 0
        ? /package tests passed: 1/ : /package tests failed \(exit 23\)/);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('real release files pass the release gate step', () => {
  checkStep(runReleaseStep(releaseStep, releaseFiles), 0);
});
test('explicitly empty CFF owner fields pass', () => {
  checkStep(runReleaseStep(releaseStep, { ...releaseFiles,
    'CITATION.cff': releaseFiles['CITATION.cff'] + '\norcid: ""\ndoi: ""\ndate-released: ""\n',
  }), 0);
});
for (const field of ['orcid', 'doi', 'date-released']) {
  test(`filled CFF ${field} fails the release gate step`, () => {
    checkStep(runReleaseStep(releaseStep, { ...releaseFiles,
      'CITATION.cff': releaseFiles['CITATION.cff'] + `\n${field}: "filled"\n`,
    }), 1);
  });
}
for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
  test(`invalid Zenodo ${field} fails the release gate step`, () => {
    const metadata = JSON.parse(releaseFiles['.zenodo.json']);
    if (field === 'orcid') metadata.creators[0].orcid = 'filled';
    else metadata[field] = 'filled';
    checkStep(runReleaseStep(releaseStep, { ...releaseFiles,
      '.zenodo.json': JSON.stringify(metadata),
    }), 1);
  });
}
test('malformed JSON fails the release gate step', () => {
  checkStep(runReleaseStep(releaseStep, { ...releaseFiles, '.zenodo.json': '{' }), 1);
});

const pinStep = 'workflow actions are pinned by full commit hash';
for (const action of ['actions/checkout@v4', `actions/checkout@${'a'.repeat(39)}`,
  `actions/checkout@${'a'.repeat(41)} # v4`, `actions/checkout@${'a'.repeat(40)}`]) {
  test(`workflow pin check rejects ${action}`, () => {
    checkStep(runReleaseStep(pinStep, { '.github/workflows/example.yaml': `steps:\n  - uses: ${action}\n` }), 1);
  });
}
test('workflow pin check accepts a full hash with a tag comment', () => {
  checkStep(runReleaseStep(pinStep, { '.github/workflows/example.yml':
    `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n` }), 0);
});
test('real workflows have full action pins and the CI runs the gate on shared-branch pushes and pull requests', () => {
  const files = Object.fromEntries(['ci.yml', 'release-ci.yml'].map(name =>
    [`.github/workflows/${name}`, readFileSync(join(repository, '.github/workflows', name), 'utf8')]));
  checkStep(runReleaseStep(pinStep, files), 0);
  const ci = files['.github/workflows/ci.yml'];
  assert.ok(ci.includes("on:\n  push:\n    branches: [main, 'dev-*', 'release/**']\n    tags: ['**']\n  pull_request:\nconcurrency:\n  group: gate-${{ github.ref }}\n  cancel-in-progress: ${{ !startsWith(github.ref, 'refs/tags/') && !startsWith(github.ref, 'refs/heads/release/') }}\n"));
  assert.match(ci, /permissions:\n  contents: read/);
  assert.match(ci, /runs-on: ubuntu-24\.04/);
  for (const command of ['bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh']) {
    assert.ok(ci.includes(`run: ${command}`), command);
  }
});

// Given a cargo package file list, when the real crates.io package gate step runs, then only
// the allowed files with the required ones and a working cargo pass.
const packageStep = 'crates.io package: file list and size';
const realList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
  cwd: repository, encoding: 'utf8', timeout: 30000,
});
function runPackageStep(list, status = 0) {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list);
    writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${status}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    const start = gateSource.indexOf(`step "${packageStep}"`);
    assert.notEqual(start, -1);
    const end = gateSource.indexOf('\nstep "', start + 1);
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      'step() { :; }\n' + gateSource.slice(start, end)], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
test('the package list of this repository passes the package gate step', () => {
  checkStep(realList, 0);
  const result = runPackageStep(realList.stdout);
  checkStep(result, 0);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('an extra path fails the package gate step and is named', () => {
  checkStep(realList, 0);
  const result = runPackageStep(realList.stdout + 'tools/gate.sh\n');
  checkStep(result, 1);
  assert.match(result.stderr, /path not allowed: tools\/gate\.sh/);
});
test('a list without LICENSE-MIT fails the package gate step', () => {
  checkStep(realList, 0);
  const list = realList.stdout.split('\n').filter(line => line !== 'LICENSE-MIT').join('\n');
  const result = runPackageStep(list);
  checkStep(result, 1);
  assert.match(result.stderr, /required file missing: LICENSE-MIT/);
});
test('a failing cargo fails the package gate step', () => {
  checkStep(runPackageStep('Cargo.toml\n', 1), 1);
});
function checkReleaseWorkflow(text) {
  const name = '.github/workflows/release.yml';
  checkStep(runReleaseStep(pinStep, { [name]: text }), 0);
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.match(text, /^permissions:\n  contents: read$/m);
  assert.equal((text.match(/secrets\./g) || []).length, 0, 'no secrets. reference');
  assert.ok(!text.includes('pull_request'));
  const publish = text.match(/^  publish-crate:\n(?: {4}.*\n|\n)*/m)?.[0];
  assert.ok(publish, 'publish-crate job is required');
  const check = text.slice(text.indexOf('\n  check:'), text.indexOf('\n  publish-crate:'));
  assert.equal((check.match(/id-token/g) || []).length, 0, 'check job has no id-token');
  assert.equal((check.match(/environment:/g) || []).length, 0, 'check job has no environment');
  assert.ok(!check.includes('tools/gate.sh'), 'check job does not run tools/gate.sh');
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      id-token: write$/m);
  assert.equal((text.match(/id-token: write/g) || []).length, 1, 'id-token only in publish-crate');
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  const publishSteps = publish.split(/^      - /m).slice(1);
  const cargoPublish = publishSteps.filter(step => /^run: cargo publish --locked$/m.test(step));
  assert.equal(cargoPublish.length, 1);
  assert.match(cargoPublish[0], /^        if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(cargoPublish[0], /^        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  for (const line of text.match(/uses: \S+/g)) assert.match(line, /uses: \S+@[0-9a-f]{40}$/);
}

const releaseWorkflow = readFileSync(join(repository, '.github/workflows/release.yml'), 'utf8');
// Given the release workflow, when checked, then trusted publishing runs after the check job only.
test('the release workflow publishes by trusted publishing after the check job only', () => {
  checkReleaseWorkflow(releaseWorkflow);
});

// Given a stored token, when the same validator runs, then a secrets reference fails at job or step scope.
const tokenEnv = '        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
for (const [scope, replacement] of [
  ['job', text => text.replace('    environment: crates-io\n',
    '    environment: crates-io\n' + tokenEnv.replace(/^    /gm, ''))],
  ['second step', text => text + '      - name: Other step\n        run: echo done\n' + tokenEnv],
]) {
  test(`the release workflow rejects a stored token at ${scope} level`, () => {
    const misplaced = replacement(releaseWorkflow.replace('${{ steps.auth.outputs.token }}', 'x'));
    assert.throws(() => checkReleaseWorkflow(misplaced), assert.AssertionError);
  });
}

// Given invalid authentication or a missing guard, when checked, then publishing is rejected.
for (const [reason, before, after] of [
  ['stored token', 'CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}'],
  ['OIDC permission in check job', '    runs-on: ubuntu-24.04\n    steps:\n', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n'],
  ['environment removed', '    environment: crates-io\n', ''],
  ['check job runs the gate', '      - run: cargo fetch --locked\n', '      - run: cargo fetch --locked\n      - run: tools/gate.sh\n'],
  ['unguarded publish', "        if: steps.exists.outputs.found == 'false'\n        env:", '        env:'],
  ['unpinned action', 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1', 'actions/checkout@v7'],
]) {
  test(`the release workflow rejects ${reason}`, () => {
    assert.ok(releaseWorkflow.includes(before), before);
    assert.throws(() => checkReleaseWorkflow(releaseWorkflow.replace(before, after)), assert.AssertionError);
  });
}

// Given the gate job, when the workflow is checked, then it runs in the shared image by digest.
const ciSource = readFileSync(join(repository, '.github/workflows/ci.yml'), 'utf8');
const setupSource = readFileSync(join(repository, '.github/workflows/gate-setup.sh'), 'utf8');
const gateJob = ciSource.slice(ciSource.indexOf('\n  gate:\n'));
test('the gate job runs in the shared image by its sha256 digest', () => {
  assert.match(gateJob, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.equal((ciSource.match(/ghcr\.io\/ricemath\/ricemath-gate/g) ?? []).length, 1);
});
test('the gate job checkout has fetch-depth 0', () => {
  assert.match(gateJob, /uses: actions\/checkout@[0-9a-f]{40} # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
});
test('the gate job adds the workspace as a safe directory', () => {
  assert.ok(gateJob.includes('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n'));
});

// Given gate-setup.sh, when checked, then it installs no tool and fetches every tracked lockfile.
const setupCommands = setupSource.replace(/\\\n/g, ' ').split('\n')
  .filter(line => !line.trim().startsWith('#'));
const installer = /\b(apt-get|apt|npm|npx|pip|pip3|cpan|cpanm|go|rustup|curl|wget|dotnet|gem|brew|snap|sudo|docker)\b|cargo install/;
test('gate-setup.sh installs no tool', () => {
  for (const line of setupCommands) assert.doesNotMatch(line, installer, line);
});
test('gate-setup.sh fetches every tracked Cargo.lock', () => {
  assert.ok(setupSource.includes("git ls-files '*Cargo.lock'"));
  assert.match(setupSource, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

// Given local platform workflows, when inspected, then each owns its jobs and uses portable flags.
test('platform workflows own their jobs and use supported runners and portable flags', () => {
  for (const name of ['ci.yml', 'release.yml', 'release-ci.yml', 'wheels.yml', 'c-release.yml', 'npm.yml', 'cpan.yml', 'maven.yml']) {
    const text = readFileSync(join(repository, '.github/workflows', name), 'utf8');
    assert.doesNotMatch(text, /uses:.*\.github\/workflows\//);
    assert.doesNotMatch(text, /macos-1[34]\b|-march=native|target-cpu=native/);
  }
});

// Given retained pinned sources, when adapted, then native and C workflows differ only by library values.
test('native and C workflows match the pinned template with local library values', () => {
  const values = [
    ['ricemath-roots', 'ricemath-uncertain'],
    ['ricemath_roots', 'ricemath_uncertain'],
    ['pyrmathroots', 'pyrmathuncertain'],
    ['catalog_results', 'core_results'],
  ];
  for (const name of ['release-ci.yml', 'c-release.yml']) {
    let text = readFileSync(join(repository, 'docs/sources/ci-template', name), 'utf8');
    for (const [original, local] of values) text = text.replaceAll(original, local);
    let actual = readFileSync(join(repository, '.github/workflows', name), 'utf8');
    if (name === 'release-ci.yml') {
      // The soname test needs the built shared library; this local prerequisite is not in the template.
      const buildStep =
        '      - name: Build the C library\n        if: hashFiles(\'capi/tests/smoke.c\') != \'\'\n        run: cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n';
      assert.ok(actual.indexOf('      - name: Build the C library') < actual.indexOf('      - name: Function tests of the other crates'));
      assert.ok(actual.includes('--test replay --test soname --test text'));
      const musl = actual.slice(actual.indexOf('  musl:\n'), actual.indexOf('  emulated:\n'));
      assert.ok(musl.indexOf('cargo build --release --locked -p "$LIB_CAPI_PACKAGE"') < musl.indexOf('--test soname'));
      text = text.replace(buildStep, '').replaceAll('--test replay --test text', '--test replay --test soname --test text')
        .replace('              cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n', '');
      actual = actual.replace(buildStep, '').replace('              cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n', '');
    }
    // One local line is allowed: the pytest install that the template lacks.
    if (name === 'c-release.yml') actual = actual.replace('          python -m pip install pytest\n', '');
    assert.equal(actual, text);
  }
});

// Given both wheel build routes, when replay runs, then each uses this library's compiled wheel and fixtures.
test('wheel template retains nine targets and both local replay routes', () => {
  // The extra jobs (sdist, freethreaded) have their own replay steps; this test counts the wheels job.
  const text = readFileSync(join(repository, '.github/workflows/wheels.yml'), 'utf8').split('\n  sdist:')[0];
  const source = readFileSync(join(repository, 'docs/sources/ci-template/wheels.yml'), 'utf8');
  const matrix = content => content.match(/        include:\n([\s\S]*?)    steps:/)[1];
  assert.equal(matrix(text), matrix(source));
  assert.equal((text.match(/python\/tests\/test_replay.py/g) ?? []).length, 2);
  assert.equal((text.match(/RICEMATH_UNCERTAIN_CORE=/g) ?? []).length, 2);
  assert.equal((text.match(/assert u.Uncertain is n.Uncertain/g) ?? []).length, 2);
  assert.equal((text.match(/--example "\$LIB_REPLAY_EXAMPLE"/g) ?? []).length, 2);
  assert.match(text, /LIB_REPLAY_EXAMPLE: core_results/);
  assert.doesNotMatch(text, /catalog|pyrmathroots|ricemath-roots|wheel_replay.py/);
});

// Given the Maven jar job, when checked, then ref-type validation runs before assembly.
test('maven jar checks tags through the dedicated program and keeps publishing restricted', () => {
  const text = readFileSync(join(repository, '.github/workflows/maven.yml'), 'utf8');
  const jar = text.split('  jar:\n')[1].split('  replay:\n')[0];
  assert.match(jar, /^          node java\/tools\/tag-check\.mjs$/m);
  assert.ok(jar.indexOf('node java/tools/tag-check.mjs') < jar.indexOf('nice -n 10 mvn'));
  assert.doesNotMatch(text, /"\$GITHUB_EVENT_NAME" == push/);
  assert.match(text, /push:\n    tags: \['v\*'\]\n  workflow_dispatch:/);
  assert.match(text, /publish:\n    needs: replay\n    if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
});
