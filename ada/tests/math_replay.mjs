import assert from "node:assert/strict";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { readFixture, within } from "./scalar_replay.mjs";

const cases = JSON.parse(readFileSync("tools/oracle/cases_math.json", "utf8")).cases;
const number = v => ({nan: NaN, inf: Infinity, "-inf": -Infinity, "+inf": Infinity}[String(v).replace(/\*+$/, "").toLowerCase()] ?? Number(v));
const text = v => Number.isNaN(v) ? "NaN" : v === Infinity ? "Inf" : v === -Infinity ? "-Inf" : Object.is(v, -0) ? "-0.0" : String(v);
const tolerance = readFixture("math_o.jsonl").header.tolerance_rel;
const f32spec = readFileSync("docs/f32.md", "utf8");
const factor = Number(f32spec.match(/f32 rule factor (\d+)/)[1]);
const epsilon = 2 ** -23;
// Generate only the test adapter. The public declarations supply the dispatch.
function buildProbe() {
  const root = `${process.cwd()}/target/ada`, dir = `${root}/math-probe`;
  mkdirSync(`${dir}/obj`, {recursive: true});
  const api = readFileSync("ada/src/ricemath_uncertain-math.ads", "utf8");
  const dispatch = [...api.matchAll(/function (D_\w+) \(X : Real\)/g)]
    .map(([,name]) => `if Op = "${name.slice(2).toLowerCase()}" then return M.${name}(X); end if;`).join("\n");
  writeFileSync(`${dir}/math_probe.adb`, `with Ada.Text_IO; with Interfaces;
with Ricemath_Uncertain.Math;
--  Native floating-point replay cannot be proved in SPARK.
procedure Math_Probe with SPARK_Mode => Off is
   generic type Real is digits <>;
   procedure Run;
   procedure Run is
      package M is new Ricemath_Uncertain.Math (Real);
      package H renames M.H;
      package IO is new Ada.Text_IO.Float_IO (Real);
      function Read return Real is
         S : constant String := Ada.Text_IO.Get_Line;
      begin return (if S = "NaN" then H.NaN elsif S = "Inf" then H.Infinity
         elsif S = "-Inf" then -H.Infinity else Real'Value (S)); end Read;
      Op : constant String := Ada.Text_IO.Get_Line;
      X : constant Real := Read; Y : constant Real := Read;
      Wrap : constant String := Ada.Text_IO.Get_Line;
      Off : constant Real := Read; B : constant Real := X + 32.0;
      function Evaluate return M.Evaluation is
      begin
         ${dispatch}
         if Op = "log" then return M.D_Log (X, Y);
         elsif Op = "powf" then return M.D_Powf (X, Y);
         elsif Op = "powi" then return M.D_Powi (X, Interfaces.Integer_32 (Y));
         elsif Op = "pow" then return M.D_Pow (X, Y);
         elsif Op = "atan2" then return M.D_Atan2 (Y => X, X => Y);
         elsif Op = "hypot" then return M.D_Hypot (X, Y);
         elsif Op = "digamma" then return (M.Digamma (X), 0.0, 0.0);
         elsif Op = "box_muller" then
            declare V : constant M.Real_Pair := M.Box_Muller (X, Y);
            begin return (V.First, V.Second, 0.0); end;
         else raise Constraint_Error with Op; end if;
      end Evaluate;
      V : M.Evaluation := Evaluate;
   begin
      if Wrap = "add" then V.Nominal := V.Nominal + B; V.Left := V.Left + 1.0;
      elsif Wrap = "sub" then V.Nominal := V.Nominal - B; V.Left := V.Left - 1.0;
      elsif Wrap = "mul" then
         V.Left := V.Left * B + V.Nominal; V.Right := V.Right * B; V.Nominal := V.Nominal * B;
      elsif Wrap = "div" then
         V.Left := V.Left / B + V.Nominal * (-(1.0 / B) / B);
         V.Right := V.Right / B; V.Nominal := V.Nominal / B;
      end if;
      declare
         Values : constant array (1 .. 4) of Real := [V.Nominal, V.Left, V.Right,
            H.Hypot (V.Left * 0.25 + V.Right * Off, V.Right * 0.25)];
      begin
         for Value of Values loop
            IO.Put (Value, Fore => 1, Aft => 17, Exp => 3); Ada.Text_IO.Put (" ");
         end loop;
      end;
      Ada.Text_IO.New_Line;
   end Run;
   procedure Wide is new Run (Long_Float); procedure Narrow is new Run (Float);
begin
   while not Ada.Text_IO.End_Of_File loop
      if Ada.Text_IO.Get_Line = "32" then Narrow; else Wide; end if;
   end loop;
end Math_Probe;`);
  writeFileSync(`${dir}/probe.gpr`, `with "${process.cwd()}/ada/ricemath_uncertain.gpr";
project Probe is
   for Source_Dirs use ("."); for Object_Dir use "obj";
   for Exec_Dir use "${root}/bin"; for Main use ("math_probe.adb");
   package Compiler is
      for Default_Switches ("Ada") use ("-gnat2022", "-gnatwa", "-gnatwe", "-gnata", "-gnatVa", "-gnatVF", "-ffp-contract=off", "-O1");
   end Compiler;
end Probe;`);
  const build = spawnSync("nice", ["-n", "10", "gprbuild", "-P", `${dir}/probe.gpr`, "-j2"], {encoding: "utf8"});
  assert.equal(build.status, 0, build.stdout + build.stderr);
}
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
  buildProbe();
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
  harmonicChecks();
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
  for (const x of [-2,3]) add("powf",x,1,v=>assert.equal(v[1],1));
  for (const [x,negative] of [[0.5,true],[-0.5,true],[2.5,false],[-31.5,false],[-32.5,false]])
    add("gamma",x,0,v=>{ assert.ok(Number.isFinite(v[1])); if (Math.abs(x)<3) assert.equal(v[1]<0,negative); });
  for (const x of [-31,-32,-33,0]) add("gamma",x,0,v=>assert.ok(Number.isNaN(v[1])));
  for (const x of [16,1e6,1e15]) add("gamma",x,0,v=>assert.ok(v[1]>0));
  for (const x of [Number.MIN_VALUE,-Number.MIN_VALUE,2,-2])
    add("abs",x,0,v=>assert.equal(v[1],x>0?1:-1));
  // Subnormal probes retain their type; the narrow route has its own minima.
  const tiny = probe(points.slice(-4)); tiny.forEach((v,i)=>checks[checks.length-4+i](v));
  probe([{op:"abs",x:2**-149},{op:"abs",x:-(2**-149)}],"32").forEach((v,i)=>assert.equal(v[1],i===0?1:-1));
  const nearOne = probe([{op:"powf",x:0,y:1+Number.EPSILON},{op:"powf",x:0,y:1-Number.EPSILON/2}]);
  assert.equal(nearOne[0][1],0); assert.ok(Number.isNaN(nearOne[1][1]));
  points.splice(-4); checks.splice(-4);
  for (const precision of ["64","32"]) probe(points,precision).forEach((v,i)=>checks[i](v));
  const xs = [-31.75,-0.25,0.25,14.5,15,15.5,15.75,16,16.5,32.25,40.25,-31.5,-32.5,-32.25,-33.5,-40.5,0.5,-0.5];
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
      if (angle===7/12) { const opposite=probe([{op:"box_muller",x:u,y:1/12}])[0]; close(x,-opposite[0]); close(y,-opposite[1]); }
      if ([0.125,0.375,0.625,0.875].includes(angle)) {
        close(Math.abs(x),Math.abs(y));
        if (u<1) {assert.equal(Math.sign(x),angle<0.25||angle>0.75?1:-1); assert.equal(Math.sign(y),angle<0.5?1:-1);}
        else {assert.ok(x===0 && y===0);}
      }
      if (angle===1/12) { const r=u===Math.exp(-0.5)?1:u===Math.exp(-2)?2:Math.sqrt(-2*Math.log(u)); close(x,r*Math.sqrt(3)/2); close(y,r/2); }
    }
  }
}

