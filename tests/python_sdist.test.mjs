// Given copied licence files, when the sdist wrapper runs, then it packages each once and restores the copies.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const repository = fileURLToPath(new URL('../', import.meta.url));
const wrapper = join(repository, 'tools/python/build_sdist.sh');
const licences = ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];

function fixture() {
  const root = mkdtempSync(join(tmpdir(), 'uncertain-sdist-'));
  const python = join(root, 'python');
  const tools = join(root, 'tools/python');
  const bin = join(root, 'bin');
  mkdirSync(python);
  mkdirSync(tools, { recursive: true });
  mkdirSync(bin);
  writeFileSync(join(tools, 'build_sdist.sh'), readFileSync(wrapper));
  for (const name of licences) {
    writeFileSync(join(python, name), `python copy ${name}\n`);
    writeFileSync(join(root, name), `root copy ${name}\n`);
  }
  return { root, python, tools, bin };
}

test('sdist wrapper restores copied licence files and archives each at the root once', () => {
  const { root, python, tools, bin } = fixture();
  try {
    const output = join(root, 'out');
    const maturin = join(bin, 'maturin');
    writeFileSync(maturin, `#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$3"
tar -czf "$3/test.tar.gz" -C .. LICENSE-MIT LICENSE-APACHE NOTICE
`);
    chmodSync(maturin, 0o755);
    const result = spawnSync('/bin/bash', [join(tools, 'build_sdist.sh'), output], {
      cwd: root, env: { ...process.env, MATURIN: maturin }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    for (const name of licences) {
      assert.equal(readFileSync(join(python, name), 'utf8'), `python copy ${name}\n`);
    }
    const listed = spawnSync('tar', ['-tzf', join(output, 'test.tar.gz')], { encoding: 'utf8' });
    assert.equal(listed.status, 0, listed.stderr);
    for (const name of licences) {
      assert.equal(listed.stdout.split('\n').filter(item => item === name).length, 1);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('sdist wrapper restores copied licence files after the package command fails', () => {
  const { root, python, tools, bin } = fixture();
  try {
    const maturin = join(bin, 'maturin');
    writeFileSync(maturin, '#!/usr/bin/env bash\nexit 23\n');
    chmodSync(maturin, 0o755);
    const result = spawnSync('/bin/bash', [join(tools, 'build_sdist.sh'), join(root, 'out')], {
      cwd: root, env: { ...process.env, MATURIN: maturin }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 23, result.stdout + result.stderr);
    for (const name of licences) {
      assert.equal(readFileSync(join(python, name), 'utf8'), `python copy ${name}\n`);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('workflow source package jobs use the shared wrapper', () => {
  for (const file of ['wheels.yml', 'platform-wheels.yml']) {
    const path = join(repository, '.github/workflows', file);
    let source;
    try {
      source = readFileSync(path, 'utf8');
    } catch (error) {
      if (error.code === 'ENOENT' && file === 'platform-wheels.yml') continue;
      throw error;
    }
    assert.match(source, /tools\/python\/build_sdist\.sh/);
    assert.doesNotMatch(source, /^[ \t]*(?:python(?:3)?\s+-m\s+)?maturin\s+sdist(?:\s|$)/m);
  }
});
