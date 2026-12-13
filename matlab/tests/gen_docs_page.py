"""Write docs/matlab.md. Example output comes from running each example in Octave."""
import re
import subprocess
import sys

sys.path.insert(0, "tools")
import check_pages as cp

BASE = cp.BASE
T = open("docs/pages/functions.md").read()
truth = {}
for part in re.split(r"^(?=### )", T, flags=re.M):
    if part.startswith("### "):
        key = cp.norm(part.splitlines()[0][4:])
        g = lambda label: (re.search(r"^\*\*" + label + r":\*\*[ \t]*(.+(?:\n(?!\n).+)*)", part, re.M) or [None, None])[1]
        truth[key] = {"plain": g("In plain words"), "method": g("Method"), "fails": g("It fails when")}
intro = T.split("## In plain words\n", 1)[1].split("\n## Words to know")[0].strip()

U = "ricemath.uncertain."
H = "handle array (class double)"
D = "double array"


def P(v):
    return f"fprintf('%.12g +- %.12g\\n', {U}nominal({v}), {U}std_dev({v}));"


def unary(name, v, unit="same unit as the value", out_unit="same unit as the function result"):
    code = f"x = {U}new({v}, 0.1);\ny = {U}{name}(x);\n{P('y')}\n{U}free([x, y]);"
    return dict(call=f"y = {U}{name}(x)", inputs=[("x", H, unit, "the uncertain value", "a live handle")],
                result=f"{H}: a new handle for the result, with the shape of `x`. Unit: {out_unit}. Free it with `{U}free`.", code=code)


def binary(name, av, bv, extra="", unit="same unit for both"):
    code = (f"a = {U}new({av[0]}, {av[1]});\nb = {U}new({bv[0]}, {bv[1]});\nc = {U}{name}(a, b);\n{P('c')}\n"
            f"{U}free([a, b, c]);")
    return dict(call=f"c = {U}{name}(a, b)",
                inputs=[("a", H, unit, "first uncertain value", "a live handle"), ("b", H, unit, "second uncertain value", "a live handle" + extra)],
                result=f"{H}: a new handle for the result. `a` and `b` broadcast to one shape. Free it with `{U}free`.", code=code)


spec = {}
RAD = "radians"
for n, v in [("exp", 1), ("exp2", 1), ("exp_m1", 1), ("ln", 2), ("ln_1p", 1), ("log10", 100), ("log2", 8), ("sqrt", 10),
             ("cbrt", 27), ("sinh", 1), ("cosh", 1), ("tanh", 1), ("asinh", 1), ("acosh", 2), ("atanh", 0.5),
             ("atan", 1), ("erf", 0.5), ("erfc", 0.5), ("gamma", 5), ("abs", -3)]:
    spec[n] = unary(n, v)
for n, v in [("sin", 0.5), ("cos", 0.5), ("tan", 0.5)]:
    spec[n] = unary(n, v, unit=RAD, out_unit="no unit" if n != "tan" else "no unit")
for n, v in [("asin", 0.5), ("acos", 0.5)]:
    spec[n] = unary(n, v, unit="no unit", out_unit=RAD)
spec["atan"] = unary("atan", 1, unit="no unit", out_unit=RAD)
spec["neg"] = unary("neg", 5)
spec["clone"] = dict(
    call=f"y = {U}clone(x)", inputs=[("x", H, "any", "the uncertain value", "a live handle")],
    result=f"{H}: a new handle with the same value and the same input identities as `x`. Free it with `{U}free`.",
    code=f"x = {U}new(3, 0.1);\ny = {U}clone(x);\nz = {U}sub(x, y);\n{P('z')}\n{U}free([x, y, z]);")
