# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| fluids (`homogeneous`, `Zivi`, `Smith`, `Chisholm_voidage`, `Armand`, `Lockhart_Martinelli_Xtt`, `gas_liquid_viscosity`, `Steiner`, `Muller_Steinhagen_Heck`, `friction_factor`; `Friedel` called and not used) | 1.3.1 | MIT | documentation only | route X values: the functions were CALLED from the owner's oracle environment (function signatures listed, no docstring or source read); the source was NOT read |
| The papers and books cited in `spec/*.yaml` | as published | papers and books (cite, no text copied) | text | named as the sources of the relations; not read for the seed (`read: none`) |

The Rust code is written new from the mathematical relations (the homogeneous model, the void fraction
from a slip ratio, the drift-flux model, the Lockhart-Martinelli and Chisholm relations, the Friedel and
Muller-Steinhagen-Heck correlations, the separated-flow definitions) as they are commonly quoted. No
upstream code is ported. The stable forms of the stub docs (Smith's ratio multiplied by `x`, the gradient
`dp_l + C sqrt(dp_l) sqrt(dp_g) + dp_g`, Friedel's `(mu_l - mu_g) / mu_l`, the ratio forms of the
homogeneous model) were derived in the seed session from these relations and checked against the oracle.

The Python package `fluids` (MIT, named by the plan as a source): its functions were called for values
only, to compute route X of the fixtures. No `fluids` source was read, translated or copied, and a row does
not read it. Where `fluids` has no matching relation, route X is numpy of the textbook form. Its `Friedel`
function gave values about 0.3 % away from the commonly quoted form with the same friction factors; it is
not used as a route (`PLAN.md`, adjustment 3).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, or the source of `fluids`, while writing this repository. Nothing was downloaded.
