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

The remaining measured-parameter work must cover each real parameter, including
exact scalar parameters on uncertain receivers, and record a specific reason
where an uncertain result has no meaning. The remaining integer work must accept
32-bit and 64-bit inputs without a caller cast, preserve count/index/order types,
and reject a 64-bit input that cannot be represented exactly. Tests must cover
both integer widths, the exactly representable value `2^53`, and rejection of
`2^53 + 1`. These API changes exceed this completed inventory and specification
part and remain for continuation.

The bibliography check uses the same expanded inventory, so macro-generated
functions and nested dynamic propagation methods require their own entries.
The fixed-size gamma wrapper records only its delegation and propagation
contract; the existing gamma source gap remains open.