spec["add"] = binary("add", (10, 0.3), (4, 0.4))
spec["sub"] = binary("sub", (10, 0.3), (4, 0.4))
spec["mul"] = binary("mul", (10, 0.3), (4, 0.4))
spec["div"] = binary("div", (10, 0.3), (4, 0.4), extra="; a zero `b` gives infinity or NaN, with no error")
spec["pow"] = binary("pow", (2, 0.1), (3, 0.05), unit="no unit for `b`")
spec["atan2"] = binary("atan2", (1, 0.1), (2, 0.1))
spec["hypot"] = binary("hypot", (3, 0.1), (4, 0.1))
spec["pow"]["inputs"][0] = ("a", H, "any", "the base", "a live handle")
spec["pow"]["inputs"][1] = ("b", H, "no unit", "the exponent", "a live handle")
spec["atan2"]["inputs"][0] = ("a", H, "any, same as `b`", "the y coordinate", "a live handle")
spec["atan2"]["inputs"][1] = ("b", H, "any, same as `a`", "the x coordinate", "a live handle")
spec["atan2"]["result"] = f"{H}: a new handle for the angle. Unit: radians. Free it with `{U}free`."
spec["hypot"]["inputs"][0] = ("a", H, "any, same as `b`", "the first side", "a live handle")
spec["hypot"]["inputs"][1] = ("b", H, "any, same as `a`", "the second side", "a live handle")
spec["new"] = dict(
    call=f"x = {U}new(nominal, std_dev)",
    inputs=[("nominal", "real double array", "any", "the best guess", "any real number"),
            ("std_dev", "real double array", "same as `nominal`", "the uncertainty (standard deviation)", "zero or more, not NaN")],
    result=f"{H}: a new handle with the broadcast shape of the inputs. Each handle is independent of all others. Free it with `{U}free`.",
    code=f"x = {U}new(10, 0.3);\n{P('x')}\n{U}free(x);")
spec["exact"] = dict(
    call=f"x = {U}exact(value)", inputs=[("value", "real double array", "any", "the number", "any double, also infinity and NaN")],
    result=f"{H}: a new handle with uncertainty zero. Free it with `{U}free`.",
    code=f"x = {U}exact(2.5);\n{P('x')}\n{U}free(x);")
for n, w in [("nominal", "best guess"), ("std_dev", "uncertainty (standard deviation)"), ("variance", "variance")]:
    spec[n] = dict(call=f"r = {U}{n}(x)", inputs=[("x", H, "any", "the uncertain value", "a live handle")],
                   result=f"{D} with the shape of `x`: the {w}, in the unit of the value" + (" squared" if n == "variance" else "") + ".",
                   code=f"x = {U}new(10, 0.3);\nfprintf('%.12g\\n', {U}{n}(x));\n{U}free(x);")
spec["derivative"] = dict(
    call=f"r = {U}derivative(value, input)",
    inputs=[("value", H, "any", "the uncertain result", "a live handle"),
            ("input", H, "any", "the input to differentiate by", "a live handle that came from `new`, with one input identity")],
    result=f"{D}: the slope of `value` for `input`, in the unit of `value` per unit of `input`.",
    code=f"a = {U}new(10, 0.3);\nb = {U}new(4, 0.4);\nc = {U}mul(a, b);\nfprintf('%.12g\\n', {U}derivative(c, a));\n{U}free([a, b, c]);",
    plain="Tells you how fast a result changes when one of its inputs changes. Use it to find which input adds most to the uncertainty.",
    method="It reads the first-order derivative that the value stores for that input.",
    errors=[("ricemath:uncertain:not_an_input", "`input` does not hold exactly one independent input (status 10).", "Pass a handle that `new` made.")],
    fails="")
spec["covariance"] = dict(
    call=f"r = {U}covariance(a, b)", inputs=[("a", H, "any", "first value", "a live handle"), ("b", H, "any", "second value", "a live handle")],
    result=f"{D}: the covariance, in the unit of `a` times the unit of `b`.",
    code=f"a = {U}new(1, 0.1);\nb = {U}add(a, {U}new(2, 0.2));\nfprintf('%.12g\\n', {U}covariance(a, b));\n{U}free(a);\n{U}free(b);")
