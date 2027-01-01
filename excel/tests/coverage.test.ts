import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const header = readFileSync(new URL("capi/include/ricemath_uncertain.h", root), "utf8");
const metadata = readFileSync(new URL("excel/generated/functions.json", root), "utf8");

/** C name without the prefix -> reason that the add-in has no custom function of that name. */
export const exceptions: Readonly<Record<string, string>> = {
  new: "a value is made with CORRELATED_VALUES, with one nominal and a 1 by 1 covariance",
  exact: "a plain number in a cell is already a value without uncertainty",
  exact_i64:
    "a worksheet cell is a 64-bit double and cannot hold 2^53 + 1, so no whole number reaches the checked constructor",
  free: "the wrapper owns the memory of every value; a cell never frees it",
  clone: "a value is not changed in place, so a copy is never needed",
  status_name: "the Excel error carries the status name in its message",
  ratio_interval: "OPEN: a later row adds the ratio interval to Excel",
  ratio_interval_of: "OPEN: a later row adds the ratio interval to Excel",
  monte_carlo: "it takes a callback, and a custom function cannot take one",
  fit_work_len_normal: "the wrapper owns the work memory of each fit",
  fit_work_len_gls: "the wrapper owns the work memory of each fit",
  combine_work_len: "WEIGHTED_MEAN_CORRELATED allocates the work memory itself",
  line_bayes_work_len: "FIT_LINE_BAYES allocates the work memory itself",
  line_scatter_at_chi2: "the option targetChi2 of FIT_LINE_SCATTER does the same",
  format: "the JavaScript package has no text output; Excel formats numbers itself",
  format_f32: "the JavaScript package has no text output; Excel formats numbers itself",
  parse: "the JavaScript package has no text input; Excel reads numbers itself",
};

/** Names of the C header (without prefix) that no custom function and no exception covers. */
export function missing(
  headerText: string,
  metadataText: string,
  allowed: Readonly<Record<string, string>> = exceptions,
): string[] {
  const names = [
    ...headerText.matchAll(/^(?:const char \*|int32_t |void )rm_uncertain_(\w+)\(/gm),
  ].map((m) => m[1] ?? "");
  assert.ok(names.length > 50, "no function names found in the C header");
  const ids = new Set([...metadataText.matchAll(/"id": "(\w+)"/g)].map((m) => m[1] ?? ""));
  return names.filter((n) => !(n in allowed) && !ids.has(n.toUpperCase()));
}

await test("Given the C header, every function has a custom function or a reason", (): void => {
  assert.deepEqual(missing(header, metadata), []);
});

await test("Given metadata without new functions, the test fails and names them", (): void => {
  const copy = metadata
    .replaceAll('"id": "WEIGHTS_OF_MEAN"', '"id": "X1"')
    .replaceAll('"id": "HYPOT"', '"id": "X2"');
  assert.deepEqual(missing(header, copy), ["hypot", "weights_of_mean"]);
});

await test("Given the exceptions, each has a reason and names a C function", (): void => {
  for (const [name, reason] of Object.entries(exceptions)) {
    assert.ok(reason.length > 10, name);
    assert.ok(header.includes(`rm_uncertain_${name}(`), `${name} is not in the header`);
  }
});
