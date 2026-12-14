// The npm page wasm/js/README.md: run its first Node example on the packed package,
// compare the output with the comments, check section order and links.
// Run: node --test wasm/tests/readme.mjs (wasm/build-npm.sh runs first when its output is missing).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';
const work = mkdtempSync(join(tmpdir(), 'ricemath-readme-'));
after(() => rmSync(work, { recursive: true, force: true }));

const sections = ['# @ricemath/uncertain, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help',
  '## Technical notes'];

test('first Node example runs on the built package and prints the commented output', () => {
  const outputs = ['ricemath_uncertain_wasm.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
  if (!outputs.every((file) => existsSync(join(pkgDir, file)))) {
    execFileSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline'], { stdio: 'inherit' });
  }
  const [packed] = JSON.parse(execFileSync(npm, ['pack', '--json', '--pack-destination', work],
    { cwd: pkgDir, encoding: 'utf8' }));
  const consumer = join(work, 'consumer');
  mkdirSync(consumer);
  writeFileSync(join(consumer, 'package.json'), '{"name":"consumer","private":true}\n');
  execFileSync(npm, ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    join(work, packed.filename)], { cwd: consumer, stdio: 'pipe' });
  const pairs = examplePairs();
  assert.ok(pairs.length >= 50, `only ${pairs.length} examples`);
  const prelude = "import { load, UncertainError } from '@ricemath/uncertain';\nconst api = await load();\n" +
    'const fmt = (v) => String(Number(v.toPrecision(15)));\n';
  pairs.forEach(({ code, expected }, i) => {
    writeFileSync(join(consumer, 'example.mjs'), /^import /m.test(code) ? code : prelude + code);
    const actual = execFileSync('node', ['example.mjs'], { cwd: consumer, encoding: 'utf8' }).trimEnd();
    assert.equal(actual, expected, `example ${i + 1} prints something else:\n${code}`);
  });
});

// Each js block that is followed by a text block is an example with its printed result.
// The blocks of a list item are indented by two spaces; remove them.
function examplePairs() {
  const lines = readme.split('\n').map((l) => l.replace(/^ {2}/, ''));
  const pairs = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== '```js') continue;
    const end = lines.indexOf('```', i + 1);
    if (lines[end + 1] !== '' || lines[end + 2] !== '```text') continue;
    const outEnd = lines.indexOf('```', end + 3);
    pairs.push({ code: lines.slice(i + 1, end).join('\n') + '\n', expected: lines.slice(end + 3, outEnd).join('\n') });
  }
  return pairs;
}

test('every public function of the declarations has a section with the parts of the row', () => {
  const dts = readFileSync(join(pkgDir, 'uncertain.d.ts'), 'utf8');
  const names = new Set(['load', 'libm']);
  const uncertain = /class Uncertain \{([\s\S]*?)\n\}/.exec(dts)[1];
  for (const m of uncertain.matchAll(/^ {2}(\w+)\(/gm)) names.add(m[1]);
  const mod = /interface UncertainModule \{([\s\S]*?)\n\}/.exec(dts)[1];
  for (const m of mod.matchAll(/^ {2}(\w+)[(:]/gm)) names.add(m[1]);
  const parts = ['**In plain words:**', '- **Call:**', '- **Inputs:**', '- **Result:**', '- **Errors:**', '- **Example:**', '- **Method:**'];
  for (const name of names) {
    const body = readme.split(`\n### \`${name}\`\n`)[1]?.split(/\n#{2,3} /)[0];
    assert.ok(body, `no section for ${name}`);
    for (const part of parts) assert.ok(body.includes(part), `${name}: ${part} missing`);
  }
});

test('sections are in the order of the row', () => {
  const found = [];
  let fenced = false;
  for (const line of readme.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) found.push(line);
  }
  assert.deepEqual(found, sections);
});

test('every link starts with https:// and no line names the old repository', () => {
  readme.split('\n').forEach((line, i) => {
    assert.ok(!line.includes('ricemath-uncertain-rust'), `line ${i + 1} names ricemath-uncertain-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]} is not absolute or a # link`);
    }
  });
});