spec["correlation"] = dict(
    call=f"r = {U}correlation(a, b)", inputs=[("a", H, "any", "first value", "a live handle"), ("b", H, "any", "second value", "a live handle")],
    result=f"{D}: the correlation, with no unit, from -1 to 1.",
    code=f"a = {U}new(1, 0.1);\nb = {U}add(a, {U}new(2, 0.2));\nfprintf('%.12g\\n', {U}correlation(a, b));\n{U}free(a);\n{U}free(b);")
spec["covariance_matrix"] = dict(
    call=f"r = {U}covariance_matrix(values)", inputs=[("values", H + ", a vector of n handles", "any", "the values", "live handles")],
    result=f"{D}: a column of n*n covariance entries in row-major order. It is not a square matrix. Use `reshape(r, n, n)'` to make one.",
    code=f"v = {U}correlated_values([1 2], [0.04 0.01 0.01 0.09]);\nfprintf('%.12g\\n', {U}covariance_matrix(v));\n{U}free(v);")
spec["correlated_values"] = dict(
    call=f"v = {U}correlated_values(nominals, cov)",
    inputs=[("nominals", "real double vector, n items", "any", "the best guesses", "finite or not, n is 1 or more"),
            ("cov", "real double vector, n*n items", "unit of each nominal times the other", "the covariance table, row by row", "symmetric, finite, positive semidefinite")],
    result=f"{H}: a column of n new handles that move together as `cov` says. Free them with `{U}free`.",
    code=f"v = {U}correlated_values([1 2], [0.04 0.01 0.01 0.09]);\nfprintf('%.12g\\n', {U}correlation(v(1), v(2)));\n{U}free(v);")
spec["powf"] = dict(
    call=f"y = {U}powf(x, exponent)",
    inputs=[("x", H, "any", "the base", "a live handle"), ("exponent", "real double array", "no unit", "the exponent, a number without uncertainty", "any real number")],
    result=f"{H}: a new handle. Free it with `{U}free`.",
    code=f"x = {U}new(4, 0.2);\ny = {U}powf(x, 0.5);\n{P('y')}\n{U}free([x, y]);")
spec["powi"] = dict(
    call=f"y = {U}powi(x, exponent)",
    inputs=[("x", H, "any", "the base", "a live handle"), ("exponent", "real double array", "no unit", "the exponent, a whole number", "a whole number in the int32 range")],
    result=f"{H}: a new handle. Free it with `{U}free`.",
    code=f"x = {U}new(3, 0.1);\ny = {U}powi(x, 2);\n{P('y')}\n{U}free([x, y]);")
spec["log"] = dict(
    call=f"y = {U}log(x, base)",
    inputs=[("x", H, "any", "the value", "a live handle"), ("base", "real double array", "no unit", "the base of the logarithm", "greater than zero and not 1")],
    result=f"{H}: a new handle. Free it with `{U}free`.",
    code=f"x = {U}new(8, 0.1);\ny = {U}log(x, 2);\n{P('y')}\n{U}free([x, y]);")
spec["monte_carlo"] = dict(
    call=f"r = {U}monte_carlo(inputs, f, samples, seed)",
    inputs=[("inputs", H + ", a vector", "any", "the uncertain inputs", "live handles"),
            ("f", "function handle", "any", "your function: it takes a column of sampled values and returns one real scalar", "must return a real scalar"),
            ("samples", "real double", "no unit", "the number of random draws", "a whole number, zero or more"),
            ("seed", "real double or scalar uint64", "no unit", "the seed of the built-in generator", "a whole number, zero or more")],
    result=f"{D}: a column [mean; std_dev; low; high; samples]. The `low` and `high` entries are the 2.5% and 97.5% quantiles. The first four have the unit of the result of `f`.",
    code=(f"a = {U}new(10, 0.3);\nb = {U}new(4, 0.4);\nr = {U}monte_carlo([a, b], @(x) x(1) * x(2), 1000, 42);\n"
          f"fprintf('samples: %d\\n', r(5));\nfprintf('mean is near 40: %d\\n', abs(r(1) - 40) < 1);\n{U}free([a, b]);"))
