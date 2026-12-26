# Methods of src/propagate.rs

## UncertainN::propagate

Derivation. For `y = f(u_1, ..., u_K)` with `u_k` values that each depend on the inputs `z_i`, the chain rule gives `dy/dz_i = sum_k (df/du_k)(dU_k/dz_i)`. Input `k` enters `f` as a dual number with its nominal and derivative 1 in slot `k`, so one call of `f` gives the value and the gradient `df/du_k` at the nominals; the result derivative for each original input is the sum of gradient times the derivative of that argument. A zero gradient is skipped; a NaN gradient makes that argument's inputs NaN. `f` runs once; its error is returned unchanged. First order only.

## UncertainN::propagate_many

Derivation. As `propagate`, for `M` outputs from one call of `f`: each output `m` has `dy_m/dz_i = sum_k (df_m/du_k)(dU_k/dz_i)`. The outputs share the input slots, so the covariances between them are kept. The error of `f` is returned unchanged, with no partial result.
