import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { readFixture, within } from "./scalar_replay.mjs";

const cases = JSON.parse(readFileSync("tools/oracle/cases_math.json", "utf8")).cases;
const number = v => ({nan: NaN, inf: Infinity, "-inf": -Infinity}[String(v).toLowerCase()] ?? Number(v));
const text = v => Number.isNaN(v) ? "NaN" : v === Infinity ? "Inf" : v === -Infinity ? "-Inf" : Object.is(v, -0) ? "-0.0" : String(v);
const tolerance = readFixture("math_o.jsonl").header.tolerance_rel;
const f32spec = readFileSync("docs/f32.md", "utf8");
const factor = Number(f32spec.match(/f32 rule factor (\d+)/)[1]);
const epsilon = 2 ** -23;
function probe(points, precision = "64") {
  const input = points.flatMap(p => [precision, p.op, text(p.x), text(p.y ?? 0), p.wrap ?? "none", text(p.off ?? 0)]).join("\n") + "\n";
  const run = spawnSync("target/ada/bin/math_probe", [], {input, encoding: "utf8", maxBuffer: 2 ** 24});
  assert.equal(run.status, 0, run.stdout.slice(-500) + run.stderr);
  const values = run.stdout.trim().split("\n").map(line => line.trim().split(/\s+/).map(number));
  assert.equal(values.length, points.length);
  return values;
}
function point(c) {
  const expr = c.composed ? c.expression.args[0] : c.expression;
  return {op: c.function, x: c.nominals[0], y: expr.args[1]?.constant ?? c.nominals[1],
    wrap: c.composed ? c.expression.op : "none", off: c.covariance[0][1] / 0.25};
}
function close(a, e, tol = tolerance, context = "identity") {
  assert.ok(Number.isFinite(a) && Math.abs(a-e) <= tol * Math.max(1, Math.abs(e)), `${context}: ${a} != ${e}`);
}

test("Given every math fixture, when Ada replays both types, then oracle components pass", t => {
  if (spawnSync("gprbuild", ["--version"]).status !== 0 || spawnSync("gprls", ["-P", "aunit", "-s"]).status !== 0) {
    t.skip("Ada compiler or AUnit unavailable"); return;
  }
  const build = spawnSync("nice", ["-n", "10", "gprbuild", "-P", "ada/tests/tests.gpr", "-j2"], {encoding: "utf8"});
  assert.equal(build.status, 0, build.stdout + build.stderr);
  const points = cases.map(point), wide = probe(points);
  const rounded = points.map(p => ({...p, x: Math.fround(p.x), y: Math.fround(p.y)}));
  const baseline = probe(rounded), narrow = probe(rounded, "32");
  let f32count = 0;
  for (const route of ["o", "x"]) {
    const {header, rows} = readFixture(`math_${route}.jsonl`);
    assert.equal(rows.length, cases.length);
    for (const row of rows) {
      const c = cases[row.id], actual = wide[row.id];
      assert.equal(row.function, c.function);
      const expected = [row.nominal, ...(row.derivatives ?? []), row.std_dev].map(number);
      const tol = header.tolerance_rel_by_function?.[c.function] ?? header.tolerance_rel;
      const context = `${route}:${row.id}:${c.function}`;
      if (c.undefined_derivative) {
        assert.ok(Number.isNaN(actual[3]), `${context}: U4`);
        if (route === "o") assert.ok(within(actual[0], expected[0], tol), context);
      } else {
        assert.equal(row[`${route}_outcome`], "values", context);
        for (let i = 0; i < 4; i++) {
          if (route === "x" && row.x_skip?.[["nominal", "d0", "d1", "std_dev"][i]]) continue;
          assert.ok(within(actual[i], expected[i], tol), `${context} component ${i}: ${actual[i]} != ${expected[i]}`);
        }
      }
      if (route !== "o") continue;
      // Use the existing docs/f32.md scope and input-rounding bound.
      const normal = v => v === 0 || (Number.isFinite(Math.fround(v)) && Math.abs(Math.fround(v)) >= 2 ** -126);
      const base = baseline[row.id], small = narrow[row.id];
      if (![...c.nominals, ...c.covariance.flat(), expected[0], ...(c.undefined_derivative ? [] : expected.slice(1))].every(normal)) continue;
      if (!c.undefined_derivative && !base.every(Number.isFinite)) continue;
      f32count++;
      if (c.undefined_derivative) {
        assert.ok(Number.isNaN(small[3]), `${context}: f32 U4`); continue;
      }
      for (let i = 0; i < 4; i++) {
        const scale = expected[i] === 0 ? 1 : Math.abs(expected[i]);
        assert.ok(Number.isFinite(small[i]) && Math.abs(small[i]-expected[i])/scale <= Math.abs(base[i]-expected[i])/scale + factor*epsilon,
          `${context}: f32 component ${i}: ${small[i]} vs ${expected[i]}, rounded ${base[i]}`);
      }
    }
  }
  assert.ok(f32count > 2300);
  t.diagnostic(`2494 rows per route in f64; ${f32count} in f32 scope`);
  boundaries();
});

