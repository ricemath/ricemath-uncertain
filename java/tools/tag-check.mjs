import { readFileSync } from 'node:fs';

if (process.env.GITHUB_REF_TYPE !== 'tag') {
  console.log('No tag to compare.');
} else {
  const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  const version = cargo.match(/^version = "([^"]+)"/m)?.[1];
  if (!version) throw new Error('Cargo.toml has no version');
  const expected = `v${version}`;
  const actual = process.env.GITHUB_REF_NAME ?? '';
  if (actual !== expected) {
    console.error(`Tag/version mismatch: got ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)}`);
    process.exitCode = 1;
  }
}