spec["status_name"] = dict(
    call=f"s = {U}status_name(status)", inputs=[("status", "real double", "no unit", "a status code", "a whole number")],
    result="character vector: the name of the status, or `unknown`.",
    code=f"fprintf('%s\\n', {U}status_name(1));",
    plain="Gives the name of a status code. Use it to read a status number as text.",
    method="It looks up the code in a fixed table.")
spec["free"] = dict(
    call=f"{U}free(x)", inputs=[("x", H, "any", "the handles to release", "live handles")],
    result="empty array. The handles are no longer valid.",
    code=(f"x = {U}new(1, 0.1);\n{U}free(x);\ntry\n    {U}nominal(x);\ncatch err\n    fprintf('%s\\n', err.identifier);\nend"),
    plain="Releases uncertain values that you no longer need. Call it once for each handle that you own.",
    method="It removes each handle from the table of the gateway.")
spec["version"] = dict(
    call=f"v = {U}version()", inputs=[], result="character vector: the version text of the C library.",
    code=f"v = {U}version();\nfprintf('%d\\n', ischar(v) && ~isempty(v));",
    plain="Gives the version of the library. Use it in a bug report.",
    method="It returns the version text of the C library.")

own = {
    "neg": ("Changes the sign of a value. The uncertainty stays the same.", "It changes the sign of the value and of each derivative."),
    "clone": ("Makes a copy of a value that keeps its links to the inputs. Use it when you want two handles for one value.", "It copies the value and its derivatives, and keeps the input identities."),
    "add": ("Adds two values and combines their uncertainties.", "It adds the values and adds the derivatives."),
    "sub": ("Subtracts one value from another and combines their uncertainties.", "It subtracts the values and subtracts the derivatives."),
    "mul": ("Multiplies two values and combines their uncertainties.", "It uses the product rule: each derivative is the other value times the slope."),
    "div": ("Divides one value by another and combines their uncertainties.", "It uses the quotient rule for the derivatives."),
}

functions = cp.root_functions(open("src/lib.rs").read())
not_here = [f for f in functions if f.endswith("_batch") or f == "batch_kernel"]
order = ["new", "exact", "free", "clone", "nominal", "std_dev", "variance", "derivative", "neg", "add", "sub", "mul", "div",
         "powi", "powf", "pow", "log", "atan2", "hypot", "abs", "exp", "exp2", "exp_m1", "ln", "ln_1p", "log10", "log2", "sqrt",
         "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "erf", "erfc",
         "gamma", "covariance", "correlation", "covariance_matrix", "correlated_values", "monte_carlo", "status_name", "version"]
assert set(order) == set(spec) | set(own) and len(order) == len(set(order)), set(order) ^ (set(spec) | set(own))
for f in functions:
    assert f in order or f in not_here, f

IDARG = ("ricemath:uncertain:invalid_argument", "A wrong argument count or type, or a handle that is not live.", "Check the arguments and free each handle only once.")
STATUS = {
    "new": [("ricemath:uncertain:invalid_std_dev", "`std_dev` is negative or NaN.", "Pass a `std_dev` of zero or more."),
            ("ricemath:uncertain:var_id_exhausted", "All input identities are used.", "Start a new MATLAB or Octave session.")],
    "correlated_values": [
        ("ricemath:uncertain:dimension_mismatch", "`cov` does not have n*n items.", "Give n*n entries."),
        ("ricemath:uncertain:non_finite_covariance", "An entry of `cov` is not finite.", "Replace the entry with a finite number."),
        ("ricemath:uncertain:not_symmetric", "`cov` is not symmetric.", "Make entry (i, j) equal to entry (j, i)."),
        ("ricemath:uncertain:not_positive_semidefinite", "`cov` is not positive semidefinite.", "Give a valid covariance table.")],
}


