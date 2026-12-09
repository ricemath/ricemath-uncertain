// The npm package @ricemath/uncertain: pack wasm/js/, install the tarball offline into a
// temporary folder, import it by name and check load() with and without an argument.
// Run: node --test wasm/tests/package.mjs (wasm/build-npm.sh runs first when its output is missing).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const wasmName = 'ricemath_uncertain_wasm.wasm';
const manifest = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';
const work = mkdtempSync(join(tmpdir(), 'ricemath-npm-'));
/** @type {{ files: { path: string }[], filename: string }} */
let packed;
/** @type {any} */
let installed;

before(() => {
  const outputs = [wasmName, 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
  if (!outputs.every((file) => existsSync(join(pkgDir, file)))) {
    execFileSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline'], { stdio: 'inherit' });
  }
  for (const file of outputs) assert.ok(existsSync(join(pkgDir, file)), `build-npm.sh output missing: ${file}`);
  const out = execFileSync(npm, ['pack', '--json', '--pack-destination', work], { cwd: pkgDir, encoding: 'utf8' });
  [packed] = JSON.parse(out);
  const consumer = join(work, 'consumer');
  execFileSync('mkdir', ['-p', consumer]);
  writeFileSync(join(consumer, 'package.json'), '{"name":"consumer","private":true}\n');
  execFileSync(npm, ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    join(work, packed.filename)], { cwd: consumer, stdio: 'pipe' });
  writeFileSync(join(consumer, 'probe.mjs'), "export * from '@ricemath/uncertain';\n");
});

after(() => rmSync(work, { recursive: true, force: true }));

test('package.json: no private key, version of the root Cargo.toml, files list', () => {
  assert.ok(!('private' in manifest));
  const cargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))?.[1];
  assert.equal(manifest.version, cargoVersion);
  for (const file of ['uncertain.js', 'uncertain.d.ts', wasmName, 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(manifest.files.includes(file), `files list lacks ${file}`);
  }
});

test('package.json: repository, homepage, bugs and version name the root Cargo.toml repository', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = /^repository\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repository, 'repository.url: root Cargo.toml has no repository field');
  assert.equal(manifest.repository?.url, `git+${repository}.git`, 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(manifest.repository?.directory, 'wasm/js', 'repository.directory must be "wasm/js"');
  assert.ok(typeof manifest.homepage === 'string' && manifest.homepage.startsWith(repository), 'homepage must start with the Cargo.toml repository');
  assert.ok(typeof manifest.bugs?.url === 'string' && manifest.bugs.url.startsWith(repository), 'bugs.url must start with the Cargo.toml repository');
  const cargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  assert.equal(manifest.version, cargoVersion, 'version must equal the root Cargo.toml version');
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.includes('webassembly') && manifest.keywords.includes('wasm'), 'keywords must include webassembly and wasm');
});

test('tarball contains no file with the old repository name', () => {
  const extract = join(work, 'unpacked');
  execFileSync('mkdir', ['-p', extract]);
  execFileSync('tar', ['-xzf', join(work, packed.filename), '-C', extract]);
  const scan = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) scan(path);
      else assert.ok(!readFileSync(path).includes('ricemath-uncertain-rust'), `packed file names the old repository: ${entry.name}`);
    }
  };
  scan(extract);
});

test('tarball lists the .wasm file and no file outside the files list', () => {
  const paths = packed.files.map((entry) => entry.path).sort();
  assert.ok(paths.includes(wasmName));
  const allowed = new Set([...manifest.files, 'package.json']);
  for (const path of paths) assert.ok(allowed.has(path), `unexpected file in tarball: ${path}`);
});

test('load() with no argument from the installed package matches the recorded fixture', async () => {
  installed = await import(pathToFileURL(join(work, 'consumer', 'probe.mjs')).href);
  const api = await installed.load();
  // Case 0 of the oracle cases and its recorded route O result.
  const cases = JSON.parse(readFileSync(join(root, 'tools', 'oracle', 'cases_arith.json'), 'utf8')).cases;
  const lines = readFileSync(join(root, 'tests', 'fixtures', 'arith_o.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
  const header = lines[0], expected = lines.find((line) => line.id === 0), input = cases.find((c) => c.id === 0);
  assert.equal(input.expression.op, 'add');
  const [a, b] = api.correlatedValues(input.nominals, input.covariance);
  const sum = a.add(b);
  try {
    for (const [got, want] of [[sum.nominal(), Number(expected.nominal)], [sum.stdDev(), Number(expected.std_dev)]]) {
      assert.ok(Math.abs(got - want) <= header.tolerance_rel * Math.abs(want), `${got} vs ${want}`);
    }
  } finally {
    for (const value of [sum, b, a]) value.free();
  }
});

test('load(bytes) from the installed package still works', async () => {
  const bytes = readFileSync(join(work, 'consumer', 'node_modules', '@ricemath', 'uncertain', wasmName));
  const api = await installed.load(bytes);
  assert.equal(typeof api.version(), 'string');
  const value = api.create(2.0, 0.5);
  try {
    assert.equal(value.nominal(), 2.0);
  } finally {
    value.free();
  }
});
