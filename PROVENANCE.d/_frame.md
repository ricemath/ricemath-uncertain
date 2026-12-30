# Provenance

Code sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
| Rust crate libm | 0.2.16 | MIT OR Apache-2.0; musl portions MIT | src/math/hypot.rs, src/math/hypotf.rs; read = direct | Go port go/libm.go |
| JCGM 100:2008, JCGM 101:2008 | as published by BIPM | free documents | text | definitions; Monte Carlo method |
<!-- parts -->

Do not read: any GPL, LGPL, AGPL or CeCILL library, or a library with no licence. The Rust crate `measurements`
and other uncertainty crates may be used as comparison only after their licence is added here.

Oracle and audit tools (licence checks recorded below):

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | public API, metadata | route O, 50-digit differentiation and covariance quadratic form |
| NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
| EmbarkStudios/cargo-deny | 0.22.2 | MIT | release binary, licence | development-dependency licence audit only |

Licence checks: source = installed mpmath distribution; locator =
`/usr/share/doc/python3-mpmath/copyright`, `License: BSD-3-clause`; read = direct.
Source = installed NumPy distribution metadata; locator = `License`; read = direct.
Source = EmbarkStudios/cargo-deny; locator =
`https://raw.githubusercontent.com/EmbarkStudios/cargo-deny/main/LICENSE-MIT`;
read = direct (MIT permission grant checked before running the release binary).

BDD oracle checks use pytest 9.2.0 and pytest-bdd 9.0.1 as development tools
(MIT; public API and installed distribution metadata only). Licence checks:
source = installed pytest 9.2.0 distribution; locator = METADATA,
`License-Expression: MIT`; read = direct. Source = installed pytest-bdd 9.0.1
distribution; locator = METADATA, `License-Expression: MIT`; read = direct.

Implementation BDD checks also ran with cached pytest-bdd 8.1.0 (MIT).
Licence check: source = installed pytest-bdd 8.1.0 distribution; locator =
METADATA, `License: MIT`; read = direct. Only its public test-runner API is used.
The cached compatibility run used pytest 9.1.1 (MIT); source = installed
pytest 9.1.1 distribution; locator = METADATA, `License-Expression: MIT`;
read = direct.

## Citations

The "Read" column shows how the repository records each source: `direct`, `via`, or `none`.
A missing locator stays `missing`.

| Source | Locator | Read |
|---|---|---|
| JCGM 100:2008, Guide to the Expression of Uncertainty in Measurement (GUM) | missing | `via` [NOTICE](./NOTICE), which records its use for definitions. |
| JCGM 101:2008, propagation of distributions using a Monte Carlo method | missing | `via` the project plan, as recorded in [Monte Carlo documentation](docs/monte-carlo.md). |
| Eric O. Lebigot, Python `uncertainties` 3.2.4 | `core.py`: `AffineScalarFunc.error_components`, `AffineScalarFunc.std_dev`; `umath_core.py`: `fixed_derivatives`, `num_deriv_funcs`; `ops.py`: `partial_derivative` | `direct`, recorded in [oracle cause citations](docs/oracle-math.md#replay-contract). |
| mpmath 1.3.0 public API, route O | `gen_route_o_math.py`: `evaluate`, `rows` | `direct` (API execution), recorded in [oracle sources](docs/oracle-math.md). |
| Weighted least squares, effective-variance line fit with uncertainties in x and y (York equations), generalised least squares: method names only, derived in [the note](docs/expansion/fit-with-uncertainties-rs.md) | missing | `none` |
| https://vuln.go.dev/ID/GO-2026-7038.json | 2026-12-15 | 97456d5198ffbcb3c3319b09cf1ec6d4a26a1b857f513b7b8f9067edde06e48c | docs/sources/GO-2026-7038.json |
| https://arxiv.org/pdf/0705.2774 | 2026-12-24 | 16882996b1742b28d881b33f0f46bff5103354601118aaac34e9134f198842a0 | not kept: docs/sources/arxiv-0705.2774.pdf | Kelly 2007, "Some aspects of measurement error in linear regression of astronomical data"; arXiv e-print, read and cited only, text not republished, file excluded from the packages (`include` list of Cargo.toml). Used: model, priors and Gibbs steps (Eq. 1-3, 12-15, 43-49, 53-58, 66-68, 81-106) for `src/line_bayes.rs`; the equations are taken from the task text and not read again (read: via the task). |
| https://arxiv.org/pdf/astro-ph/9605002 | 2026-12-24 | 0468bd40263513db8af5b71d8930cb472916b9f6209975abaac7a605a526155f | not kept: docs/sources/arxiv-astro-ph-9605002.pdf | Akritas & Bershady 1996, ApJ 470 (BCES); arXiv e-print, read and cited only, text not republished, file excluded from the packages (`include` list of Cargo.toml). Used: Eq. 9-14 and 22-31 (read: direct) for `src/line_scatter.rs`. |
| https://arxiv.org/pdf/astro-ph/0203468 | 2026-12-24 | 9aaa9585ea872dcd5bc294397c95c1f6bfd719b2e818d6f970d2a5d834e3b45f | not kept: docs/sources/arxiv-astro-ph-0203468.pdf | Tremaine et al. 2002, ApJ (arXiv e-print; read and cited only, text not republished, file excluded from the packages by the `include` list of Cargo.toml). Used: Section 2, approaches (i) and (ii) (read: direct) for `fit_line_scatter`. |