def run_octave(code):
    prog = "addpath('matlab/src', 'matlab/generated', 'target/matlab');\n" + code
    r = subprocess.run(["octave", "--no-gui", "-q", "--eval", "eval(sprintf('%s', evalc(" + repr_m(prog) + ")))"],
                       capture_output=True, text=True)
    return r


def repr_m(s):
    return "'" + s.replace("'", "''").replace("\n", "'\"\\n\"'") .replace("'\"\\n\"'", "', char(10), '") + "'"


def example_output(code):
    path = "target/ex_run.m"
    open(path, "w").write("addpath('matlab/src', 'matlab/generated', 'target/matlab');\n" + code + "\n")
    r = subprocess.run(["octave", "--no-gui", "-q", path], capture_output=True, text=True)
    if r.returncode:
        raise SystemExit("octave failed:\n" + code + "\n" + r.stderr)
    return r.stdout.strip()


def cell(s):
    return s.replace("|", "\\|")


out = []
w = out.append
w(f"# ricemath-uncertain, for MATLAB and Octave\n\n{cp.LANGUAGES}\n\n{intro}\n")
w("""## Install

The MATLAB and Octave functions are in this repository. They are not in a package registry: there is no File Exchange upload and no Octave package index entry. You build them from a checkout.

- **Needs:** a Rust toolchain, a C compiler, and Octave (with `mkoctfile`) or MATLAB (with a C compiler that `mex` can use).
- **Tested:** the repository checks build and test the functions with Octave 11.1.0 on Linux. MATLAB is not part of the checks, so MATLAB use is not tested here. Other platforms are not tested.

### Build with Octave

From the repository root, build the C library and the MEX file (a MEX file is a compiled function that MATLAB or Octave can call):

```sh
cargo build --release -p ricemath-uncertain-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \\
  target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm \\
  -o target/matlab/ricemath_uncertain_mex.mex
```

Then, in Octave, add the folders to the path. This is the import line:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package instead, run `addpath('matlab/pkg')`, then `tarball = build_pkg(tempname(), 'target/matlab/ricemath_uncertain_mex.mex')` and `pkg install -local <tarball>` followed by `pkg load ricemath-uncertain`. `build_pkg` writes the staging folder and the file `ricemath-uncertain-<version>.tar.gz` under its first argument and never writes into the repository.

### Build with MATLAB

Build the C library as above, then run in MATLAB:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_uncertain_capi.a -output ricemath_uncertain_mex
addpath('matlab/src', 'matlab/generated');
```

After the build, call each function by its full name, `ricemath.uncertain.<name>`. In MATLAB you may also write `import ricemath.uncertain.*`. Octave has no `import`, so use the full name there.

### What differs between MATLAB and Octave

- **Build command:** MATLAB uses `mex`. Octave uses `mkoctfile --mex`.
- **Install:** Octave can install a package with `pkg`. MATLAB uses `addpath`.
- **Tests:** the repository checks run only in Octave. MATLAB code analysis (`checkcode`) is a manual step.
- **Import:** only MATLAB has `import`.
""")
w(f"""## Quick start

A program that gets a result. Make two measured values, add them, and print the best guess and the uncertainty:
""")
q1 = (f"a = {U}new(10, 0.3);\nb = {U}new(4, 0.4);\ntotal = {U}add(a, b);\n"
      f"fprintf('%.12g +- %.12g\\n', {U}nominal(total), {U}std_dev(total));\n{U}free([a, b, total]);")
q2 = (f"try\n    {U}new(1, -1);\ncatch err\n    fprintf('%s\\n', err.identifier);\nend\n"
      f"[~, err] = {U}new(1, -1);\nfprintf('%d %s\\n', err.status, err.kind_name);")
