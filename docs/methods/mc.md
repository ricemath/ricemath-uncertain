# Methods of src/mc.rs

## McResult::agrees_with

Definition: true when `|linear - mc| <= rel_tol * mc` for the standard deviations (`linear` is `linear.std_dev()`, `mc` is the Monte Carlo value), and the nominal value of `linear` lies within `rel_tol` times the Monte Carlo standard deviation of the Monte Carlo mean. A NaN on either side, or a NaN tolerance, gives `false`. A zero Monte Carlo standard deviation needs a zero linear one. Same units on both sides; `rel_tol` is a fraction.

## monte_carlo

Steps of the code: draw `samples` vectors from a multivariate normal with the nominal values as mean and the covariance matrix of the inputs, through its Cholesky factor; call `f` on each draw; return the count, the mean and the standard deviation (divisor `samples - 1`) of the outputs. The generator is xoshiro256** seeded by splitmix64 from `seed`, with Box-Muller normals through `libm`, so the same seed gives the same bits on every platform. If the covariance matrix cannot be factored or `samples = 0`, every field except `samples` is NaN. The method is the one of JCGM 101 (see `docs/monte-carlo.md`: locator missing, read via the project plan, so none here). The generators have no read source in the register. The function stays in the gap list.
