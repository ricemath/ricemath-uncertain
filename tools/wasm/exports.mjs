import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';

async function main() {
  const path = process.argv[2];
  assert.ok(path, 'usage: node tools/wasm/exports.mjs <module.wasm>');
  const header = await readFile(
    new URL('../../capi/include/ricemath_uncertain.h', import.meta.url), 'utf8',
  );
  const names = [...header.matchAll(/^(?:const char \*|int32_t |void )(rm_uncertain_\w+)\(/gm)]
    .map((match) => match[1]);
  assert.ok(names.length > 0, 'no function names found in C header');
  const module = await WebAssembly.compile(await readFile(path));
  const exports = new Map(WebAssembly.Module.exports(module).map(({ name, kind }) => [name, kind]));
  const failures = [];
  for (const name of [...names, 'rm_wasm_alloc', 'rm_wasm_free', 'rm_wasm_monte_carlo',
    ...['exp', 'ln', 'sin', 'cos'].map((name) => `rm_wasm_libm_${name}`)]) {
    if (exports.get(name) !== 'function') failures.push(`missing function export: ${name}`);
  }
  if (exports.get('memory') !== 'memory') failures.push('missing memory export: memory');
  assert.deepEqual(WebAssembly.Module.imports(module), [
    { module: 'env', name: 'rm_wasm_host_call', kind: 'function' },
  ], 'exact host import');
  if (failures.length) throw new Error(failures.join('\n'));

  const { exports: api } = await WebAssembly.instantiate(module, { env: { rm_wasm_host_call: () => NaN } });
  const slot = api.rm_wasm_alloc(16);
  assert.notEqual(slot, 0, 'rm_wasm_alloc(16) returned null');
  assert.equal(slot % 8, 0, 'rm_wasm_alloc(16) returned an unaligned pointer');
  assert.equal(api.rm_wasm_monte_carlo(0, 0, 1, 1, 1n, 0), 5, 'null MC output');
  new Float64Array(api.memory.buffer, slot, 2).fill(123);
  assert.equal(api.rm_wasm_monte_carlo(0, 0, 1, 1, 1n, slot), 5, 'null MC inputs');
  assert.deepEqual([...new Float64Array(api.memory.buffer, slot, 2)], [123, 123], 'MC error preserves output');
  const handles = [];
  const status = (name, args, expected = 0) => {
    assert.equal(api[name](...args), expected, `${name}(${args.join(', ')}) status`);
  };
  const handle = (name, args) => {
    status(name, [...args, slot]);
    const value = new DataView(api.memory.buffer).getUint32(slot, true);
    assert.notEqual(value, 0, `${name} returned a null handle`);
    handles.push(value);
    return value;
  };
  try {
    const x = handle('rm_uncertain_new', [3.0, 0.4]);
    const y = handle('rm_uncertain_new', [2.0, 0.3]);
    const sum = handle('rm_uncertain_add', [x, y]);
    status('rm_uncertain_nominal', [sum, slot]);
    assert.equal(new DataView(api.memory.buffer).getFloat64(slot, true), 5,
      'rm_uncertain_nominal(add(x, y))');
    const difference = handle('rm_uncertain_sub', [x, x]);
    status('rm_uncertain_std_dev', [difference, slot]);
    assert.equal(new DataView(api.memory.buffer).getFloat64(slot, true), 0,
      'rm_uncertain_std_dev(sub(x, x))');
    status('rm_uncertain_new', [1.0, -1.0, slot], 1);
    const start = api.rm_uncertain_status_name(1) >>> 0;
    let text = '';
    for (let offset = start; ; offset += 1) {
      assert.ok(offset < api.memory.buffer.byteLength, 'rm_uncertain_status_name: missing NUL');
      const byte = new DataView(api.memory.buffer).getUint8(offset);
      if (byte === 0) break;
      text += String.fromCharCode(byte);
    }
    assert.equal(text, 'invalid_std_dev', 'rm_uncertain_status_name(1)');
  } finally {
    for (const value of handles) api.rm_uncertain_free(value);
    api.rm_wasm_free(slot, 16);
  }
  console.log(`wasm exports: ${names.length} functions of capi/include/ricemath_uncertain.h, memory, rm_wasm_alloc, rm_wasm_free; smoke calls passed`);
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