w("```matlab\n" + q1 + "\n```\n\n```text\n" + example_output(q1) + "\n```\n")
w("A program that shows an error. A negative uncertainty is not valid. The first form throws an error that `try` and `catch` can catch. The second form returns an error struct:\n")
w("```matlab\n" + q2 + "\n```\n\n```text\n" + example_output(q2) + "\n```\n")

w("## Functions\n")
w("Every function is called as `ricemath.uncertain.<name>`. Operations broadcast their array arguments. This table is the index. Each name links to its section.\n")
w("| Function | Call |\n|---|---|")
for n in order:
    call = spec[n]["call"]
    w(f"| [`{n}`](#{n}) | `{call}` |")
w("")
w("Not in this language: " + ", ".join(not_here) + " (they work on fixed-size values of Rust, which this binding does not have).\n")

for n in order:
    s = spec[n]
    t = truth.get(cp.norm(n))
    plain = t["plain"] if t else (s.get("plain") or own[n][0])
    method = (t["method"] if t else None) or s.get("method") or own[n][1]
    w(f"### `{n}`\n")
    w(f"- **In plain words:** {plain}" if False else f"**In plain words:** {plain}\n")
    w(f"- **Call:** `{s['call']}`")
    if s["inputs"]:
        w("- **Inputs:**\n\n  | Name | Type | Unit | Meaning | Limits |\n  |---|---|---|---|---|")
        for row in s["inputs"]:
            w("  | " + " | ".join(cell(c) for c in row) + " |")
        w("")
    else:
        w("- **Inputs:** none.")
    w(f"- **Result:** {s['result']}")
    errs = list(s.get("errors", [])) or []
    errs = STATUS.get(n, []) + errs
    note = ""
    if t and t["fails"] and n not in ("new", "correlated_values"):
        note = " No error is raised for this case: " + t["fails"]
    w("- **Errors:**\n")
    for e in errs:
        w(f"  - `{e[0]}`: {e[1]} Correct it: {e[2]}")
    w(f"  - `ricemath:uncertain:invalid_argument`: a wrong argument count or type, or a handle that is not live. Check the arguments.")
    w(f"  - Catch an error with `try ... catch err`, and read `err.identifier`. Or call with two outputs: `[r, err] = ...` gives `err.status`, `err.kind_name` and `err.message`.")
    if note:
        w(f"  -{note}")
    w("")
    w("- **Example:**\n")
    w("```matlab\n" + s["code"] + "\n```\n")
    w("```text\n" + example_output(s["code"]) + "\n```\n")
    w(f"- **Method:** {method}\n")

