//! Numerical first-order propagation through smooth `f64` functions.
//!
//! Central differences give the gradient; the covariance rule is the same as for
//! exact propagation. First order only. The function must be smooth over the whole
//! step range. The method does not find every jump, branch or solver error, and it has
//! rounding and step errors. It is an estimate, never an exact derivative.
use crate::Uncertain;
use crate::math::Float;
use crate::propagate::combine_gradient;
use alloc::vec::Vec;
use core::fmt;

/// Error of [`Uncertain::propagate_numeric`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum NumericError<E> {
    /// Input `index` is zero and uncertain, and needs its own positive finite step.
    StepRequired {
        /// Index of the input.
        index: usize,
    },
    /// The step of input `index` is not positive, not finite, too small to move the
    /// input, or the distance between the two points is not finite.
    InvalidStep {
        /// Index of the input.
        index: usize,
    },
    /// The function returned a non-finite value, or the difference overflowed.
    NonFiniteResult {
        /// `None` for the centre call, else the input index.
        index: Option<usize>,
        /// `true` for the `x + h` call, `false` for the `x - h` call.
        upper: bool,
    },
    /// The error of the function, unchanged.
    Function(E),
}

impl<E: fmt::Display> fmt::Display for NumericError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StepRequired { index } => write!(f, "input {index} is zero and needs a step"),
            Self::InvalidStep { index } => write!(f, "invalid step for input {index}"),
            Self::NonFiniteResult { index: None, .. } => {
                write!(f, "non-finite value at the centre")
            }
            Self::NonFiniteResult {
                index: Some(i),
                upper,
            } => write!(
                f,
                "non-finite value at input {i}, {} step",
                if *upper { "plus" } else { "minus" }
            ),
            Self::Function(e) => write!(f, "function error: {e}"),
        }
    }
}

#[cfg(feature = "std")]
impl<E: core::error::Error + 'static> core::error::Error for NumericError<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Function(e) => Some(e),
            _ => None,
        }
    }
}

impl Uncertain {
    /// Propagates `K` inputs through `f` with checked central differences.
    ///
    /// # Usage
    /// The default step of an uncertain nonzero input `x` is `cbrt(EPSILON) * |x|`.
    /// An uncertain zero input needs its own positive finite step in `steps`. The
    /// derivative divides by the actual distance between the two `f64` points. First
    /// order only. The function must be smooth over the whole step range and
    /// deterministic: the closure runs several times. The method does not find every
    /// jump, branch or solver error, and it has rounding and step errors.
    ///
    /// Call order: the centre, then for each uncertain input by index `x - h`, then
    /// `x + h`. Exact inputs need no step and add no call. The value has the bits of the
    /// centre call.
    ///
    /// # Errors
    /// The first function error or non-finite result is returned; there is no partial
    /// derivative and no one-sided step at a domain end. A bad step gives
    /// [`NumericError::InvalidStep`] or [`NumericError::StepRequired`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    /// let x = Uncertain::new(2.0, 0.1).unwrap();
    /// let y = Uncertain::propagate_numeric([&x], None, |[a]| Ok::<_, ()>(a * a)).unwrap();
    /// assert!((y.std_dev() - 0.1 * 4.0).abs() < 1e-7);
    /// // A zero input needs a step:
    /// let z = Uncertain::new(0.0, 0.1).unwrap();
    /// let w = Uncertain::propagate_numeric([&z], Some([1e-5]), |[a]| Ok::<_, ()>(a + 1.0));
    /// assert!(w.is_ok());
    /// ```
    ///
    /// # See also
    /// [`Self::propagate`] for exact derivatives with dual numbers.
    ///
    /// Read more: [Finite difference](https://en.wikipedia.org/wiki/Finite_difference).
    ///
    /// # References
    /// Method: `docs/methods/numeric.md#Uncertain::propagate_numeric` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn propagate_numeric<const K: usize, E, F>(
        inputs: [&Self; K],
        steps: Option<[f64; K]>,
        mut f: F,
    ) -> Result<Self, NumericError<E>>
    where
        F: FnMut([f64; K]) -> Result<f64, E>,
    {
        let centre: [f64; K] = core::array::from_fn(|i| inputs.get(i).map_or(0.0, |u| u.nominal()));
        let mut hs: Vec<Option<f64>> = Vec::with_capacity(K);
        for (index, (u, &x)) in inputs.iter().zip(centre.iter()).enumerate() {
            if u.derivatives().len() == 0 {
                hs.push(None);
                continue;
            }
            let user = steps.as_ref().and_then(|s| s.get(index)).copied();
            let h = match user {
                Some(h) => h,
                None if x == 0.0 => return Err(NumericError::StepRequired { index }),
                None => Float::cbrt(f64::EPSILON) * x.abs(),
            };
            if !(h > 0.0 && h.is_finite()) {
                return Err(NumericError::InvalidStep { index });
            }
            hs.push(Some(h));
        }
        let value = f(centre).map_err(NumericError::Function)?;
        if !value.is_finite() {
            return Err(NumericError::NonFiniteResult {
                index: None,
                upper: false,
            });
        }
        let mut gradient: Vec<f64> = Vec::with_capacity(K);
        for (index, h) in hs.iter().enumerate() {
            let (Some(h), Some(&x)) = (h, centre.get(index)) else {
                gradient.push(0.0);
                continue;
            };
            let (lo, hi) = (x - h, x + h);
            let dist = hi - lo;
            if !(lo < x && x < hi && dist.is_finite()) {
                return Err(NumericError::InvalidStep { index });
            }
            let mut eval = |at: f64, upper: bool| -> Result<f64, NumericError<E>> {
                let mut p = centre;
                if let Some(slot) = p.get_mut(index) {
                    *slot = at;
                }
                let v = f(p).map_err(NumericError::Function)?;
                if v.is_finite() {
                    Ok(v)
                } else {
                    Err(NumericError::NonFiniteResult {
                        index: Some(index),
                        upper,
                    })
                }
            };
            let minus = eval(lo, false)?;
            let plus = eval(hi, true)?;
            let g = (plus - minus) / dist;
            if !g.is_finite() {
                return Err(NumericError::NonFiniteResult {
                    index: Some(index),
                    upper: true,
                });
            }
            gradient.push(g);
        }
        Ok(combine_gradient(&inputs, value, &gradient))
    }
}
