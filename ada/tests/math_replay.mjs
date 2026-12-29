import assert from "node:assert/strict";
import { readFileSync, writeFileSync, copyFileSync, mkdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { readFixture, within } from "./scalar_replay.mjs";
const root = process.cwd(), dir = `${root}/target/ada/math-probe`;
const cases = JSON.parse(readFileSync("tools/oracle/cases_math.json", "utf8")).cases;
const number = v => ({nan: NaN, inf: Infinity, "-inf": -Infinity, "+inf": Infinity}[String(v).replace(/\*+$/, "").toLowerCase()] ?? Number(v));
const text = v => Number.isNaN(v) ? "NaN" : v === Infinity ? "Inf" : v === -Infinity ? "-Inf" : Object.is(v, -0) ? "-0.0" : String(v);
function run(command, args, options = {}) {
  const result = spawnSync(command, args, {encoding: "utf8", maxBuffer: 2 ** 24, ...options});
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}
function buildProbe() {
  mkdirSync(`${dir}/obj`, {recursive: true});
  const api = readFileSync("ada/src/ricemath_uncertain-math.ads", "utf8");
  const dispatch = [...api.matchAll(/function (D_\w+) \(([^)]+)\)/g)].map(([,name,args]) => {
    if (name === "D_Atan2") return 'if Op = "atan2" then return M.D_Atan2 (Y => X, X => Y); end if;';
    const rhs = args.includes("Integer_32") ? "Interfaces.Integer_32 (Y)" : "Y";
    return `if Op = "${name.slice(2).toLowerCase()}" then return M.${name}(X${/[,;]/.test(args) ? `, ${rhs}` : ""}); end if;`;
  }).join("\n");
  const reader = readFileSync("ada/tests/scalar_probe.adb", "utf8").match(/   function Read_Real return Long_Float is[\s\S]*?   end Read_Real;/)[0].replaceAll("Long_Float", "Real");
  writeFileSync(`${dir}/math_probe.adb`, `with Ada.Text_IO; with Interfaces; with Ricemath_Uncertain.Math;
-- Native floating-point replay cannot be proved in SPARK.
procedure Math_Probe with SPARK_Mode => Off is
  generic type Real is digits <>; procedure Replay;
  procedure Replay is
    package M is new Ricemath_Uncertain.Math (Real); package H renames M.H;
    package IO is new Ada.Text_IO.Float_IO (Real);
${reader}
    Op : constant String := Ada.Text_IO.Get_Line;
    X : constant Real := Read_Real; Y : constant Real := Read_Real;
    function Evaluate return M.Evaluation is
    begin
      ${dispatch}
      if Op = "digamma" then return (M.Digamma (X), 0.0, 0.0);
      elsif Op = "box_muller" then
        declare V : constant M.Real_Pair := M.Box_Muller (X, Y);
        begin return (V.First, V.Second, 0.0); end;
      else raise Constraint_Error with Op; end if;
    end Evaluate;
    V : constant M.Evaluation := Evaluate;
    Values : constant array (1 .. 3) of Real := [V.Nominal, V.Left, V.Right];
  begin
    for Value of Values loop IO.Put (Value, Fore => 1, Aft => 17, Exp => 3); Ada.Text_IO.Put (" "); end loop;
    Ada.Text_IO.New_Line;
  end Replay;
  procedure Wide is new Replay (Long_Float); procedure Narrow is new Replay (Float);
begin
  while not Ada.Text_IO.End_Of_File loop
    if Ada.Text_IO.Get_Line = "32" then Narrow; else Wide; end if;
  end loop;
end Math_Probe;`);
  writeFileSync(`${dir}/probe.gpr`, `with "${root}/ada/ricemath_uncertain.gpr";
project Probe is
  for Source_Dirs use ("."); for Object_Dir use "obj"; for Exec_Dir use "."; for Main use ("math_probe.adb");
  package Compiler is
    for Default_Switches ("Ada") use ("-gnat2022", "-gnatwa", "-gnatwe", "-gnata", "-gnatVa", "-gnatVF", "-ffp-contract=off", "-O1");
  end Compiler;
end Probe;`);
  run("nice", ["-n", "10", "gprbuild", "-P", `${dir}/probe.gpr`, "-j2"]);
}
function probe(points, precision = "64") {
  const input = points.flatMap(p => [precision, p.op, text(p.x), text(p.y ?? 0)]).join("\n") + "\n";
  const rows = run(`${dir}/math_probe`, [], {input}).trim().split("\n").map(line => line.trim().split(/\s+/).map(number));
  assert.equal(rows.length, points.length);
  const f = precision === "32" ? Math.fround : x => x;
  return rows.map(([v,l,r], i) => {
    const {wrap, x, off = 0} = points[i], b = f(x + 32);
    if (wrap === "add") { v = f(v+b); l = f(l+1); }
    if (wrap === "sub") { v = f(v-b); l = f(l-1); }
    if (wrap === "mul") { l = f(f(l*b)+v); r = f(r*b); v = f(v*b); }
    if (wrap === "div") { l = f(f(l/b)+f(v*f(f(-1/b)/b))); r = f(r/b); v = f(v/b); }
    return [v,l,r,f(Math.hypot(f(f(l*0.25)+f(r*off)),f(r*0.25)))];
  });
}
function rustTests() {
  const source = readFileSync("src/math.rs", "utf8"), start = source.indexOf("mod mutants_math {");
  assert.ok(start > 0, "Rust math test module exists");
  const tests = source.slice(start).replaceAll('include_str!("../', `include_str!("${root}/`);
  const names = [...source.matchAll(/pub\(crate\) fn (d_\w+)<T: Float>\(([^)]*)\)/g)];
  const wrappers = names.filter(([,name]) => tests.includes(`${name}(`)).map(([,name,args]) => {
    const binary = args.includes(","), tuple = ["d_atan2","d_pow","d_hypot"].includes(name);
    const generic = name === "d_tanh", type = generic ? "T" : "f64";
    return `fn ${name}${generic ? "<T: Scalar>" : ""}(x:${type}${binary ? `, y:${type}` : ""}) -> (${Array(tuple ? 3 : 2).fill(type).join(",")}) { let v=probe("${name.slice(2)}",x.wide(),${binary ? "y.wide()" : "0.0"},${type}::BITS); (${[0,1,...(tuple?[2]:[])].map(i=>`${type}::of(v[${i}])`).join(",")}) }`;
  }).join("\n");
  const manifest = readFileSync("Cargo.toml", "utf8"), libm = manifest.match(/^libm\s*=\s*\{[^\n]*version\s*=\s*"([^"]+)"/m)?.[1] ?? manifest.match(/^libm\s*=\s*"([^"]+)"/m)[1];
  writeFileSync(`${dir}/Cargo.toml`, `[package]\nname="ada-math-validation"\nversion="0.0.0"\nedition="2024"\n[workspace]\n[dependencies]\nlibm="${libm}"\nserde_json="1"\n[features]\nmc=[]\n[[test]]\nname="math"\npath="src.rs"\n`);
  writeFileSync(`${dir}/src.rs`, `use std::{io::Write,process::{Command,Stdio}};
trait Scalar: Copy { const BITS:u32; fn wide(self)->f64; fn of(x:f64)->Self; }
impl Scalar for f64 { const BITS:u32=64; fn wide(self)->f64{self} fn of(x:f64)->Self{x} }
impl Scalar for f32 { const BITS:u32=32; fn wide(self)->f64{f64::from(self)} fn of(x:f64)->Self{x as Self} }
fn probe(op:&str,x:f64,y:f64,bits:u32)->[f64;3] {
  let mut child=Command::new("${dir}/math_probe").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
  let spelling=|v:f64|if v==f64::INFINITY{"Inf".to_owned()}else if v==f64::NEG_INFINITY{"-Inf".to_owned()}else{v.to_string()};
  writeln!(child.stdin.take().unwrap(),"{bits}\\n{op}\\n{}\\n{}",spelling(x),spelling(y)).unwrap();
  let output=child.wait_with_output().unwrap(); assert!(output.status.success());
  let values:Vec<f64>=String::from_utf8(output.stdout).unwrap().split_whitespace().map(|s|s.trim_end_matches('*').parse().unwrap()).collect(); values.try_into().unwrap()
}
${wrappers}
fn digamma(x:f64)->f64{probe("digamma",x,0.0,64)[0]}
fn box_muller(x:f64,y:f64)->(f64,f64){let v=probe("box_muller",x,y,64);(v[0],v[1])}
use libm::sqrt; use std::f64::consts::PI;
const DIGAMMA_ROOT_HI:f64=1.461_632_144_968_362_2;
${tests}`);
  copyFileSync(`${root}/Cargo.lock`, `${dir}/Cargo.lock`);
  const results = run("nice", ["-n","10","cargo","test","--offline","--manifest-path",`${dir}/Cargo.toml`,"--features","mc","-j","2"], {env:{...process.env,CARGO_TARGET_DIR:`${root}/target/ada/rust-validation`}});
  assert.ok(results.includes(`${[...tests.matchAll(/#\[test\]/g)].length} passed; 0 failed`), results);
  const lockPackages = path => [...readFileSync(path, "utf8").matchAll(/^name = "([^"]+)"\nversion = "([^"]+)"/gm)].map(([, name, version]) => ({name, version}));
  const rootVersions = new Set(lockPackages(`${root}/Cargo.lock`).map(({name, version}) => `${name}@${version}`));
  for (const {name, version} of lockPackages(`${dir}/Cargo.lock`)) {
    if (name === "ada-math-validation") continue;
    assert.ok(rootVersions.has(`${name}@${version}`), `${name}@${version} is absent from root Cargo.lock`);
  }
}
test("Given math fixtures and Rust tests, when Ada evaluates both types, then results pass", t => {
  if (spawnSync("gprbuild", ["--version"]).status !== 0) throw new Error("required tool gprbuild is not installed");
  buildProbe();
  const points = cases.map(c => { const e = c.composed ? c.expression.args[0] : c.expression; return {op:c.function,x:c.nominals[0],y:e.args[1]?.constant??c.nominals[1],wrap:c.composed?c.expression.op:"none",off:c.covariance[0][1]/0.25}; });
  const wide = probe(points), rounded = points.map(p=>({...p,x:Math.fround(p.x),y:Math.fround(p.y)}));
  const base = probe(rounded), narrow = probe(rounded,"32"), factor = Number(readFileSync("docs/f32.md","utf8").match(/f32 rule factor (\d+)/)[1]);
  let count = 0;
  for (const route of ["o","x"]) {
    const {header,rows} = readFixture(`math_${route}.jsonl`);
    assert.equal(rows.length,cases.length);
    for (const row of rows) {
    const c = cases[row.id], tol = header.tolerance_rel_by_function?.[c.function]??header.tolerance_rel;
    const expected = [row.nominal,...(row.derivatives??[]),row.std_dev].map(number), actual = wide[row.id], context = `${route}:${row.id}:${c.function}`;
    assert.equal(row.function,c.function);
    if (c.undefined_derivative) { assert.ok(Number.isNaN(actual[3]),context); if(route==="o") assert.ok(within(actual[0],expected[0],tol),context); }
    else { assert.equal(row[`${route}_outcome`],"values",context); actual.forEach((v,i)=>{ if(route!=="x"||!row.x_skip?.[["nominal","d0","d1","std_dev"][i]]) assert.ok(within(v,expected[i],tol),`${context}:${i}`); }); }
    const normal = v => v===0 || (Number.isFinite(Math.fround(v)) && Math.abs(Math.fround(v))>=2**-126);
    if(route!=="o" || ![...c.nominals,...c.covariance.flat(),expected[0],...(c.undefined_derivative?[]:expected.slice(1))].every(normal) || (!c.undefined_derivative&&!base[row.id].every(Number.isFinite))) continue;
    count++;
    if(c.undefined_derivative) assert.ok(Number.isNaN(narrow[row.id][3]),context);
    else narrow[row.id].forEach((v,i)=>assert.ok(Number.isFinite(v) && Math.abs(v-expected[i]) <= Math.abs(base[row.id][i]-expected[i])+factor*2**-23*(expected[i]===0?1:Math.abs(expected[i])),`${context}:f32:${i}`));
  }
  }
  assert.ok(count>2300); t.diagnostic(`2494 rows per route in f64; ${count} in f32 scope`);
  rustTests();
});
