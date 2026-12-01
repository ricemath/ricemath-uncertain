// Replay every oracle expression through the wrapper and compare host core bits.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load } from '../../wasm/js/uncertain.js';

const unary = new Map(`neg exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt sin cos tan
asin acos atan sinh cosh tanh asinh acosh atanh abs erf erfc gamma`.split(/\s+/)
  .map((name) => [name, ({ exp_m1: 'expM1', ln_1p: 'ln1p' })[name] ?? name]));
const binary = new Set(['add', 'sub', 'mul', 'div', 'pow', 'atan2', 'hypot']);
const operations = new Set(['input', 'constant', ...unary.keys(), ...binary, 'log', 'powf', 'powi']);
const seen = new Set();
const buffer = new ArrayBuffer(8);
const floats = new Float64Array(buffer), integers = new BigUint64Array(buffer);
function bits(value) {
  if (Number.isNaN(value)) return 'nan';
  floats[0] = value;
  return integers[0].toString(16).padStart(16, '0');
}
function evaluate(node, inputs, api) {
  if ('input' in node) {
    seen.add('input');
    return inputs[node.input].clone();
  }
  if ('constant' in node) {
    seen.add('constant');
    return api.exact(node.constant);
  }
  const { op, args } = node;
  assert.ok(operations.has(op), `unknown operation: ${op}`);
  seen.add(op);
  const left = evaluate(args[0], inputs, api);
  let right;
  try {
    if (unary.has(op)) return left[unary.get(op)]();
    right = evaluate(args[1], inputs, api);
    if (binary.has(op)) return left[op](right);
    return left[op](op === 'powi' ? args[1].constant : right.nominal());
  } finally {
    left.free();
    right?.free();
  }
}
async function main() {
  assert.ok(process.argv[2], 'usage: node tools/wasm/replay.mjs <module.wasm>');
  const api = await load(readFileSync(process.argv[2]));
  const files = ['cases_arith.json', 'cases_math.json'];
  const suites = files.map((file) => JSON.parse(readFileSync(new URL(`../oracle/${file}`, import.meta.url), 'utf8')).cases);
  const text = readFileSync(0, 'utf8').trim();
  const lines = text ? text.split(/\r?\n/).map((line) => JSON.parse(line)) : [];
  const mcLines = lines.filter((line) => 'mc' in line);
  const caseLines = lines.filter((line) => !('mc' in line));
  assert.equal(caseLines.length, suites.reduce((sum, cases) => sum + cases.length, 0), 'core line count');
  const key = (file, id) => JSON.stringify([file, id]);
  const expected = new Map();
  for (const line of caseLines) {
    assert.ok(files.includes(line.file), `unknown core file: ${line.file}`);
    const id = key(line.file, line.id);
    assert.ok(!expected.has(id), `duplicate core case: ${id}`);
    expected.set(id, line);
  }
  const differences = [];
  let compared = 0;
  for (const [index, file] of files.entries()) {
    for (const test of suites[index]) {
      const id = key(file, test.id), core = expected.get(id);
      assert.ok(core, `missing core case: ${id}`);
      expected.delete(id);
      const n = 1 + test.nominals.length;
      assert.ok(Array.isArray(core.matrix), `missing core matrix: ${id}`);
      assert.equal(core.matrix.length, n * n, `core matrix size: ${id}`);
      const check = (quantity, actual, wanted) => {
        assert.match(wanted, /^(?:[0-9a-f]{16}|nan)$/, `invalid core bits: ${id}, ${quantity}`);
        compared++;
        const actualBits = bits(actual);
        if (actualBits !== wanted) differences.push(`${file}, case ${test.id}, ${quantity}: ${actualBits} != ${wanted}`);
      };
      const inputs = api.correlatedValues(test.nominals, test.covariance);
      let result;
      try {
        result = evaluate(test.expression, inputs, api);
        check('nominal', result.nominal(), core.nominal);
        check('std_dev', result.stdDev(), core.std_dev);
        const matrix = api.covarianceMatrix([result, ...inputs]);
        assert.equal(matrix.length, n, `wasm matrix rows: ${id}`);
        matrix.forEach((row, i) => {
          assert.equal(row.length, n, `wasm matrix columns: ${id}`);
          row.forEach((value, j) => check(`matrix[${i}][${j}]`, value, core.matrix[i * n + j]));
        });
        inputs.forEach((input, i) => check(`covariance[${i}]`, api.covariance(result, input), core.matrix[1 + i]));
      } finally {
        result?.free();
        inputs.forEach((input) => input.free());
      }
    }
  }
  const mcNames = new Set(['linear', 'exp', 'sin_times', 'no_samples']);
  const linearInputs = () => [api.create(2, 0.3),
    ...api.correlatedValues([1, -0.5], [[0.04, 0.012], [0.012, 0.09]])];
  const linear = (v) => 3 * v[0] - 2 * v[1] + 0.5 * v[2] + 1;
  for (const core of mcLines) {
    assert.ok(mcNames.delete(core.mc), `unknown or duplicate Monte Carlo case: ${core.mc}`);
    const inputs = core.mc === 'exp' ? [api.create(1, 0.5)]
      : core.mc === 'sin_times' ? [api.create(1, 0.2), api.create(-3, 1.5)] : linearInputs();
    const f = core.mc === 'exp' ? (v) => api.libm.exp(v[0])
      : core.mc === 'sin_times' ? (v) => api.libm.sin(v[0]) * v[1] : linear;
    try {
      const result = api.monteCarlo(inputs, f, core.samples, BigInt(core.seed));
      assert.equal(result.samples, core.samples, `${core.mc}: samples`);
      for (const [js, rust] of [['mean', 'mean'], ['stdDev', 'std_dev'], ['low', 'low'], ['high', 'high']]) {
        assert.match(core[rust], /^(?:[0-9a-f]{16}|nan)$/, `invalid MC bits: ${core.mc}, ${rust}`);
        compared++;
        if (bits(result[js]) !== core[rust]) differences.push(`${core.mc}, ${rust}: ${bits(result[js])} != ${core[rust]}`);
      }
    } finally { inputs.forEach((input) => input.free()); }
  }
  assert.equal(mcNames.size, 0, `missing Monte Carlo cases: ${[...mcNames]}`);
  const probe = new Error('probe');
  let calls = 0;
  assert.throws(() => api.monteCarlo([], () => { calls++; throw probe; }, 10, 1), (error) => error === probe);
  assert.equal(calls, 1, 'failed callback must not run again');
  assert.deepEqual(api.monteCarlo([], () => 4, 10, 1n), { samples: 10, mean: 4, stdDev: 0, low: 4, high: 4 });
  assert.ok(Object.isFrozen(api.libm), 'libm is frozen');
  assert.equal(expected.size, 0, 'unexpected core cases');
  for (const op of operations) assert.ok(seen.has(op), `operation has no replay case: ${op}`);
  if (differences.length) {
    differences.slice(0, 50).forEach((difference) => console.error(difference));
    console.error(`wasm replay: ${differences.length} differences`);
    process.exitCode = 1;
  } else {
    console.log(`wasm replay: cases_arith.json ${suites[0].length} cases, cases_math.json ${suites[1].length} cases, ${mcLines.length} Monte Carlo cases, ${compared} values compared, 0 differences`);
  }
}
main().catch((error) => { console.error(error.message); process.exitCode = 1; });