w("""## Errors

Each function has two output forms.

- **One output:** a status from the C library throws an error. Its identifier is `ricemath:uncertain:<status name>`, with the spaces of the name written as `_`. Example: `ricemath:uncertain:invalid_std_dev`.
- **Two outputs:** `[result, err] = ...` returns `result = []` and a struct `err` with the fields `status`, `kind_name` and `message`. `err` is `[]` on success.
- **Wrong arguments:** a wrong argument count or type always throws `ricemath:uncertain:invalid_argument`. A handle that is not live does the same.
- **Callback errors:** an error that your function throws inside `monte_carlo` keeps its own identifier.

| Status | Identifier | Cause |
|---|---|---|
| 1 | `ricemath:uncertain:invalid_std_dev` | A negative or NaN uncertainty. |
| 2 | `ricemath:uncertain:dimension_mismatch` | An input has the wrong size. |
| 3 | `ricemath:uncertain:non_finite_covariance` | A covariance entry is not finite. |
| 4 | `ricemath:uncertain:not_symmetric` | The covariance table is not symmetric. |
| 5 | `ricemath:uncertain:null_pointer` | An internal pointer was null. |
| 6 | `ricemath:uncertain:panic` | The library stopped on an internal fault. |
| 7 | `ricemath:uncertain:unknown_error` | An error of an unknown kind. |
| 8 | `ricemath:uncertain:not_positive_semidefinite` | The covariance table is not positive semidefinite. |
| 9 | `ricemath:uncertain:var_id_exhausted` | All input identities are used. |
| 10 | `ricemath:uncertain:not_an_input` | `derivative` got a value that is not one input. |

A domain problem, such as `sqrt` of a negative number, is not an error. The result is NaN or infinite.

## Number types

- **Values and handles:** real `double` arrays. A value is an opaque handle ID (a number that stands for a value kept inside the library). Free it with `ricemath.uncertain.free`.
- **Results that are numbers:** `nominal`, `std_dev`, `variance`, `derivative`, `covariance` and `correlation` return `double` arrays.
- **Shapes:** operations broadcast their array arguments. A handle result has the broadcast argument shape. `clone` keeps the input identities.
- **Whole numbers:** `powi` needs an exponent that is a whole number in the int32 range. `samples` of `monte_carlo` is a non-negative whole number. `seed` is also this, or a scalar `uint64`.
- **Single precision:** there is none. The functions use `double` only. Complex numbers are not accepted.

## Accuracy

The library was compared with two other calculations: the Python package `uncertainties` (version 3.2.4), and an independent calculation of the derivatives with mpmath at 50 digits. Each had 2,048 arithmetic cases and 2,494 math cases. The table gives the largest relative error. The error is the largest one over the best guesses, the uncertainties and the derivatives. It is an absolute error when the reference is zero.

| Cases | Largest error against `uncertainties` | Largest error against mpmath |
|---|---|---|
| Arithmetic | `2.12e-15` | `3.16e-15` |
| Math | `9.53e-11` | `9.42e-14` |

These are results for the test cases. They are not bounds for each input. The MATLAB and Octave functions add no rounding: they return the `double` values of the C library. A test replays every case of the Rust core through the functions and compares the bits.

## Release notes

Newest first. These are the changes that a MATLAB or Octave user can see. The full list is in the [CHANGELOG]("""
  + BASE + """CHANGELOG.md).

- **Unreleased:** the functions `ricemath.uncertain.*` call the C library through one MEX gateway. `covariance_matrix` and `monte_carlo` are new. SIMD kernels need the opt-in feature `simd` in the Rust build.
- **0.1.1 (2026-12-08):** the Rust crate `ricemath-uncertain` is on crates.io. The functions of this page are not in a registry.
- **0.1.0 (2026-12-08):** first release of the Rust crate. It holds the uncertain values, the math functions, the covariance functions and the Monte Carlo check.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

""")
# technical notes
old = __import__("subprocess").run(["git", "show", "HEAD:docs/matlab.md"], capture_output=True, text=True).stdout
def part(h, nxt):
    return old.split(h + "\n", 1)[1].split("\n## " + nxt, 1)[0].strip() if nxt else old.split(h + "\n", 1)[1].strip()
api = part("## API", "Bits")
bits = part("## Bits", "Lint and tests")
lint = part("## Lint and tests", "Example")
script = old.split("## Example\n", 1)[1].strip()
script = script.replace("The script `matlab/examples/example.m`:", "The script `matlab/examples/example.m`:")
tech = ("\n## Technical notes\n\nThis part is for maintainers.\n\n### Build checks\n\n" + lint + "\n\n### Bits\n\n" + bits
        + "\n\n### C exports and argument notes\n\n" + api.replace("\n## ", "\n### ") + "\n\n### The example script\n\n" + script + "\n")
open("docs/matlab.md", "w").write("".join(
    [x if x.endswith("\n") else x + "\n" for x in []]) + "\n".join(out).rstrip("\n").replace("\n\n\n", "\n\n") + "\n" + tech + "\n" + cp.FOOTER + "\n")
