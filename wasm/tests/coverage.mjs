// Coverage: every function of capi/include/ricemath_uncertain.h has a JavaScript member in
// wasm/js/uncertain.js (the C name in camelCase), or a reason below. Run: node --test wasm/tests/coverage.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load, UncertainError } from '../js/uncertain.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const header = readFileSync(`${root}capi/include/ricemath_uncertain.h`, 'utf8');
const wrapper = readFileSync(`${root}wasm/js/uncertain.js`, 'utf8');
const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());

/** C name without the prefix -> reason that the wrapper has no member of that name. */
export const exceptions = {
  exact_i64: 'exact accepts bigint inputs and calls the checked integer constructor',
  fit_work_len_normal: 'the wrapper owns the work memory of each fit; the caller never sizes it',
  fit_work_len_gls: 'the wrapper owns the work memory of each fit; the caller never sizes it',
  combine_work_len: 'weightedMeanCorrelated allocates the work memory itself',
  line_bayes_work_len: 'fitLineBayes allocates the work memory itself',
  line_scatter_at_chi2: 'option targetChi2 of fitLineScatter',
  format: 'OPEN: text output is not in the wrapper; a later row adds it',
  format_f32: 'OPEN: text output is not in the wrapper; a later row adds it',
};

export function missing(headerText, wrapperText, allowed = exceptions) {
  const names = [...headerText.matchAll(/^(?:const char \*|int32_t |void )rm_uncertain_(\w+)\(/gm)].map((m) => m[1]);
  assert.ok(names.length > 50, 'no function names found in the C header');
  return names.filter((n) => !(n in allowed) && !new RegExp(`\\b${camel(n)}\\b`).test(wrapperText));
}

test('every C function has a member of the wrapper or a reason', () => {
  assert.deepEqual(missing(header, wrapper), []);
});

test('a copy of the wrapper without one new function fails and names it', () => {
  const copy = wrapper.replaceAll('weightedMeanScaled', 'removed').replaceAll('agreesWithin', 'removed').replaceAll('parse', 'removed');
  assert.deepEqual(missing(header, copy), ['parse', 'weighted_mean_scaled', 'agrees_within']);
});

test('every exception has a reason and still names a C function', () => {
  for (const [name, reason] of Object.entries(exceptions)) {
    assert.ok(reason.length > 10, name);
    assert.ok(header.includes(`rm_uncertain_${name}(`), `${name} is not in the header`);
  }
});

// Given the committed plain API examples, when parsed, then both numbers match the replay data.
test('parse replays every parse example from tests/data/plain_api.tsv', async () => {
  const api = await load(readFileSync(process.env.WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`));
  const data = readFileSync(`${root}tests/data/plain_api.tsv`, 'utf8');
  const rows = [...data.matchAll(/^parse_uncertain\((".*?"), &ParseOptions::default\(\)\)\tOk\(\(([^,]+), ([^)]+)\)\)/gm)];
  assert.ok(rows.length > 0, 'parse replay cases must exist');
  for (const [, text, value, uncertainty] of rows) {
    assert.deepEqual(api.parse(JSON.parse(text)), { value: Number(value), uncertainty: Number(uncertainty) });
  }
});

// Given valid and invalid text, when parsing, then options, UTF-8 and errors survive the ABI.
test('parse handles options, Unicode, malformed input and recovery', async () => {
  const api = await load(readFileSync(process.env.WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm`));
  assert.deepEqual(api.parse('12'), { value: 12, uncertainty: 0 });
  assert.deepEqual(api.parse('12', { impliedLastDigit: true }), { value: 12, uncertainty: 1 });
  assert.deepEqual(api.parse('12 ± 1'), { value: 12, uncertainty: 1 });
  for (const text of ['', 'abc', '1.2.3', '1e', '1(2', '1+/- -2', '12 ± 1 trailing', '1\0']) {
    assert.throws(() => api.parse(text), (error) => error instanceof UncertainError &&
      error.status === 21 && error.statusName === 'parse_error' &&
      Number.isInteger(error.kind) && Number.isInteger(error.position));
  }
  assert.throws(() => api.parse(''), (error) => error.kind === 0 && error.position === 0);
  assert.throws(() => api.parse('12 ± 1 trailing'), (error) => error.kind === 7 &&
    error.position === new TextEncoder().encode('12 ± 1 ').length);
  for (const text of [null, 12, {}, new Uint8Array()]) assert.throws(() => api.parse(text), TypeError);
  assert.throws(() => api.parse('12', { impliedLastDigit: 1 }), TypeError);
  assert.deepEqual(api.parse('12'), { value: 12, uncertainty: 0 });
});
