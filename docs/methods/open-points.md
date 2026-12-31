# Methods of the API wrappers

## batch_arithmetic

Definition. The batch arithmetic wrappers apply the corresponding scalar operator
to each pair of inputs. They check all three slice lengths before writing output.
Their values, derivatives and input identities therefore have the scalar
operator's meaning. Empty slices produce no writes. The implementation and
contract are in the `batch_op` macro in `src/batch.rs`.

## fixed_gamma_wrapper

Definition of the wrapper, not of the gamma approximation. `UncertainN::gamma`
calls `math::d_gamma` for the nominal value and derivative, then applies its
fixed-size unary propagation operation. For each independent input, the output
derivative is the returned derivative times the input derivative. This is the
same chain-rule operation as the other fixed-size unary wrappers.

The approximation and its unsourced coefficients are those of `gamma`. That
function remains in the source gap list. This wrapper entry does not close or
replace that gap or claim an outside source for those coefficients.