// Independent harmonic limit, using fixed-point integer arithmetic and
// Richardson extrapolation, rather than the implementation's Bernoulli series.
function harmonicChecks() {
  const q = 1n << 180n;
  const fixed = x => {
    const data = new DataView(new ArrayBuffer(8)); data.setFloat64(0,x);
    const bits = data.getBigUint64(0), exp = Number((bits >> 52n) & 2047n)-1023;
    const mantissa = (bits & ((1n << 52n)-1n)) | (1n << 52n);
    return (bits >> 63n ? -mantissa : mantissa) * (1n << BigInt(180+exp-52));
  };
  const {rows} = readFixture("math_o.jsonl");
  const ln = rows.find(r=>r.function==="exp2" && Number(r.nominal)===1).derivatives[0];
  const [whole,fraction] = ln.split(".");
  const ln2 = BigInt(whole+fraction)*q/(10n**BigInt(fraction.length));
  const harmonic = x => {
    const start = x<0?6:5, table=[], limit=1<<(start+11), input=fixed(x);
    let sum=0n, next=1<<start;
    for (let k=0;k<limit;k++) {
      sum+=q*q/(input+BigInt(k)*q);
      if (k+1===next) {table.push(BigInt(table.length+start)*ln2-sum); next*=2;}
    }
    for (let order=1;order<12;order++) {
      const scale=1n<<BigInt(order);
      for (let i=0;i<12-order;i++) table[i]=(scale*table[i+1]-table[i])/(scale-1n);
    }
    assert.equal(Number(table[0])/Number(q),Number(table[1])/Number(q));
    return Number(table[0])/Number(q);
  };
  const points=[];
  for (const [file,prefix] of [["math.md","harmonic-probe"],["14-math.md","window-probe"]]) {
    for (const match of readFileSync(`docs/mutants/${file}`,"utf8").matchAll(new RegExp(`^${prefix}: (\\S+) (\\S+)$`,"gm")))
      points.push({op:"digamma",x:Number(match[1]),bound:Number(match[2])});
  }
  for (const x of [1.4971242353683623,1.5189858881683622,16.00535774230957]) points.push({op:"digamma",x,bound:0});
  for (const id of [2443,2465]) points.push({op:"digamma",x:cases[id].nominals[0],bound:0});
  assert.equal(points.length,14);
  probe(points).forEach((v,i)=>{
    const expected=harmonic(points[i].x);
    const data=new DataView(new ArrayBuffer(8)); data.setFloat64(0,expected);
    data.setBigUint64(0,data.getBigUint64(0)+1n);
    const ulp=Math.abs(data.getFloat64(0)-expected);
    assert.ok(Math.abs(v[0]-expected)<=points[i].bound*ulp,`harmonic ${points[i].x}: ${v[0]} != ${expected}`);
  });
  const gammaPoints=rows.filter(r=>r.function==="gamma" && !cases[r.id].composed);
  probe(gammaPoints.map(r=>({op:"digamma",x:cases[r.id].nominals[0]}))).forEach((v,i)=>{
    const r=gammaPoints[i]; close(v[0],Number(r.derivatives[0])/Number(r.nominal));
  });
}
