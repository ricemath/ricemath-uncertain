// Coverage: every function of capi/include/ricemath_uncertain.h has a JavaScript member in
// wasm/js/uncertain.js (the C name in camelCase), or a reason below. Run: node --test wasm/tests/coverage.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const header = readFileSync(`${root}capi/include/ricemath_uncertain.h`, 'utf8');
const wrapper = readFileSync(`${root}wasm/js/uncertain.js`, 'utf8');
const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());

/** C name without the prefix -> reason that the wrapper has no member of that name. */
export const exceptions = {
  fit_work_len_normal: 'the wrapper owns the work memory of each fit; the caller never sizes it',
  fit_work_len_gls: 'the wrapper owns the work memory of each fit; the caller never sizes it',
  combine_work_len: 'weightedMeanCorrelated allocates the work memory itself',
  line_bayes_work_len: 'fitLineBayes allocates the work memory itself',
  line_scatter_at_chi2: 'option targetChi2 of fitLineScatter',
  format: 'OPEN: text output is not in the wrapper; a later row adds it',
  format_f32: 'OPEN: text output is not in the wrapper; a later row adds it',
  ratio_interval: 'OPEN: the ratio interval is in the C and Python bindings; a later row adds it here',
  ratio_interval_of: 'OPEN: the ratio interval is in the C and Python bindings; a later row adds it here',
  parse: 'OPEN: text input is not in the wrapper; a later row adds it',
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
  const copy = wrapper.replaceAll('weightedMeanScaled', 'removed').replaceAll('agreesWithin', 'removed');
  assert.deepEqual(missing(header, copy), ['weighted_mean_scaled', 'agrees_within']);
});

test('every exception has a reason and still names a C function', () => {
  for (const [name, reason] of Object.entries(exceptions)) {
    assert.ok(reason.length > 10, name);
    assert.ok(header.includes(`rm_uncertain_${name}(`), `${name} is not in the header`);
  }
});
