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
  if(spawnSync("gprbuild",["--version"]).status!==0){throw new Error("required tool gprbuild is not installed");}
  run("nice",["-n","10","gprbuild","-P","ada/tests/tests.gpr","-j2"]);
  const roundExpression=e=>e.constant!==undefined?{constant:Math.fround(e.constant)}:e.args?{...e,args:e.args.map(roundExpression)}:e;
  const jobs=[];
  const identity = n => Array.from({length:n},(_,i)=>Array.from({length:n},(_,j)=>Number(i===j)));
  for(const family of ["arith","math"]){
    const cases=JSON.parse(readFileSync(`tools/oracle/cases_${family}.json`,"utf8")).cases;
    for(const route of ["o","x"]){
      const {header,rows}=readFixture(`${family}_${route}.jsonl`);
      for(const row of rows){
        const c=cases[row.id];
        for(const bits of [64,32]) jobs.push({c,row,header,bits,route,family});
        jobs.push({c:{...c,nominals:c.nominals.map(Math.fround),expression:roundExpression(c.expression),covariance:c.covariance.map(r=>r.map(Math.fround))},row,header,bits:64,route,family,baseline:true});
        jobs.push({c:{...c,covariance:identity(c.nominals.length)},row,header,bits:64,route,family,gradient:true});
        jobs.push({c:{...c,covariance:identity(c.nominals.length)},row,header,bits:32,route,family,gradient:true});
        jobs.push({c:{...c,nominals:c.nominals.map(Math.fround),expression:roundExpression(c.expression),covariance:identity(c.nominals.length)},row,header,bits:64,route,family,gradient:true,baseline:true});
      }
    }
  }
  const v = input => ({input}), k = constant => ({constant}), op = (op,...args) => ({op,args});
  const [x,y,z] = [v(0),v(1),v(2)], one=k(1);
  const voidFraction = (x,rl,rg,slip) => op("div",one,op("add",one,op("mul",slip,op("mul",op("div",op("sub",one,x),x),op("div",rg,rl)))));
  const inverseMix = (a,b) => op("div",one,op("add",op("div",x,v(a)),op("div",op("sub",one,x),v(b))));
  const expressions={x_times_y:op("mul",x,y),x_over_y:op("div",x,y),x_times_x:op("mul",x,x),x_minus_x:op("sub",x,x),x_over_x:op("div",x,x),x_plus_y:op("add",x,y),x_times_y_times_z:op("mul",op("mul",x,y),z),exp_sin_x_times_y:op("mul",op("exp",op("sin",x)),y),log_of_1_plus_xy_squared:op("ln",op("add",one,op("powi",op("mul",x,y),k(2)))),x_times_c:op("mul",x,y),cos_x:op("cos",x),x_squared_plus_y:op("add",op("powi",x,k(2)),y),sqrt_p:op("sqrt",x),void_fraction_slip_p:voidFraction(y,z,v(3),x),homogeneous_void_fraction:voidFraction(x,y,z,one),homogeneous_density:inverseMix(2,1),mcadams_viscosity:inverseMix(4,3),void_fraction_with_slip:voidFraction(x,y,z,v(5)),lockhart_martinelli:op("mul",op("mul",op("powf",op("div",op("sub",one,x),x),k(0.9)),op("powf",op("div",z,y),k(0.5))),op("powf",op("div",v(3),v(4)),k(0.1)))};
  for(const c of readFixture("propagation.json").rows){
    for(const row of c.results){
      const source={nominals:c.inputs.map(i=>i.nominal),covariance:c.input_covariance,expression:expressions[row.name]};
      for(const bits of c.name==="scale_near_f64_limit"?[64]:[64,32])jobs.push({c:source,row,bits,family:"propagation",route:c.name});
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
    if(family==="propagation"){
      if(row.undefined){assert.ok(Number.isNaN(actual[1]),context);return;}
      const tol=number(row.tolerance[`rel_tol_f${bits}`]);
      for(const [j,key,scale] of [[0,"value","abs_scale"],[1,"std_dev","std_scale"]])assert.ok(Math.abs(actual[j]-number(row[key]))<=tol*number(row.tolerance[scale]),`${context}:${key}`);
      return;
    }
    if(jobs[i].baseline)return;
    const tol=header.tolerance_rel_by_function?.[c.function]??header.tolerance_rel;
    if(jobs[i].gradient){
      if(!c.undefined_derivative&&row.derivatives)row.derivatives.forEach((d,j)=>{
        if(route==="x"&&row.x_skip?.[`d${j}`])return;
        const expected=number(d);
        if(bits===32){
          const base=values[i+1].trim().split(/\s+/).map(number)[j+3];
          if(!Number.isFinite(base)||![...c.nominals,...c.covariance.flat(),number(row.nominal),number(row.std_dev),...row.derivatives.map(number)].every(v=>v===0||(Number.isFinite(Math.fround(v))&&Math.abs(Math.fround(v))>=2**-126)))return;
          assert.ok(Math.abs(actual[j+3]-expected)<=Math.abs(base-expected)+factor*2**-23*(expected===0?1:Math.abs(expected)),`${context}:derivative:${j}: ${actual[j+3]} expected ${expected}, baseline ${base}`);
        }else assert.ok(within(actual[j+3],expected,tol),`${context}:derivative:${j}`);
      });
      return;
    }
    if(bits===32){
      const inScope=v=>v===0||(Number.isFinite(Math.fround(v))&&Math.abs(Math.fround(v))>=2**-126);
      if(![...c.nominals,...c.covariance.flat(),number(row.nominal),...(c.undefined_derivative?[]:[number(row.std_dev),...(row.derivatives??[]).map(number)])].every(inScope))return;
      const base=values[i+1].trim().split(/\s+/).map(number);
      if(!c.undefined_derivative&&!base.slice(0,2).every(Number.isFinite))return;
    }
    if(c.undefined_derivative){assert.ok(Number.isNaN(actual[1]),context);return;}
    if(row.nominal===undefined)return;
    for(const [j,key] of ["nominal","std_dev"].entries()){
      if(route==="x"&&row.x_skip?.[key])continue;
      const expected=number(row[key]);
      const bound=bits===64?tol:factor*2**-23;
      const baseline=bits===32?values[i+1].trim().split(/\s+/).map(number)[j]:expected;
      const pass=bits===64?within(actual[j],expected,bound):Math.abs(actual[j]-expected)<=Math.abs(baseline-expected)+bound*(expected===0?1:Math.abs(expected));
      assert.ok(pass,`${context}:${key}: ${actual[j]} != ${expected}`);
    }
  });
  t.diagnostic(`${jobs.length} fixture evaluations`);
});
