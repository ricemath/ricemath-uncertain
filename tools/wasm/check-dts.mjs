import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';

async function main() {
  assert.ok(process.argv[2], 'usage: node tools/wasm/check-dts.mjs <module.wasm>');
  const read = (path) => readFile(new URL(path, import.meta.url), 'utf8');
  const [declarations, header, bytes, wrapper] = await Promise.all([
    read('../../wasm/js/uncertain.d.ts'), read('../../capi/include/ricemath_uncertain.h'),
    readFile(process.argv[2]), import('../../wasm/js/uncertain.js'),
  ]);
  const { load, Uncertain, UncertainError, STATUS } = wrapper;
  const api = await load(bytes);
  const matches = (text, pattern) => [...text.matchAll(pattern)].map((match) => match[1]);
  const block = (start) => {
    const lines = declarations.split(/\r?\n/), index = lines.indexOf(start);
    assert.ok(index >= 0, `missing declaration block: ${start}`);
    const end = lines.indexOf('}', index + 1);
    assert.ok(end > index, `missing closing brace: ${start}`);
    return lines.slice(index + 1, end).join('\n');
  };
  const failures = [];
  const compare = (label, actual, declared) => {
    for (const name of actual) if (!declared.includes(name)) failures.push(`${label}: missing declaration ${name}`);
    for (const name of declared) if (!actual.includes(name)) failures.push(`${label}: missing runtime member ${name}`);
  };
  const exports = Object.keys(wrapper), methods = Object.getOwnPropertyNames(Uncertain.prototype).filter((name) => name !== 'constructor');
  const members = Object.keys(api);
  compare('exports', exports, matches(declarations, /^export declare (?:function|class|const) (\w+)/gm));
  compare('Uncertain', methods, matches(block('export declare class Uncertain {'), /^  (\w+)\(/gm));
  compare('UncertainModule', members, matches(block('export interface UncertainModule {'), /^  (\w+)[(:]/gm));
  const statuses = Object.fromEntries([...header.matchAll(/^#define RM_UNCERTAIN_(\w+) (\d+)$/gm)].map((m) => [m[1], Number(m[2])]));
  compare('STATUS', Object.keys(STATUS), Object.keys(statuses));
  for (const [name, value] of Object.entries(statuses)) {
    if (STATUS[name] !== value) failures.push(`STATUS: ${name}: runtime ${STATUS[name]}, header ${value}`);
  }
  if (failures.length) throw new Error(failures.join('\n'));
  const owned = [];
  const keep = (value) => { owned.push(value); return value; };
  const error = (status) => (e) => e instanceof UncertainError && e.status === status &&
    e.statusName === api.statusName(status) && e.message === `${e.statusName} (status ${status})`;
  try {
    const x = keep(api.create(3.0, 0.4)), y = keep(api.create(2.0, 0.3));
    assert.equal(keep(x.add(y)).nominal(), 5);
    assert.equal(keep(x.sub(x)).stdDev(), 0);
    assert.equal(api.covarianceMatrix([x, y])[0][0], x.variance());
    assert.throws(() => api.create(1.0, -1.0), error(1));
    assert.equal(api.statusName(1), 'invalid_std_dev');
    assert.equal(api.statusName(999), 'unknown');
    assert.ok(Object.isFrozen(STATUS));
    assert.equal(keep(api.exact(7)).stdDev(), 0);
    assert.deepEqual(api.correlatedValues([], []), []);
    assert.deepEqual(api.covarianceMatrix([]), []);
    const correlated = api.correlatedValues([3, 2], [[4, 2], [2, 1]]);
    correlated.forEach(keep);
    assert.deepEqual(api.covarianceMatrix(correlated), [[4, 2], [2, 1]]);
    assert.equal(api.covariance(...correlated), 2);
    assert.equal(api.correlation(...correlated), 1);
    for (const matrix of [[], [[1]], [[1, 0], [0]]]) {
      assert.throws(() => api.correlatedValues([1, 2], matrix), error(2));
    }
    for (const exponent of [0.5, NaN, Infinity, 2147483648, -2147483649]) assert.throws(() => x.powi(exponent), RangeError);
    const compiled = await WebAssembly.compile(bytes), other = await load(compiled);
    const foreign = keep(other.exact(1));
    for (const value of [foreign, {}, null]) {
      for (const name of ['add', 'sub', 'mul', 'div', 'pow', 'atan2', 'hypot']) assert.throws(() => x[name](value), TypeError);
      assert.throws(() => api.covariance(x, value), TypeError);
      assert.throws(() => api.correlation(value, x), TypeError);
      assert.throws(() => api.covarianceMatrix([x, value]), TypeError);
    }
    const fromBuffer = await load(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
    assert.equal(fromBuffer.version(), api.version());
    // Compare every numeric method with a call through the raw ABI, independent of the wrapper tables.
    const { exports: raw } = await WebAssembly.instantiate(compiled, { env: { rm_wasm_host_call: () => NaN } });
    const slot = raw.rm_wasm_alloc(8), handles = [];
    const direct = (name, args, ownedResult = true) => {
      assert.equal(raw[`rm_uncertain_${name}`](...args, slot), 0, name);
      const view = new DataView(raw.memory.buffer);
      if (!ownedResult) return view.getFloat64(slot, true);
      const h = view.getUint32(slot, true); handles.push(h); return h;
    };
    try {
      const a = direct('new', [3, 0.4]), b = direct('new', [2, 0.3]);
      for (const name of methods.filter((name) => name !== 'free')) {
        const c = ({ stdDev: 'std_dev', expM1: 'exp_m1', ln1p: 'ln_1p' })[name] ?? name;
        const binary = ['add', 'sub', 'mul', 'div', 'pow', 'atan2', 'hypot'].includes(name);
        const scalar = ['log', 'powf', 'powi'].includes(name);
        const getter = ['nominal', 'stdDev', 'variance'].includes(name);
        const expected = direct(c, [a, ...(binary ? [b] : scalar ? [2] : [])], !getter);
        const actual = x[name](...(binary ? [y] : scalar ? [2] : []));
        if (getter) assert.equal(actual, expected, name);
        else {
          keep(actual);
          assert.equal(actual.nominal(), direct('nominal', [expected], false), name);
          assert.equal(actual.stdDev(), direct('std_dev', [expected], false), name);
        }
      }
    } finally {
      handles.forEach((h) => raw.rm_uncertain_free(h));
      raw.rm_wasm_free(slot, 8);
    }
    x.free(); x.free();
    assert.throws(() => x.nominal(), error(5));
    assert.throws(() => x.add(y), error(5));
  } finally { owned.forEach((value) => value.free()); }
  console.log(`JavaScript wrapper: ${exports.length} module exports, ${methods.length} methods, ${members.length} module members, ${Object.keys(STATUS).length} status codes agree with uncertain.d.ts and the header; calls passed`);
}
main().catch((error) => { console.error(error.message); process.exitCode = 1; });
