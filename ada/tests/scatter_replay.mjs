import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import test from "node:test";
// Probe protocol: command, then x, y, sx, sy, rho and extras, each as a count and its values.
const ERR = {tooFew: 0, dimension: 1, nonFinite: 2, invalid: 3, singular: 4, noDof: 6};
const fixture = name => JSON.parse(readFileSync(`tests/fixtures/${name}`, "utf8"));
const num = v => Number(v);
function probe(jobs) {
  const input = jobs.map(j => [j.cmd, ...[j.x, j.y, j.sx, j.sy, j.rho ?? [], j.extra ?? []].flatMap(a => [a.length, ...a])].join(" ")).join("\n") + "\n";
  const r = spawnSync("target/ada/bin/scatter_probe", [], {encoding: "utf8", input, maxBuffer: 2 ** 26});
  assert.equal(r.status, 0, r.stdout + r.stderr);
  const rows = r.stdout.trim().split("\n");
  assert.equal(rows.length, jobs.length);
  return rows.map(row => row.trim().split(/\s+/));
}
const values = row => row.slice(1).map(Number);
const rel = (got, want, scale) => Math.abs(got - want) / scale;
// Largest difference scaled by the largest entry of the group, as in the Rust test.
function close(got, want, tol, what) {
  const scale = Math.max(...want.map(Math.abs), Number.MIN_VALUE);
  got.forEach((g, i) => assert.ok(rel(g, want[i], scale) <= tol, `${what}[${i}]: ${g} vs ${want[i]}`));
}
const adaReady = t => {
  if (spawnSync("gprbuild", ["--version"]).status !== 0) { t.skip("Ada compiler unavailable"); return false; }
  const b = spawnSync("nice", ["-n", "10", "gprbuild", "-P", "ada/tests/tests.gpr", "-j2"], {encoding: "utf8"});
  assert.equal(b.status, 0, b.stdout + b.stderr);
  return true;
};
const data = c => ({x: c.x, y: c.y, sx: c.sx, sy: c.sy, rho: c.rho ?? []});

test("Given the line scatter reference file, when Ada fits it, then each result agrees within the Rust tolerance", t => {
  if (!adaReady(t)) return;
  const doc = fixture("line_scatter.json");
  const tol = doc.header.tolerance_rel;
  const lines = ["YOnX", "XOnY", "Bisector", "Orthogonal"];
  const jobs = [];
  for (const c of doc.cases) {
    lines.forEach((name, i) => jobs.push({cmd: i + 1, ...data(c), name, want: c.bces[name]}));
    jobs.push({cmd: 7, ...data(c), extra: [c.eval.a, c.eval.b, c.eval.eps], chi: c.eval.chi2});
    jobs.push({cmd: 8, ...data(c), extra: [c.eval.a, c.eval.b, c.eval.eps], ll: c.eval.ln_likelihood});
    jobs.push({cmd: 6, ...data(c), ml: c.ml});
    jobs.push({cmd: 5, ...data(c)});
  }
  const rows = probe(jobs);
  jobs.forEach((j, k) => {
    const row = rows[k];
    assert.equal(row[0], "ok", `job ${k} (${j.cmd}): ${row}`);
    const v = values(row);
    if (j.cmd <= 4) {
      close(v.slice(0, 2), j.want.params.map(num), tol, `${j.name} params`);
      close(v.slice(2, 6), j.want.cov.map(num), tol, `${j.name} cov`);
      close([v[8]], [num(j.want.intrinsic_variance)], tol, `${j.name} variance`);
    } else if (j.cmd === 7) close(v, [num(j.chi)], 1e-12, "chi2");
    else if (j.cmd === 8) close(v, [num(j.ll)], 1e-12, "ln likelihood");
    else if (j.cmd === 6) {
      close(v.slice(0, 2), [j.ml.a, j.ml.b].map(num), tol, "ml params");
      close([v[7], v[9]], [j.ml.s, j.ml.ln_likelihood].map(num), tol, "ml scatter");
    } else {
      const dof = j.x.length - 2;
      assert.equal(v[8], dof);
      if (v[6] > 0) assert.ok(Math.abs(v[7] - dof) <= 1e-6, "chi2 at the target");
    }
  });
});

