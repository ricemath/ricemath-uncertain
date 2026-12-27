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
  'perl', 'podchecker', 'perlcritic', 'perltidy', 'prove', 'cobc',
  'java', 'javac', 'javadoc', 'jar', 'dotnet'];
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

// Given copied licence files, when the sdist wrapper runs, then it restores the copies and packages each once.
test('the source package wrapper restores copied licence files and includes each once', () => {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-sdist-'));
  try {
    const python = join(root, 'python');
    const tools = join(root, 'tools/python');
    const output = join(root, 'out');
    const bin = join(root, 'bin');
    mkdirSync(python);
    mkdirSync(tools, { recursive: true });
    mkdirSync(bin);
    const wrapper = fileURLToPath(new URL('../../tools/python/build_sdist.sh', import.meta.url));
    writeFileSync(join(tools, 'build_sdist.sh'), readFileSync(wrapper));
    const licences = ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
    for (const name of licences) {
      writeFileSync(join(python, name), `test ${name}\n`);
      writeFileSync(join(root, name), `test ${name}\n`);
    }
    const maturin = join(bin, 'maturin');
    writeFileSync(maturin, `#!/usr/bin/env python3
import pathlib, sys, tarfile
out = pathlib.Path(sys.argv[sys.argv.index('--out') + 1])
out.mkdir(parents=True, exist_ok=True)
with tarfile.open(out / 'test.tar.gz', 'w:gz') as archive:
    for name in ${JSON.stringify(licences)}:
        archive.add(pathlib.Path.cwd().parent / name, arcname='test-0/' + name)
`);
    chmodSync(maturin, 0o755);
    const result = spawnSync('/bin/bash', [join(tools, 'build_sdist.sh'), output], {
      cwd: root, env: { ...process.env, MATURIN: maturin }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    for (const name of licences) assert.equal(readFileSync(join(python, name), 'utf8'), `test ${name}\n`);
    const listed = spawnSync('tar', ['-tzf', join(output, 'test.tar.gz')], { encoding: 'utf8' });
    assert.equal(listed.status, 0, listed.stderr);
    for (const name of licences) assert.equal(listed.stdout.split('\n').filter(item => item === `test-0/${name}`).length, 1);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

// Given workflow files, when inspected, then source packages use the wrapper instead of maturin directly.
test('workflow source package jobs use the shared wrapper', () => {
  const workflows = ['wheels.yml', 'platform-wheels.yml'];
  for (const file of workflows) {
    const path = join(repository, '.github/workflows', file);
    try {
      const text = readFileSync(path, 'utf8');
      assert.match(text, /tools\/python\/build_sdist\.sh/);
      assert.doesNotMatch(text, /(?:python\s+-m\s+)?maturin\s+sdist/);
    } catch (error) {
      if (error.code === 'ENOENT' && file === 'platform-wheels.yml') continue;
      throw error;
    }
  }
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
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      'step() { :; }\n' + gateSource.slice(start, end)], {
      cwd: root, encoding: 'utf8', timeout: 2000,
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
  assert.match(ci, /toolchain: 1\.100\.1/);
  assert.match(ci, /node-version: '22\.22\.1'/);
  assert.match(ci, /go-version: '1\.26\.11'/);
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

// Given the gate's prerequisites, when setup is checked, then each has a provider.
const setupSource = readFileSync(join(repository, '.github/workflows/gate-setup.sh'), 'utf8');
const setupCommands = setupSource.replace(/\\\n/g, ' ').split('\n')
  .filter(line => !line.trim().startsWith('#'));
const ciSource = readFileSync(join(repository, '.github/workflows/ci.yml'), 'utf8');
// These commands come with ubuntu-24.04, or with its pinned language actions.
const imageTools = new Set(['bash', 'grep', 'find', 'sort', 'cmp', 'awk', 'diff',
  'head', 'mkdir', 'dirname', 'basename', 'mktemp', 'cp', 'rm', 'tar', 'sed',
  'git', 'nice', 'sh', 'gzip', 'rustup', 'rustc', 'cargo', 'node', 'npm', 'go']);
const providers = {
  python3: 'python3-dev', gcc: 'build-essential', 'g++': 'build-essential',
  cc: 'build-essential', 'c++': 'build-essential', make: 'build-essential',
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck',
  'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu', 'qemu-aarch64': 'qemu-user',
  perl: 'perl', podchecker: 'perl', prove: 'perl', perlcritic: 'libperl-critic-perl',
  perltidy: 'Perl::Tidy@20260826', cpanm: 'cpanminus',
  tsc: 'typescript@5.9.3', eslint: 'eslint@9.39.5', prettier: 'prettier@3.10.1',
  ruff: 'ruff==0.17.6', maturin: 'maturin==1.16.0', cobc: 'gnucobol3',
  java: 'openjdk-25-jdk-headless', javac: 'openjdk-25-jdk-headless', javadoc: 'openjdk-25-jdk-headless', jar: 'openjdk-25-jdk-headless', dotnet: 'dotnet-sdk-10.0',
  mh_style: 'miss_hit==0.9.44', mh_lint: 'miss_hit==0.9.44', mh_metric: 'miss_hit==0.9.44',
  octave: 'octave', mkoctfile: 'liboctave-dev',
  'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', wine: 'wine',
  Rscript: 'r-base', R: 'r-base', gfortran: 'gfortran', fpm: 'https://github.com/fortran-lang/fpm/releases/download/v0.12.0/fpm-0.12.0-linux-x86_64',
  gofumpt: 'mvdan.cc/gofumpt@v0.8.0',
  goimports: 'golang.org/x/tools/cmd/goimports@v0.31.0',
  staticcheck: 'honnef.co/go/tools/cmd/staticcheck@v0.8.2',
  'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
};
const moduleProviders = {
  pytest: 'pytest==9.2.0', pip: 'python3-pip', venv: 'python3-venv',
  'Test2::V0': 'libtest2-suite-perl', 'Perl::Tidy': 'Perl::Tidy@20260826',
  'typescript-eslint': 'typescript-eslint@8.74.0', '@types/node': '@types/node@22.20.7',
};
function installedArguments(commands) {
  return new Set(commands.filter(line => /(?:apt-get install|npm install|pip install|go install|^cpanm |fortran-lang\/fpm)/.test(line))
    .flatMap(line => line.trim().split(/\s+/)));
}
function checkSetup(commands, workflow = ciSource, source = gateSource) {
  const installed = installedArguments(commands);
  const needs = new Set([...tools, 'qemu-aarch64', 'npm', 'git', 'make', 'tar', 'cp',
    'mktemp', 'basename', 'rm', 'sed', 'mh_style', 'mh_lint', 'mh_metric',
    'octave', 'mkoctfile', 'eslint', 'prettier', 'x86_64-w64-mingw32-gcc', 'wine', 'cpanm']);
  for (const match of source.matchAll(/for tool in ([^;]+); do\s*(?:require_tool|if have)/g)) {
    for (const tool of match[1].split(/\s+/)) needs.add(tool);
  }
  for (const match of source.matchAll(/(?:^|if |\|\| |&& |\$\()(?:require_tool|have|command -v) ([\w+.-]+)/gm)) {
    if (match[1] !== 'qemu-aarch64-static') needs.add(match[1]);
  }
  for (const tool of needs) {
    assert.ok(imageTools.has(tool) || (providers[tool] && installed.has(providers[tool])),
      `setup does not install required tool ${tool}`);
  }
  for (const [module, provider] of Object.entries(moduleProviders)) {
    assert.ok(installed.has(provider), `setup does not install required module ${module}`);
  }
  const targetCommand = commands.find(line => line.startsWith('rustup target add ')) ?? '';
  const neededTargets = new Set([...targets, ...source.matchAll(/--target ([\w]+-[\w-]+)/g)].map(
    item => typeof item === 'string' ? item : item[1]));
  neededTargets.add(source.match(/XLL_TARGET=([\w-]+)/)[1]);
  for (const target of neededTargets) {
    assert.ok(targetCommand.split(/\s+/).includes(target), `setup does not install Rust target ${target}`);
  }
  for (const component of ['clippy', 'rustfmt']) {
    assert.match(workflow, new RegExp(`components:.*\\b${component}\\b`), `missing Rust component ${component}`);
  }
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /toolchain: 1\.100\.1/);
  assert.match(workflow, /node-version: '22\.22\.1'/);
  assert.match(workflow, /go-version: '1\.26\.11'/);
  const workspace = readFileSync(join(repository, 'Cargo.toml'), 'utf8')
    .match(/^members = \[(.*)\]$/m)[1].match(/[^" ,]+/g);
  const manifests = new Set(['Cargo.toml', ...Array.from(
    source.matchAll(/--manifest-path ([\w/.-]+Cargo\.toml)/g), match => match[1])
    .filter(manifest => !workspace.some(member => manifest === `${member}/Cargo.toml`))]);
  for (const manifest of manifests) {
    readFileSync(join(repository, manifest.replace('Cargo.toml', 'Cargo.lock')));
    const fetch = manifest === 'Cargo.toml' ? 'cargo fetch --locked'
      : `cargo fetch --locked --manifest-path ${manifest}`;
    assert.ok(commands.includes(fetch), `setup does not fetch ${manifest.replace('Cargo.toml', 'Cargo.lock')}`);
  }
}

test('setup covers gate tools, modules, Rust targets, components and lockfiles', () => {
  checkSetup(setupCommands);
  // The platform template has no gate job; ci.yml runs the gate. release.yml runs no gate (it checks and publishes).
  assert.match(setupSource, /apt-get install -y --no-install-recommends/);
  assert.match(setupSource, /npm install --prefix "\$JS_TOOLS"/);
  assert.match(setupSource, /export PERL5LIB="\$HOME\/perl5\/lib\/perl5/);
  assert.match(gateSource, /step "Perl: perltidy 20260826 -st shows no change"/);
  assert.match(gateSource, /\$Perl::Tidy::VERSION eq "20260826"/);
});

// Given a removed setup provider, when coverage runs, then it names the missing tool.
for (const [tool, provider] of Object.entries(providers)) {
  test(`setup without ${tool} is rejected and names it`, () => {
    const changed = setupCommands.map(line => line.split(/\s+/).filter(word => word !== provider).join(' '));
    assert.throws(() => checkSetup(changed), error => error.message.includes(`tool ${tool}`)
      || Object.entries(providers).some(([name, token]) => token === provider
        && error.message.includes(`tool ${name}`)));
  });
}
for (const target of [...targets, 'x86_64-pc-windows-gnu']) {
  test(`setup without target ${target} is rejected`, () => {
    assert.throws(() => checkSetup(setupCommands.map(line => line.replace(target, ''))),
      new RegExp(`Rust target ${target}`));
  });
}
for (const fetch of setupCommands.filter(line => line.startsWith('cargo fetch '))) {
  test(`setup without ${fetch} is rejected`, () => {
    assert.throws(() => checkSetup(setupCommands.filter(line => line !== fetch)), /setup does not fetch .*Cargo.lock/);
  });
}

// Given a new unknown gate tool, when setup coverage runs, then it fails by name.
test('a new gate tool must have a setup provider', () => {
  assert.throws(() => checkSetup(setupCommands, ciSource,
    gateSource + '\nrequire_tool new-gate-tool\n'), /required tool new-gate-tool/);
});
for (const [module, provider] of Object.entries(moduleProviders)) {
  test(`setup without module ${module} is rejected`, () => {
    const changed = setupCommands.map(line => line.split(/\s+/).filter(word => word !== provider).join(' '));
    assert.throws(() => checkSetup(changed), /setup does not install required (tool|module)/);
  });
}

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
    assert.equal(readFileSync(join(repository, '.github/workflows', name), 'utf8'), text);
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
