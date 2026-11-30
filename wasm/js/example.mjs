import { load, UncertainError } from './uncertain.js';
import { readFileSync } from 'node:fs';

const api = await load(readFileSync(process.argv[2]));
const format = (v) => String(Number(v.toPrecision(15)));
const owned = [];
try {
  const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
  owned.push(x, y);
  const results = [];
  for (const compute of [() => x.mul(y), () => x.div(y), () => x.sub(x), () => x.sin()]) {
    const value = compute();
    owned.push(value);
    results.push(value);
  }
  const labels = ['x * y', 'x / y', 'x - x', 'sin(x)'];
  results.forEach((v, i) => console.log(`${labels[i]}: ${format(v.nominal())} ${format(v.stdDev())}`));
  console.log(`correlation: ${format(api.correlation(results[0], results[1]))}`);
  try {
    const value = api.create(1.0, -1.0);
    owned.push(value);
    throw new Error('Expected an invalid standard deviation error');
  } catch (error) {
    if (!(error instanceof UncertainError)) throw error;
    console.log(`status: ${format(error.status)} ${error.statusName}`);
  }
  const mc = api.monteCarlo([x, y], (v) => v[0] * v[1], 20000, 20261129);
  console.log(`monte carlo x * y: ${format(mc.mean)} ${format(mc.stdDev)}`);
} finally {
  for (const value of owned.reverse()) value.free();
}
