Previously missed: 64; killed: verification pending; equivalent: 5 (branch proofs below).

All regression tests are in `src/math.rs::mutants_math`; production code and fixtures are unchanged.
`derivative_domain_endpoints` checks domain contracts; `smooth_partials_from_central_differences`
checks Richardson-extrapolated smooth partials and saturated tanh. Digamma uses poles,
recurrence, reflection, committed gamma slopes/nominals, and an independent harmonic limit.
`box_muller_radius_quadrants_and_endpoint` requires feature `mc`.
Comparison bounds come from the committed route O header, absolute below magnitude one.
Exact-rounding checks use compensated arithmetic on existing 50-digit fixture quotients.

| Location in src/math.rs | Mutation | Classification and code fact or observable outcome |
| --- | --- | --- |
| `99:19 d_log10` | `> → >=` | Killed: zero has an undefined slope. |
| `103:28 d_log2` | `> → >=` | Killed: zero has an undefined slope. |
| `110:15 d_log` | `> → >=` | Killed: invalid x or base must yield a NaN slope. |
| `110:24 d_log` | `&& → ||` | Killed: invalid x or base must yield a NaN slope. |
| `110:32 d_log` | `> → >=` | Killed: invalid x or base must yield a NaN slope. |
| `110:41 d_log` | `&& → ||` | Killed: invalid x or base must yield a NaN slope. |
| `129:34 d_powf` | `> → >=` | Equivalent: exponent one returns from the preceding branch. |
| `138:23 d_pow` | `> → >=` | Killed: zero base and exponent −1 must have a NaN exponent partial. |
| `168:29 d_atan2` | `&& → ||` | Killed: the negative-axis cut must have NaN partials. |
| `168:51 d_atan2` | `< → <=` | Equivalent: the added origin case already fails the nonzero-radius guard. |
| `168:51 d_atan2` | `< → ==` | Killed: the negative-axis cut must have NaN partials. |
| `182:27 d_tanh` | `delete −` | Killed: saturation must retain a finite zero slope. |
| `210:21 d_abs` | `> → >=` | Equivalent: the only changed case is zero, whose sign is discarded by defined. |
| `224:19 digamma` | `|| → &&` | Pending: canonical NaN payloads exercise the early return. |
| `224:48 digamma` | `|| → &&` | Pending: nonpositive integer poles exercise the early return. |
| `227:10 digamma` | `< → <=` | Equivalent: −32 is a pole handled before this branch. |
| `227:10 digamma` | `< → ==` | Pending: a large negative quarter integer exercises reflection. |
| `228:19 digamma` | `− → +` | Pending: negative half/quarter integers obey reflection. |
| `228:19 digamma` | `− → /` | Pending: negative half/quarter integers obey reflection. |
| `229:36 digamma` | `− → +` | Pending: negative half/quarter integers obey reflection. |
| `229:36 digamma` | `− → /` | Pending: negative half/quarter integers obey reflection. |
| `230:13 digamma` | `− → +` | Pending: negative half/quarter integers obey reflection. |
| `230:13 digamma` | `− → /` | Pending: negative half/quarter integers obey reflection. |
| `230:26 digamma` | `* → +` | Pending: negative half/quarter integers obey reflection. |
| `230:26 digamma` | `* → /` | Pending: negative half/quarter integers obey reflection. |
| `230:46 digamma` | `* → +` | Pending: negative half/quarter integers obey reflection. |
| `230:46 digamma` | `* → /` | Pending: negative half/quarter integers obey reflection. |
| `230:51 digamma` | `/ → *` | Pending: negative half/quarter integers obey reflection. |
| `230:71 digamma` | `* → +` | Pending: negative half/quarter integers obey reflection. |
| `230:71 digamma` | `* → /` | Pending: negative half/quarter integers obey reflection. |
| `233:13 digamma` | `< → <=` | Pending: the harmonic limit checks correct rounding at x=4. |
| `245:29 digamma` | `− → +` | Pending: the existing oracle quotient checks the rounded result. |
| `246:33 digamma` | `− → +` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:33 digamma` | `− → /` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:37 digamma` | `* → +` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:37 digamma` | `* → /` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:46 digamma` | `/ → %` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:46 digamma` | `/ → *` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:54 digamma` | `− → +` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:54 digamma` | `− → /` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:58 digamma` | `* → +` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:58 digamma` | `* → /` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `246:69 digamma` | `/ → %` | Pending: independent harmonic extrapolation bounds the small series terms. |
| `254:35 d_gamma` | `< → <=` | Equivalent: copysign(1,y) is ±1 and cannot equal zero. |
| `265:5 box_muller` | `return (-1,-1)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (-1,0)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (-1,1)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (0,-1)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (0,0)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (0,1)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (1,-1)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (1,0)` | Pending: varying input radii exclude a constant output pair. |
| `265:5 box_muller` | `return (1,1)` | Pending: varying input radii exclude a constant output pair. |
| `265:18 box_muller` | `delete −` | Pending: every interior uniform must produce finite normals. |
| `265:23 box_muller` | `* → +` | Pending: radius and eighth-turn quadrants determine both components. |
| `265:23 box_muller` | `* → /` | Pending: radius and eighth-turn quadrants determine both components. |
| `266:17 box_muller` | `* → +` | Pending: radius and eighth-turn quadrants determine both components. |
| `266:17 box_muller` | `* → /` | Pending: radius and eighth-turn quadrants determine both components. |
| `266:22 box_muller` | `* → +` | Pending: radius and eighth-turn quadrants determine both components. |
| `266:22 box_muller` | `* → /` | Pending: radius and eighth-turn quadrants determine both components. |
| `267:8 box_muller` | `* → +` | Pending: radius and eighth-turn quadrants determine both components. |
| `267:8 box_muller` | `* → /` | Pending: radius and eighth-turn quadrants determine both components. |
| `267:26 box_muller` | `* → +` | Pending: radius and eighth-turn quadrants determine both components. |
| `267:26 box_muller` | `* → /` | Pending: radius and eighth-turn quadrants determine both components. |

Timeouts: `235:15 + → *` has no iteration limit and leaves x unchanged below 16.
`235:15 + → −` has no iteration limit and moves x away from the stopping threshold.
Both can run forever; production code is unchanged. The initial audit also timed out
on the equivalent d_abs mutation under concurrent load; that branch adds no loop.

Independent harmonic-limit accuracy contract: digamma(x) = lim[ln(N) − Σ(k=0..N−1) 1/(x+k)].
Compensated sums at N=32,64,...,65536 are extrapolated in 1/N through order eleven;
the last two orders must round identically. ln(N) uses the existing 50-digit exp2 slope
at zero (ln 2), multiplied by N's binary exponent. No Bernoulli coefficients or digamma
code enter this reference. Two existing gamma quotients independently check its rounding.
The following absolute error budgets are in reference ULPs; 0.5 requires correct rounding.

harmonic-probe: 4 0.5
harmonic-probe: 8.010585100137638 0.5
harmonic-probe: 1.698491301220048 11.5

Validation: cargo-mutants 27.1.0, two workers (repository build limit), first with default
features and then with mc enabled. Latest digamma locations are also audited against
unit tests after adding the harmonic reference. Exploratory older unit-only audits were
stopped when they excluded integration coverage or were superseded by stronger tests.