test("Given the Bayes reference file, when Ada runs the first 50 sweeps, then the chain agrees", t => {
  if (!adaReady(t)) return;
  const doc = fixture("line_bayes.json");
  const c = doc.chain;
  const extra = [c.components, 0, 50, 1, c.seed, ...c.upper.map(Number)];
  const [row] = probe([{cmd: 10, ...data(c), extra}]);
  assert.equal(row[0], "ok", row.join(" "));
  const v = values(row);
  assert.equal(v[8], 50);
  const chain = v.slice(9);
  assert.equal(chain.length, 150);
  c.chain.forEach((r, i) => r.forEach((w, j) =>
    assert.ok(Math.abs(chain[3 * i + j] - w) <= doc.tolerance_chain_rel * Math.max(Math.abs(w), 1), `sweep ${i} item ${j}`)));
});

test("Given invalid input, when Ada runs the new functions, then each gives the named error", t => {
  if (!adaReady(t)) return;
  const x = [0, 1, 2, 3, 4], y = [0, 1.5, 1.5, 3.5, 3], sy = [0.1, 0.1, 0.1, 0.1, 0.1], sx = [0, 0, 0, 0, 0];
  const bx = [0, 1, 2, 3, 4, 5, 6, 7], by = [0.1, 1.2, 1.9, 3.2, 3.9, 5.1, 6.2, 6.8];
  const bs = bx.map(() => 0.2), bt = bx.map(() => 0.1);
  const opt = [3, 5, 10, 1, 1], flags = n => Array(n).fill(0);
  const cases = [
    [{cmd: 1, x, y: y.slice(0, 4), sx, sy}, ERR.dimension],
    [{cmd: 1, x: x.slice(0, 2), y: y.slice(0, 2), sx: sx.slice(0, 2), sy: sy.slice(0, 2)}, ERR.tooFew],
    [{cmd: 7, x, y, sx, sy: [0, 1, 1, 1, 1], extra: [0, 1, 0]}, ERR.invalid],
    [{cmd: 7, x, y, sx, sy, extra: [0, 1, -1]}, ERR.invalid],
    [{cmd: 9, x, y, sx, sy, extra: [0]}, ERR.invalid],
    [{cmd: 6, x: x.slice(0, 3), y: y.slice(0, 3), sx: sx.slice(0, 3), sy: sy.slice(0, 3)}, ERR.tooFew],
    [{cmd: 10, x: bx, y: by.slice(0, 7), sx: bt, sy: bs, extra: [...opt, ...flags(8)]}, ERR.dimension],
    [{cmd: 10, x: bx, y: by, sx: bt, sy: bs, extra: [3, 5, 10, 0, 1, ...flags(8)]}, ERR.noDof],
    [{cmd: 10, x: bx, y: by, sx: bt, sy: bs, extra: [...opt, 1, 1, 1, 1, 0, 0, 0, 0]}, ERR.tooFew],
  ];
  const rows = probe(cases.map(([j]) => j));
  cases.forEach(([, want], i) => assert.deepEqual(rows[i], ["err", String(want)], `case ${i}`));
  // A valid Bayes call returns the chain with the requested length.
  const [ok] = probe([{cmd: 10, x: bx, y: by, sx: bt, sy: bs, extra: [...opt, ...flags(8)]}]);
  assert.equal(ok[0], "ok");
  assert.equal(values(ok).length, 9 + 30);
});

test("Given the Ada page example, when Ada runs it, then the output equals the page", t => {
  if (!adaReady(t)) return;
  const page = readFileSync("docs/ada.md", "utf8");
  const want = page.split("### Line fits with intrinsic scatter")[1].match(/```text\n(.*)\n```/)[1];
  const [row] = probe([{cmd: 5, x: [0, 1, 2, 3, 4], y: [0, 1.5, 1.5, 3.5, 3], sx: [0, 0, 0, 0, 0], sy: [0.1, 0.1, 0.1, 0.1, 0.1]}]);
  assert.equal(row[0], "ok");
  const v = values(row);
  assert.equal([v[0], v[1], v[6], v[7], v[8]].map(n => n.toFixed(3)).join(" ").replace(/\.000$/, ""), want.replace(/3\.000 3$/, "3.000 3"));
});