function boundaries() {
  const points = [], checks = [];
  const add = (op, x, y, check) => { points.push({op, x, y}); checks.push(check); };
  for (const z of [0, -0]) {
    for (const op of ["ln", "log10", "log2", "sqrt", "cbrt", "abs"])
      add(op, z, 0, v => assert.ok(Number.isNaN(v[1])));
    for (const [x, y] of [[z,z],[z,-2]])
      add("atan2", x, y, v => assert.ok(Number.isNaN(v[1]) && Number.isNaN(v[2])));
    add("atan2", z, 2, v => assert.equal(v[1], 0.5));
    for (const p of [0,1,2]) add("powf", z, p, v => assert.ok(v[1] === (p === 1 ? 1 : 0)));
    for (const p of [-1,0.5]) add("powf", z, p, v => assert.ok(Number.isNaN(v[1])));
  }
  for (const [x,y] of [[-2,2],[2,0],[2,1],[2,-2]]) add("log", x, y, v => assert.ok(Number.isNaN(v[1])));
  for (const x of [-1,1]) for (const op of ["asin","acos","atanh"]) add(op,x,0,v=>assert.ok(Number.isNaN(v[1])));
  for (const x of [-400,400]) add("tanh",x,0,v=>assert.equal(v[1],0));
  for (const x of [NaN,-Infinity,-33,-32,-1,-0,0]) add("digamma",x,0,v=>assert.ok(Number.isNaN(v[0])));
  add("digamma",Infinity,0,v=>assert.equal(v[0],Infinity));
  for (const precision of ["64","32"]) probe(points,precision).forEach((v,i)=>checks[i](v));
  const xs = [-31.75,-0.25,0.25,15.5,16,16.5,32.25];
  const psi = probe(xs.flatMap(x=>[{op:"digamma",x},{op:"digamma",x:x+1}]));
  xs.forEach((x,i)=>close(psi[2*i+1][0]-psi[2*i][0],1/x));
  for (const x of [-32.25,-32.5,-32.75,-100.25,-1048576.25]) {
    const v = probe([{op:"digamma",x},{op:"digamma",x:1-x}]);
    const cot = x%1 === -0.5 ? 0 : x%1 === -0.25 ? -1 : 1;
    close(v[0][0]-v[1][0],-Math.PI*cot);
  }
  const h = 1/256, central = (f,x) => {
    const slope = s => (f(x+s)-f(x-s))/(2*s);
    return (4*slope(h/2)-slope(h))/3;
  };
  for (const [op,f] of [["log10",Math.log10],["log2",Math.log2],["log",x=>Math.log(x)/Math.log(3)],["powf",x=>x*x],["abs",Math.abs]]) {
    const p = [2,4,8].map(x=>({op,x:op==="abs"?-x:x,y:op==="log"?3:2}));
    probe(p).forEach((v,i)=>close(v[1],central(f,p[i].x),readFixture("math_x.jsonl").header.tolerance_rel,op));
  }
  for (const [x,y] of [[3,4],[-3,-4],[0,4]]) {
    const v = probe([{op:"atan2",x,y}])[0];
    close(v[1],central(a=>Math.atan2(a,y),x),readFixture("math_x.jsonl").header.tolerance_rel);
    close(v[2],central(b=>Math.atan2(x,b),y),readFixture("math_x.jsonl").header.tolerance_rel);
  }
  for (const u of [Math.exp(-0.5),Math.exp(-2),0.25,0.5,0.75,1]) {
    for (const angle of [1/12,7/12,0.125,0.375,0.625,0.875]) {
      const [x,y] = probe([{op:"box_muller",x:u,y:angle}])[0];
      close(Math.exp(-(x*x+y*y)/2),u);
      if (angle===1/12) { const r=u===Math.exp(-0.5)?1:u===Math.exp(-2)?2:Math.sqrt(-2*Math.log(u)); close(x,r*Math.sqrt(3)/2); close(y,r/2); }
    }
  }
}
