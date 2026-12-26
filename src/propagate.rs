//! Exact first-order propagation through a closure over core dual numbers.
//!
//! First order only: the closure's derivatives are exact, the result is still a
//! linear approximation of the output's spread.
use crate::UncertainN;
use crate::math::{Float, k};
use core::array::from_fn;
use num_core::{BaseFloat, Dual};

fn seed<T: BaseFloat + Float, const K: usize>(index: usize, nominal: T) -> Dual<T, K> {
    Dual::new(
        nominal,
        from_fn(|j| if j == index { k(1.0) } else { k(0.0) }),
    )
}

impl<T: Float + BaseFloat, const N: usize> UncertainN<T, N> {
    /// Propagates `K` inputs through `f` with exact dual-number derivatives.
    ///
    /// # Usage
    /// Input `i` enters `f` with its nominal and derivative 1 in slot `i`. The result
    /// derivative for each original input is the sum of gradient times that input's
    /// derivative. First order only. A zero gradient is skipped; a NaN gradient makes
    /// that argument's inputs NaN. `f` runs once.
    ///
    /// # Errors
    /// Returns the error of `f` unchanged.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1).unwrap();
    /// let y = UncertainN::propagate([&x], |[a]| Ok::<_, ()>(a * a)).unwrap();
    /// assert!((y.derivatives()[0] - 4.0).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// [`Self::propagate_many`] for several outputs.
    ///
    /// Read more: [Chain rule](https://en.wikipedia.org/wiki/Chain_rule).
    ///
    /// # References
    /// Method: `docs/methods/propagate.md#UncertainN::propagate` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn propagate<const K: usize, E>(
        inputs: [&Self; K],
        f: impl FnOnce([Dual<T, K>; K]) -> Result<Dual<T, K>, E>,
    ) -> Result<Self, E> {
        let duals = from_fn(|i| seed(i, inputs.get(i).map_or(k(0.0), |u| u.nominal)));
        Ok(Self::combine_dual(&inputs, &f(duals)?))
    }

    /// Propagates `K` inputs through `f` that returns `M` outputs.
    ///
    /// # Usage
    /// Like [`Self::propagate`]; outputs share inputs, so covariances between them are kept.
    ///
    /// # Errors
    /// Returns the error of `f` unchanged; no partial result.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let x = UncertainN::<f64, 1>::input(0, 2.0, 0.1).unwrap();
    /// let [a, b] = UncertainN::propagate_many([&x], |[v]| Ok::<_, ()>([v, v * v])).unwrap();
    /// assert!(a.covariance(&b) > 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::propagate`] for one output.
    ///
    /// Read more: [Chain rule](https://en.wikipedia.org/wiki/Chain_rule).
    ///
    /// # References
    /// Method: `docs/methods/propagate.md#UncertainN::propagate_many` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn propagate_many<const K: usize, const M: usize, E>(
        inputs: [&Self; K],
        f: impl FnOnce([Dual<T, K>; K]) -> Result<[Dual<T, K>; M], E>,
    ) -> Result<[Self; M], E> {
        let duals = from_fn(|i| seed(i, inputs.get(i).map_or(k(0.0), |u| u.nominal)));
        let out = f(duals)?;
        Ok(from_fn(|m| match out.get(m) {
            Some(d) => Self::combine_dual(&inputs, d),
            None => Self::exact(k(0.0)),
        }))
    }

    fn combine_dual<const K: usize>(inputs: &[&Self; K], result: &Dual<T, K>) -> Self {
        let mut out = Self::exact(result.value());
        for (arg, g) in inputs.iter().zip(result.parts().iter()) {
            if *g == k(0.0) {
                continue;
            }
            for j in 0..N {
                let (Some(d), Some(s)) = (arg.derivatives.get(j), arg.std_devs.get(j)) else {
                    continue;
                };
                if *d == k(0.0) {
                    continue;
                }
                if let (Some(od), Some(os)) = (out.derivatives.get_mut(j), out.std_devs.get_mut(j))
                {
                    *od += *g * *d;
                    if *os == k(0.0) {
                        *os = *s;
                    }
                }
            }
        }
        out
    }
}

#[cfg(feature = "alloc")]
mod dynamic {
    use super::{Dual, from_fn};
    use crate::{Uncertain, VarId};
    use alloc::vec::Vec;

