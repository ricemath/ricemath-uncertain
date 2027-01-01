# Excel XLL add-in

The XLL calls the C library with numeric worksheet ranges. See [the XLL guide](../docs/excel-xll.md) for the affine representation and registered functions.

| Function | Inputs and output |
| --- | --- |
| `UNCERTAIN.WEIGHTED_MEAN_SCALED` | Values and standard deviations; returns mean, internal deviation, chi2, degrees of freedom, Birge ratio, and external deviation scaled by at least one. |
| `UNCERTAIN.WEIGHTS_OF_MEAN` | Positive standard deviations; returns one row of normalized weights (at most 16384). |

The other 19 functions reviewed for language coverage retain the exclusions in the guide and [central coverage table](../docs/language-coverage.md). These describe the current two-range numeric interface, rather than limits of Excel itself.

The callback harness replays both new functions against `tests/data/plain_api.tsv`, compares against direct C calls, and checks invalid input and coercion errors.
