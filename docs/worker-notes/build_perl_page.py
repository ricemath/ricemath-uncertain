import sys, subprocess, re
sys.path.insert(0, 'tools')
import check_pages as c
FN = open('docs/pages/functions.md').read()
plain = c.sections(FN)
desc = FN.split('## In plain words\n\n')[1].split('\n## Words')[0].strip()
U = "use Math::RiceMath::Uncertain qw(%s);\n"


def prog(imports, body):
    return "use strict;\nuse warnings;\n" + U % imports + "\n" + body.strip() + "\n"


def run(code):
    r = subprocess.run(['perl', '-Iperl/lib', '-e', code], capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    return r.stdout


secs = []


def add(h, key, call, inputs, result, errors, imports, body, method):
    secs.append((h, key, call, inputs, result, errors, prog(imports, body), method))


T = "| Name | Type | Unit | Meaning | Limits |\n| --- | --- | --- | --- | --- |\n"
NONE_IN = "None. Call the method on a value.\n"
add('Uncertain::new', 'new', '`Uncertain()->new($nominal, $std_dev)`',
    T + "| `nominal` | number | any | the best guess | any number |\n| `std_dev` | number | same as `nominal` | the uncertainty | zero or more, not NaN |\n",
    "An `Uncertain` object. It is independent of all other values.",
    "- `InvalidStdDev`: `std_dev` is negative or NaN. Give a `std_dev` of zero or more.\n- `VarIdExhausted`: all input identities are used. Start a new process.",
    'Uncertain', 'my $x = Uncertain()->new( 4.00, 0.02 );\nprintf "%.2f +- %.2f\\n", $x->nominal(), $x->std_dev();',
    "It stores the value and gives it a new identity with derivative 1.")
add('Uncertain::exact', 'exact', '`Uncertain()->exact($value)`',
    T + "| `value` | number | any | the exact number | any number, also infinity and NaN |\n",
    "An `Uncertain` object with uncertainty zero.", "None. This function does not fail.",
    'Uncertain', 'my $k = Uncertain()->exact(2.54);\nprintf "%.2f +- %.2f\\n", $k->nominal(), $k->std_dev();',
    "It stores the value with no input identity.")
for n, unit, what, meth, ex in (
        ('nominal', 'the unit of the value', 'The best guess.', 'It returns the stored value.', '$x->nominal()'),
        ('std_dev', 'the unit of the value', 'The standard deviation. It is zero or more, or NaN if an input was NaN.',
         'It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.', '$x->std_dev()'),
        ('variance', 'the square of the unit of the value', 'The variance.', 'It is the covariance of the value with itself.', '$x->variance()')):
    add('Uncertain::' + n, n, f'`$x->{n}()`', NONE_IN,
        f"A number, in {unit}. {what}", "None. This method does not fail.", 'Uncertain',
        f'my $x = Uncertain()->new( 4.00, 0.02 );\nprintf "%.4f\\n", {ex};', meth)
add('Uncertain::derivatives', 'derivatives', '`$x->derivatives()`', NONE_IN,
    "An array reference of pairs. Each pair is `[ $var_id, $slope ]`: an input identity (a `VarId` object) and the slope of the value for that input.",
    "None. This method does not fail.", 'Uncertain',
    'my $x = Uncertain()->new( 4.00, 0.02 );\nprintf "inputs: %d, slope: %.1f\\n", scalar @{ $x->derivatives() }, $x->derivatives()->[0][1];',
    "It returns the stored first-order derivatives.")
ab = T + "| `a` | `Uncertain` | any | first value | none |\n| `b` | `Uncertain` | any | second value | none |\n"
add('covariance', 'covariance', '`covariance($a, $b)`', ab, "A number, in the unit of `a` times the unit of `b`.",
    "None. A NaN input gives NaN.", 'Uncertain covariance',
    'my $x = Uncertain()->new( 2, 0.5 );\nprintf "%.2f\\n", covariance( $x, $x );', None)
add('correlation', 'correlation', '`correlation($a, $b)`', ab, "A number from -1 to 1. It has no unit.",
    "None. A value with zero uncertainty gives NaN.", 'Uncertain correlation',
    'my $x = Uncertain()->new( 2, 0.5 );\nmy $k = Uncertain()->exact(3);\nprintf "%.1f\\n", correlation( $x, $x );\nprintf "%s\\n", correlation( $x, $k );', None)
add('covariance_matrix', 'covariancematrix', '`covariance_matrix($values)`',
    T + "| `values` | array reference of `Uncertain` | any | the values to compare | can be empty |\n",
    "An array reference of rows. It has one row and one column for each value.", "None. This function does not fail.",
    'Uncertain covariance_matrix',
    'my $x = Uncertain()->new( 2, 0.5 );\nmy $y = Uncertain()->new( 1, 0.1 );\nmy $m = covariance_matrix( [ $x, $y ] );\nprintf "%.2f %.2f\\n%.2f %.2f\\n", @{ $m->[0] }, @{ $m->[1] };', None)
add('correlated_values', 'correlatedvalues', '`correlated_values($nominals, $cov)`',
    T + "| `nominals` | array reference of numbers | any | the best guesses | any numbers |\n| `cov` | array reference of rows | square of the unit | covariance table | as wide as `nominals`, symmetric, positive semidefinite |\n",
    "An array reference of `Uncertain` objects, one for each nominal.",
    "- `DimensionMismatch`: the table has the wrong size. Make it as wide as `nominals`.\n- `NonFiniteCovariance`: an entry is not finite. Remove infinity and NaN.\n- `NotSymmetric`: the table is not symmetric. Make entry `[i][j]` equal to entry `[j][i]`.\n- `NotPositiveSemidefinite`: a direction has a negative spread. Correct the table.",
    'Uncertain correlated_values correlation',
    'my $v = correlated_values( [ 1, 2 ], [ [ 0.04, 0.01 ], [ 0.01, 0.09 ] ] );\nprintf "%.2f %.2f\\n", $v->[0]->std_dev(), $v->[1]->std_dev();\nprintf "%.4f\\n", correlation( $v->[0], $v->[1] );\neval { correlated_values( [ 1, 2 ], [ [1] ] ); 1 } or print "error: ", $@->kind(), "\\n";', None)
for f in ('erf', 'erfc', 'gamma'):
    lim = "not zero and not a negative whole number" if f == 'gamma' else "any real number"
    add(f, f, f'`{f}($value)`', T + f"| `value` | `Uncertain` | none | the input | {lim} |\n",
        "An `Uncertain` object.", "None. Outside the limits, the result is NaN or infinite. No error is given.",
        f'Uncertain {f}', f'my $x = Uncertain()->new( 2, 0.5 );\nmy $r = {f}($x);\nprintf "%.4f +- %.4f\\n", $r->nominal(), $r->std_dev();', None)
MC = 'my $x = Uncertain()->new( 2, 0.5 );\nmy $mc = monte_carlo( [$x], sub { my ($v) = @_; return 2 * $v->[0] }, 1000, 7 );\n'
add('monte_carlo', 'montecarlo', '`monte_carlo($inputs, $f, $samples, $seed)`',
    T + "| `inputs` | array reference of `Uncertain` | any | the uncertain inputs | can be empty |\n| `f` | code reference | any | your formula. It takes an array reference of numbers and returns one number | none |\n| `samples` | integer | count | how many tries | 2 or more |\n| `seed` | unsigned integer | none | start of the random numbers | the same seed gives the same result |\n",
    "A `McResult` object with the fields `samples`, `mean`, `std_dev`, `low` (the 2.5 % point) and `high` (the 97.5 % point).",
    "None. When `samples` is 0, or the covariance of the inputs cannot be factored, all fields but `samples` are NaN.",
    'Uncertain monte_carlo', MC + 'printf "samples=%d mean=%.1f\\n", $mc->{samples}, $mc->{mean};', None)
add('McResult::agrees_with', 'agreeswith', '`$mc->agrees_with($linear, $rel_tol)`',
    T + "| `linear` | `Uncertain` | same as the result | the result of the quick method | none |\n| `rel_tol` | number | fraction of the Monte Carlo spread | the allowed difference | zero or more, not NaN |\n",
    "`1` (true) or an empty string (false).", "None. The result is false when a value or the tolerance is NaN.",
    'Uncertain monte_carlo', MC + 'my $linear = Uncertain()->new( 4, 1.0 );\nprint $mc->agrees_with( $linear, 0.5 ) ? "yes\\n" : "no\\n";', None)


def sec(s):
    h, key, call, inputs, result, errors, code, method = s
    pw = plain.get(c.norm(h))
    assert pw, key
    if method is None:
        method = re.search(r"\*\*Method:\*\* (.*)", FN.split(f"### {h}\n")[1].split("\n### ")[0]).group(1)
    res = run(code)
    return (f"### `{h}`\n\n- **In plain words:** {pw}\n- **Call:** {call}\n- **Inputs:**\n\n{inputs}\n- **Result:** {result}\n- **Errors:**\n\n{errors}\n\n"
            f"- **Example:**\n\n```perl\n{code}```\n\n<!-- example output -->\n\n```text\n{res}```\n\n- **Method:** {method}\n")


body = "\n".join(sec(s) for s in secs)
index = "\n".join(f"- [`{s[0]}`](#{re.sub(r'[^a-z0-9_ -]', '', s[0].lower()).replace(' ', '-')})" for s in secs)
example = open('perl/examples/example.pl').read()
exout = run(example)
err_prog = prog('Uncertain UncertainError', '''
eval { Uncertain()->new( 1, -1 ); 1 } or do {
    my $err = $@;
    if ( ref $err && $err->isa( UncertainError() ) ) {
        printf "kind: %s\\nmessage: %s\\n", $err->kind(), $err->message();
    }
};''')
errout = run(err_prog)
lint = open('docs/perl.md').read().split('## Lint and tests')[1].split('## Example')[0]
page = f"""# Math::RiceMath::Uncertain, for Perl

{c.LANGUAGES}

{desc}

## Install

The dist `perl/` (`Math::RiceMath::Uncertain`) is in this repository. It is not on CPAN.
Use it from a checkout of the repository.

1. Install Perl 5.020 or newer. Any platform that runs Perl works.
2. Get a checkout of the repository.
3. Put `perl/lib` on the module path: `perl -Iperl/lib script.pl`.
4. Load the module in your script:

```perl
use Math::RiceMath::Uncertain qw(Uncertain erf);
```

The dist is plain Perl. It needs no compiler and no shared library. It needs no module outside the Perl core. Numbers are Perl native floating point (64 bit).

## Quick start

This program makes values, reads them, and calls some functions. Run it with `perl -Iperl/lib perl/examples/example.pl`.

```perl
{example}```

<!-- expected output of perl/examples/example.pl -->

```text
{exout}```

This program shows an error and how to catch it with `eval`:

```perl
{err_prog}```

<!-- example output -->

```text
{errout}```

## Functions

A class name function returns the class name as a string. Call methods on that name, for example `Uncertain()->new(2, 0.5)`.
Each section below has its own example. Notes on the other names are after the sections.

{index}

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

{body}
### Other names

- `UncertainN`: class name of the fixed indexed-input type. Methods: `input(n, index, nominal, std_dev)`, `exact(n, value)`, `correlated(nominals, cov)`, `nominal`, `derivatives`, `std_dev`, `variance`, `covariance(other)`, `correlation(other)`, `add`, `sub`, `mul`, `div`, `neg`, `pow`, `powf`, `powi`, `log`, `hypot`, `atan2` and the unary functions. Invalid constructors return `undef`.
- `McResult`: class name of the Monte Carlo summary.
- `VarId`: class name of the input identity. `new` allocates an unsigned `value`.
- `UncertainError`: class name of the error base class.

## Errors

A bad input dies with an object of `Math::RiceMath::Uncertain::Error` or a subclass. All of them have the base class named by `UncertainError()`. Catch the error with `eval`, then test it:

- `$err->isa( UncertainError() )` tells you that it is an error of this library.
- `$err->kind()` gives the variant name.
- `$err->message()` gives the text. The object also turns into this text when you print it.

The kinds are:

- `InvalidStdDev`: a standard deviation is negative or NaN.
- `DimensionMismatch`: the covariance table does not fit the nominals.
- `NonFiniteCovariance`: a covariance entry is infinity or NaN.
- `NotSymmetric`: the covariance table is not symmetric.
- `NotPositiveSemidefinite`: the covariance table has a negative spread.
- `VarIdExhausted`: all input identities are used.

## Number types

- All numbers are Perl native floating point numbers (64 bit, `f64`).
- A `seed` is an unsigned 64 bit integer.
- Perl has no single precision type here, so no function has a separate single precision form.
- A value in `UncertainN` also uses 64 bit numbers.

## Accuracy

The tests replay the reference rows of the Rust core and compare the Perl results with them. The Perl code does the same steps as the Rust code, so the results agree to the last digits of the 64 bit number. The Monte Carlo generator gives the same numbers for the same seed as the Rust one.

## Release notes

Newest first. Only changes that a Perl user can see are listed.

- Unreleased: the Perl dist `Math::RiceMath::Uncertain` is in the repository, with the functions that are listed on this page.
- 0.1.1 (2026-12-08): the Rust crate `ricemath-uncertain` is on crates.io. The Perl dist is not in a registry.
- 0.1.0 (2026-12-08): first release of the Rust crate. It has the `Uncertain` values, `UncertainN`, and the Monte Carlo check that the Perl dist follows.

The full list is in the [CHANGELOG.md]({c.BASE}CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

{c.FOOTER}

## Technical notes

For maintainers. The dist is a pure-Perl port of the Rust crate. The tests use `Test2::V0` and replay the fixture rows of the Rust core.

To build the dist: `perl Makefile.PL`, `make distcheck`, `make dist` in a copy of `perl/`.

### Lint and tests
{lint.rstrip()}
"""
open('docs/perl.md', 'w').write(page)
