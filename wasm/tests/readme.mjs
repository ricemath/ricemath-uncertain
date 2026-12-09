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

const sections = ['# @ricemath/uncertain', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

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
  const section = readme.split('\n## Example (Node)\n')[1];
  assert.ok(section, 'no Example (Node) section');
  const code = /```js\n([\s\S]*?)```/.exec(section)?.[1];
  assert.ok(code, 'no js block in Example (Node)');
  const expected = code.split('\n').filter((l) => l.startsWith('// ')).map((l) => l.slice(3));
  assert.ok(expected.length > 0, 'no expected output in comments');
  writeFileSync(join(consumer, 'example.mjs'), code);
  const actual = execFileSync('node', ['example.mjs'], { cwd: consumer, encoding: 'utf8' }).trimEnd().split('\n');
  assert.deepEqual(actual, expected);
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
      assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} does not start with https://`);
    }
  });
});