    impl Uncertain {
        /// Propagates `K` inputs through `f` with exact dual-number derivatives.
        ///
        /// # Usage
        /// Input `i` enters `f` with its nominal and derivative 1 in slot `i`. Input
        /// identities, order and correlations are kept; repeated ids add up. No dense
        /// covariance is built. First order only. A zero gradient is skipped; a NaN
        /// gradient makes that argument's inputs NaN. `f` runs once.
        ///
        /// # Errors
        /// Returns the error of `f` unchanged.
        ///
        /// # Examples
        /// ```
        /// use ricemath_uncertain::Uncertain;
        /// let x = Uncertain::new(2.0, 0.1).unwrap();
        /// let y = Uncertain::propagate([&x], |[a]| Ok::<_, ()>(a * a)).unwrap();
        /// assert!((y.std_dev() - 0.4).abs() < 1e-12);
        /// ```
        ///
        /// # See also
        /// [`Self::propagate_many`] for several outputs.
        ///
        /// Read more: [Chain rule](https://en.wikipedia.org/wiki/Chain_rule).
        pub fn propagate<const K: usize, E>(
            inputs: [&Self; K],
            f: impl FnOnce([Dual<f64, K>; K]) -> Result<Dual<f64, K>, E>,
        ) -> Result<Self, E> {
            let duals = from_fn(|i| seed_f64(i, inputs.get(i).map_or(0.0, |u| u.nominal())));
            Ok(combine(&inputs, &f(duals)?))
        }

        /// Propagates `K` inputs through `f` that returns `M` outputs.
        ///
        /// # Usage
        /// Like [`Self::propagate`]; outputs share inputs, so their covariance is kept.
        ///
        /// # Errors
        /// Returns the error of `f` unchanged; no partial result.
        ///
        /// # Examples
        /// ```
        /// use ricemath_uncertain::{Uncertain, covariance};
        /// let x = Uncertain::new(2.0, 0.1).unwrap();
        /// let [a, b] = Uncertain::propagate_many([&x], |[v]| Ok::<_, ()>([v, v * v])).unwrap();
        /// assert!(covariance(&a, &b) > 0.0);
        /// ```
        ///
        /// # See also
        /// [`Self::propagate`] for one output.
        ///
        /// Read more: [Chain rule](https://en.wikipedia.org/wiki/Chain_rule).
        pub fn propagate_many<const K: usize, const M: usize, E>(
            inputs: [&Self; K],
            f: impl FnOnce([Dual<f64, K>; K]) -> Result<[Dual<f64, K>; M], E>,
        ) -> Result<[Self; M], E> {
            let duals = from_fn(|i| seed_f64(i, inputs.get(i).map_or(0.0, |u| u.nominal())));
            let out = f(duals)?;
            Ok(from_fn(|m| match out.get(m) {
                Some(d) => combine(&inputs, d),
                None => Self::exact(0.0),
            }))
        }
    }

    fn seed_f64<const K: usize>(index: usize, nominal: f64) -> Dual<f64, K> {
        Dual::new(nominal, from_fn(|j| if j == index { 1.0 } else { 0.0 }))
    }

    fn combine<const K: usize>(inputs: &[&Uncertain; K], result: &Dual<f64, K>) -> Uncertain {
        combine_gradient(inputs, result.value(), result.parts())
    }

    /// Builds the result from the value and the gradient over `inputs`.
    pub(crate) fn combine_gradient(
        inputs: &[&Uncertain],
        value: f64,
        gradient: &[f64],
    ) -> Uncertain {
        let mut terms = Vec::new();
        for (arg, g) in inputs.iter().zip(gradient.iter()) {
            if *g == 0.0 {
                continue;
            }
            for (id, d, s) in arg.terms() {
                terms.push((id, g * d, s));
            }
        }
        // Stable sort keeps argument order inside one id, so sums are reproducible.
        terms.sort_by_key(|t| t.0);
        let mut parts: Vec<(VarId, f64, f64)> = Vec::with_capacity(terms.len());
        for (id, d, s) in terms {
            match parts.last_mut() {
                Some(last) if last.0 == id => last.1 += d,
                _ => parts.push((id, d, s)),
            }
        }
        parts.retain(|p| p.1 != 0.0);
        Uncertain::from_terms(value, &parts)
    }
}

#[cfg(feature = "alloc")]
pub(crate) use dynamic::combine_gradient;
