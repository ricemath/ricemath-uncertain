// Coverage: every function of capi/include/ricemath_uncertain.h has an Ada function in ada/src
// (the C name with a capital letter for each word, for example Weighted_Mean), or a reason below.
// Run: node --test ada/tests/coverage.mjs
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import test from "node:test";

/** C name without the prefix -> reason that Ada has no function of that name. */
export const exceptions = {
  status_name: "Error_Text gives the text of an error record",
  free: "values are plain records; there is no manual memory",
  clone: "values are plain records; assignment copies them",
  neg: "unary operator - on Uncertain",
  sub: "operator - on Uncertain",
  mul: "operator * on Uncertain",
  div: "operator / on Uncertain",
  fit_work_len_normal: "the fit functions own their work memory",
  fit_work_len_gls: "the fit functions own their work memory",
  combine_work_len: "Weighted_Mean_Correlated owns its work memory",
  format: "OPEN: text output has no Ada function; a later row adds it",
  format_f32: "OPEN: text output has no Ada function; a later row adds it",
  parse: "OPEN: text input has no Ada function; a later row adds it",
  ratio_interval: "OPEN: the ratio interval has no Ada function; a later row adds it",
  ratio_interval_of: "OPEN: the ratio interval has no Ada function; a later row adds it",
};

const ada = (name) => name.replace(/(^|_)(\w)/g, (_, u, c) => u + c.toUpperCase());

export function missing(header, specs, allowed = exceptions) {
  const names = [...header.matchAll(/^(?:const char \*|int32_t |void )rm_uncertain_(\w+)\(/gm)].map((m) => m[1]);
  assert.ok(names.length > 50, "no function names found in the C header");
  return names.filter((n) => !(n in allowed) && !new RegExp(`\\b${ada(n)}\\b`, "i").test(specs));
}

const header = readFileSync("capi/include/ricemath_uncertain.h", "utf8");
const specs = readdirSync("ada/src").filter((f) => f.endsWith(".ads"))
  .map((f) => readFileSync(`ada/src/${f}`, "utf8")).join("\n");

test("Given the C header, when ada/src is read, then each function is there or has a reason", () => {
  assert.deepEqual(missing(header, specs), []);
});

test("Given a copy of ada/src without a new function, when the test runs, then it names the function", () => {
  const copy = specs.replace(/\bAgrees_Within\b/gi, "Removed").replace(/\bWeights_Of_Mean\b/gi, "Removed");
  assert.deepEqual(missing(header, copy), ["weights_of_mean", "agrees_within"]);
});

test("Given the exceptions, when read, then each has a reason and names a C function", () => {
  for (const [name, reason] of Object.entries(exceptions)) {
    assert.ok(reason.length > 10, name);
    assert.ok(header.includes(`rm_uncertain_${name}(`), `${name} is not in the header`);
  }
});
