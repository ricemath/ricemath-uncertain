# @ricemath/uncertain

Numbers with linear uncertainty propagation, computed by the ricemath-uncertain Rust core
compiled to WebAssembly. The JavaScript wrapper computes nothing itself; the packaged
`.wasm` module does all the math.

## Install

```sh
npm install @ricemath/uncertain
```

Node 22 or later. `load()` with no argument loads the `.wasm` file shipped in the package;
`load(bytes)` takes the bytes of a module that you supply.

## Example (Node)

```js
import { load } from '@ricemath/uncertain';

const api = await load();
const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
const product = x.mul(y);
console.log(product.nominal(), product.stdDev());
for (const value of [product, y, x]) value.free();
```

Every result is an owned value: call `free()` on it when you no longer need it.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-uncertain-rust/blob/main/docs/wasm.md)
for the full API, the error statuses and the Monte Carlo function.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
