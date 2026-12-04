import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, STATUS, UncertainError } from "../../wasm/js/uncertain.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { covariance, correlation } from "../src/functions.ts";

await test("Given no engine, when read, then initialization fails", (): void => {
  assert.throws((): unknown => engine(), /not initialized/);
});
const path = process.env.RICEMATH_UNCERTAIN_WASM;
assert.ok(path, "RICEMATH_UNCERTAIN_WASM must name the compiled module");
const api = await load(readFileSync(path));
setEngine(api);

await test("Given wasm values, dispatch equals the wrapper and analytic results", (): void => {
  const a = api.create(10, 0.5);
  const b = a.neg();
  const c = api.create(20, 2);
  const exact = api.exact(1);
  try {
    for (const [left, right] of [
      [a, b],
      [a, c],
      [a, a],
      [a, exact],
    ] as const) {
      assert.ok(Object.is(covariance(left, right), api.covariance(left, right)));
      assert.ok(Object.is(correlation(left, right), api.correlation(left, right)));
    }
    assert.equal(covariance(a, b), -a.variance());
    assert.equal(correlation(a, b), -1);
    assert.equal(covariance(a, c), 0);
    assert.equal(correlation(a, c), 0);
    assert.ok(Number.isNaN(correlation(a, exact)));
  } finally {
    for (const value of [a, b, c, exact]) value.free();
  }
});

await test("Given invalid std_dev, call throws NUM naming the input", (): void => {
  assert.throws((): unknown => call(() => api.create(1, -1)), /#NUM!.*std_dev/);
});

await test("Given wrapper status errors, call maps input and internal failures", (): void => {
  for (const status of [1, 2, 3, 4, 5, 8, 10]) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new UncertainError(status, api.statusName(status));
        }),
      /#NUM!/,
    );
  }
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new UncertainError(STATUS.UNKNOWN_ERROR, "unknown_error");
      }),
    /#VALUE!/,
  );
  const original = new TypeError("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});

await test("Given an Office error factory, call throws its result", (): void => {
  const mapped = new Error("Office error");
  setErrorFactory((code, message): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /std_dev/);
    return mapped;
  });
  try {
    assert.throws(
      (): unknown => call(() => api.create(1, NaN)),
      (error: unknown): boolean => error === mapped,
    );
  } finally {
    setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  }
});
