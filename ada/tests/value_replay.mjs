import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import test from "node:test";
import {readFixture, within} from "./scalar_replay.mjs";
const number = v => ({nan:NaN, inf:Infinity, "-inf":-Infinity}[String(v).toLowerCase()] ?? Number(v));
const text = v => Number.isNaN(number(v)) ? "NaN" : number(v) === Infinity ? "Inf" : number(v) === -Infinity ? "-Inf" : String(v);
const postfix = e => e.input !== undefined ? ["input",e.input] : e.constant !== undefined ? ["constant",text(e.constant)] : [...e.args.flatMap(postfix), e.op === "neg" ? "negate" : e.op === "abs" ? "absolute" : e.op];
function run(cmd,args,opts={}) {
  const r=spawnSync(cmd,args,{encoding:"utf8",maxBuffer:2**25,...opts});
  assert.equal(r.status,0,r.stdout+r.stderr); return r.stdout;
}
test("Given arithmetic and math oracle rows, when Ada propagates both real types, then values and deviations pass", t => {
  if(spawnSync("gprbuild",["--version"]).status!==0){t.skip("Ada compiler unavailable");return;}
  run("nice",["-n","10","gprbuild","-P","ada/tests/tests.gpr","-j2"]);
  const jobs=[];
  for(const family of ["arith","math"]){
    const cases=JSON.parse(readFileSync(`tools/oracle/cases_${family}.json`,"utf8")).cases;
    for(const route of ["o","x"]){
      const {header,rows}=readFixture(`${family}_${route}.jsonl`);
      for(const row of rows){
        const c=cases[row.id];
        for(const bits of [64,32]) jobs.push({c,row,header,bits,route,family});
      }
    }
  }
  const input=jobs.flatMap(({c,bits})=>[bits,c.nominals.length,...c.nominals.map(text),...c.covariance.flat().map(text),...postfix(c.expression),"end"]).join("\n")+"\n";
  const values=run("target/ada/bin/value_probe",[],{input}).trim().split("\n");
  assert.equal(values.length,jobs.length);
  const factor=Number(readFileSync("docs/f32.md","utf8").match(/f32 rule factor (\d+)/)[1]);
  jobs.forEach(({c,row,header,bits,route,family},i)=>{
    const actual=values[i].trim().split(/\s+/).map(v=>number(v.replace(/\*+$/,"")));
    const context=`${family}:${route}:${row.id}:f${bits}`;
    assert.ok(actual.length>=3,`${context}: ${values[i]}`);
    const tol=header.tolerance_rel_by_function?.[c.function]??header.tolerance_rel;
    if(bits===32){
      const inScope=v=>v===0||(Number.isFinite(Math.fround(v))&&Math.abs(Math.fround(v))>=2**-126);
      if(![...c.nominals,...c.covariance.flat(),number(row.nominal),number(row.std_dev)].every(inScope))return;
    }
    if(c.undefined_derivative){assert.ok(Number.isNaN(actual[1]),context);return;}
    if(row.nominal===undefined)return;
    for(const [j,key] of ["nominal","std_dev"].entries()){
      if(route==="x"&&row.x_skip?.[key])continue;
      const expected=number(row[key]);
      const bound=bits===64?tol:factor*2**-23;
      assert.ok(within(actual[j],expected,bound),`${context}:${key}: ${actual[j]} != ${expected}`);
    }
  });
  t.diagnostic(`${jobs.length} fixture evaluations`);
});
