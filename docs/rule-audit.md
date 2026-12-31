# Rule audit

`python3 -I tools/rule_audit.py --write` builds `spec/public.yaml` and
`docs/number-forms/MODULE.tsv` from the Rust declarations and their documentation.
It joins the module tables into `docs/number-forms.tsv`. The specification is
JSON, a subset of YAML 1.2, so readers need no YAML dependency. Each entry names
the source, exact signature, and documented contract. The gate checks that these
files agree with the code. Regenerate them after an API or contract change.

The inventory covers free functions and inherent methods, including nested
propagation methods and the fixed-size unary and batch arithmetic macros.
Operator trait implementations follow their Rust trait contracts. It does not
inventory private kernels or the APIs of language bindings.

Each number-form cell describes accepted inputs. An uncertain receiver does not
mean that other real parameters accept uncertainty. An integer index or exponent
does not mean that real parameters accept integers. A fraction constructor is
the ratio form; it does not make every function accept fractions directly.
The table records absence explicitly rather than promising an unavailable form.

Open implementation work remains for real parameters that have no uncertain
form and for checked integer inputs to real parameters. Existing constructors,
propagation methods and fitting APIs already represent many measured inputs.
`docs/number-forms-reasons.tsv` records several cases where independent scalar
uncertainties would lose required covariance information.

The bibliography check passes after joining its parts. Its existing scanner does
not inventory the macro-generated functions or the nested dynamic propagation
methods. Extending the source register to those functions remains open; existing
source gaps must retain their recorded status.
