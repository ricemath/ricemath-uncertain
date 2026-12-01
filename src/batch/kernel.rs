//! Scalar lane kernels: element-wise over equal-length slices. They are the reference
//! that vector kernels must match bit for bit.
use crate::math::{Float, k};

/// The four arithmetic operators of the batch API.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

/// Nominal value and the two derivative factors of `op`, as the `ops!` block of `fixed.rs`.
pub(crate) fn nominal_and_factors<T: Float>(
    op: Op,
    a_nom: &[T],
    b_nom: &[T],
    nom: &mut [T],
    left: &mut [T],
    right: &mut [T],
) {
    let lanes = a_nom.iter().zip(b_nom).zip(nom).zip(left).zip(right);
    for ((((&a, &b), nom), left), right) in lanes {
        (*nom, *left, *right) = match op {
            Op::Add => (a + b, k(1.0), k(1.0)),
            Op::Sub => (a - b, k(1.0), k(-1.0)),
            Op::Mul => (a * b, b, a),
            Op::Div => {
                let q = a / b;
                (q, k::<T>(1.0) / b, -(q / b))
            }
        };
    }
}

/// Inputs of [`combine`] for one input index.
pub(crate) struct Lane<'a, T> {
    pub(crate) left: &'a [T],
    pub(crate) right: &'a [T],
    pub(crate) a_d: &'a [T],
    pub(crate) b_d: &'a [T],
    pub(crate) a_s: &'a [T],
    pub(crate) b_s: &'a [T],
}

/// One input index of `UncertainN::combine` for every lane.
pub(crate) fn combine<T: Float>(lane: &Lane<'_, T>, out_d: &mut [T], out_s: &mut [T]) {
    let part = |factor: T, d: T| if d == k(0.0) { k(0.0) } else { factor * d };
    let factors = lane.left.iter().zip(lane.right);
    let inputs = lane.a_d.iter().zip(lane.b_d);
    let sigmas = lane.a_s.iter().zip(lane.b_s);
    let outputs = out_d.iter_mut().zip(out_s);
    for (((f, i), s), o) in factors.zip(inputs).zip(sigmas).zip(outputs) {
        let ((&l, &r), (&ad, &bd), (&a_sigma, &b_sigma)) = (f, i, s);
        *o.0 = part(l, ad) + part(r, bd);
        *o.1 = if ad == k(0.0) { b_sigma } else { a_sigma };
    }
}

/// One input index of `scaled_covariance` with `sa = sb = 1`.
pub(crate) fn covariance_step<T: Float>(da: &[T], db: &[T], ia: &[T], ib: &[T], sum: &mut [T]) {
    let inputs = da.iter().zip(db).zip(ia.iter().zip(ib));
    for (((&da, &db), (&ia, &ib)), sum) in inputs.zip(sum) {
        if !(da == k(0.0) || db == k(0.0)) {
            *sum = *sum + (da * ia / k(1.0)) * (db * ib / k(1.0));
        }
    }
}
