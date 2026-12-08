//! NEON lane kernels with the scalar operation and operand order.
use crate::batch::kernel::{self, Lane, Op};
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vbslq_f32, vbslq_f64, vceqq_f32, vceqq_f64,
    vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64,
    vnegq_f32, vnegq_f64, vorrq_u32, vorrq_u64, vst1q_f32, vst1q_f64, vsubq_f32, vsubq_f64,
};

/// Splits at the last full vector; a short slice is all tail.
fn split<T>(s: &[T], n: usize) -> (&[T], &[T]) {
    s.split_at_checked(n).unwrap_or((s, &[]))
}

fn split_mut<T>(s: &mut [T], n: usize) -> (&mut [T], &mut [T]) {
    if n <= s.len() {
        s.split_at_mut(n)
    } else {
        (s, &mut [])
    }
}

macro_rules! neon_kernels {
    (
        $t:ty, $w:expr, $v:ty, $nf:ident, $cb:ident, $cs:ident,
        load $load:ident, store $store:ident, set1 $set1:ident, add $add:ident,
        sub $sub:ident, mul $mul:ident, div $div:ident, or $or:ident, neg $neg:ident,
        cmp $cmp:ident, blend $blend:ident
    ) => {
        macro_rules! ld {
            ($c:expr) => {
                // SAFETY: every chunk has exactly `$w` elements, the width of the load.
                unsafe { $load($c.as_ptr()) }
            };
        }
        macro_rules! st {
            ($c:expr, $x:expr) => {
                // SAFETY: every chunk has exactly `$w` elements, the width of the store.
                unsafe { $store($c.as_mut_ptr(), $x) }
            };
        }
        macro_rules! zero {
            ($x:expr) => {
                $cmp($x, $set1(0.0))
            };
        }

        /// Vector version of [`kernel::nominal_and_factors`].
        ///
        /// # Safety
        /// The CPU must support NEON.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $nf(
            op: Op,
            a_nom: &[$t],
            b_nom: &[$t],
            nom: &mut [$t],
            left: &mut [$t],
            right: &mut [$t],
        ) {
            let n = a_nom.len() / $w * $w;
            let ((ah, at), (bh, bt)) = (split(a_nom, n), split(b_nom, n));
            let ((nh, nt), (lh, lt), (rh, rt)) =
                (split_mut(nom, n), split_mut(left, n), split_mut(right, n));
            let (one, neg_one) = ($set1(1.0), $set1(-1.0));
            let lanes = ah.chunks_exact($w).zip(bh.chunks_exact($w));
            let outs = nh
                .chunks_exact_mut($w)
                .zip(lh.chunks_exact_mut($w))
                .zip(rh.chunks_exact_mut($w));
            for ((a, b), ((o, l), r)) in lanes.zip(outs) {
                let (a, b): ($v, $v) = (ld!(a), ld!(b));
                let (x, y, z) = match op {
                    Op::Add => ($add(a, b), one, one),
                    Op::Sub => ($sub(a, b), one, neg_one),
                    Op::Mul => ($mul(a, b), b, a),
                    Op::Div => {
                        let q = $div(a, b);
                        (q, $div(one, b), $neg($div(q, b)))
                    }
                };
                st!(o, x);
                st!(l, y);
                st!(r, z);
            }
            kernel::nominal_and_factors(op, at, bt, nt, lt, rt);
        }

        /// Vector version of [`kernel::combine`].
        ///
        /// # Safety
        /// The CPU must support NEON.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $cb(lane: &Lane<'_, $t>, out_d: &mut [$t], out_s: &mut [$t]) {
            let n = lane.left.len() / $w * $w;
            let (lh, lt) = split(lane.left, n);
            let (rh, rt) = split(lane.right, n);
            let (adh, adt) = split(lane.a_d, n);
            let (bdh, bdt) = split(lane.b_d, n);
            let (ash, ast) = split(lane.a_s, n);
            let (bsh, bst) = split(lane.b_s, n);
            let ((odh, odt), (osh, ost)) = (split_mut(out_d, n), split_mut(out_s, n));
            let z = $set1(0.0);
            let fs = lh.chunks_exact($w).zip(rh.chunks_exact($w));
            let ds = adh.chunks_exact($w).zip(bdh.chunks_exact($w));
            let ss = ash.chunks_exact($w).zip(bsh.chunks_exact($w));
            let os = odh.chunks_exact_mut($w).zip(osh.chunks_exact_mut($w));
            for (((f, d), s), o) in fs.zip(ds).zip(ss).zip(os) {
                let ((l, r), (ad, bd), (a_s, b_s)) = (
                    (ld!(f.0), ld!(f.1)),
                    (ld!(d.0), ld!(d.1)),
                    (ld!(s.0), ld!(s.1)),
                );
                let (ma, mb) = (zero!(ad), zero!(bd));
                let pa = $blend(ma, z, $mul(l, ad));
                let pb = $blend(mb, z, $mul(r, bd));
                st!(o.0, $add(pa, pb));
                st!(o.1, $blend(ma, b_s, a_s));
            }
            let tail = Lane {
                left: lt,
                right: rt,
                a_d: adt,
                b_d: bdt,
                a_s: ast,
                b_s: bst,
            };
            kernel::combine(&tail, odt, ost);
        }

        /// Vector version of [`kernel::covariance_step`].
        ///
        /// # Safety
        /// The CPU must support NEON.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $cs(da: &[$t], db: &[$t], ia: &[$t], ib: &[$t], sum: &mut [$t]) {
            let n = da.len() / $w * $w;
            let ((dah, dat), (dbh, dbt)) = (split(da, n), split(db, n));
            let ((iah, iat), (ibh, ibt)) = (split(ia, n), split(ib, n));
            let (sh, st_) = split_mut(sum, n);
            let one = $set1(1.0);
            let ds = dah.chunks_exact($w).zip(dbh.chunks_exact($w));
            let is = iah.chunks_exact($w).zip(ibh.chunks_exact($w));
            for (((a, b), (c, d)), s) in ds.zip(is).zip(sh.chunks_exact_mut($w)) {
                let ((da, db), (ia, ib)) = ((ld!(a), ld!(b)), (ld!(c), ld!(d)));
                let old: $v = ld!(s);
                let skip = $or(zero!(da), zero!(db));
                let term = $mul($div($mul(da, ia), one), $div($mul(db, ib), one));
                st!(s, $blend(skip, old, $add(old, term)));
            }
            kernel::covariance_step(dat, dbt, iat, ibt, st_);
        }
    };
}

neon_kernels! {
    f64, 2, float64x2_t, nominal_and_factors_f64, combine_f64, covariance_step_f64,
    load vld1q_f64, store vst1q_f64, set1 vdupq_n_f64, add vaddq_f64,
    sub vsubq_f64, mul vmulq_f64, div vdivq_f64, or vorrq_u64, neg vnegq_f64,
    cmp vceqq_f64, blend vbslq_f64
}

neon_kernels! {
    f32, 4, float32x4_t, nominal_and_factors_f32, combine_f32, covariance_step_f32,
    load vld1q_f32, store vst1q_f32, set1 vdupq_n_f32, add vaddq_f32,
    sub vsubq_f32, mul vmulq_f32, div vdivq_f32, or vorrq_u32, neg vnegq_f32,
    cmp vceqq_f32, blend vbslq_f32
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    #[test]
    fn split_keeps_every_element_once() {
        let s = [1_u8, 2, 3, 4, 5];
        let (head, tail): (&[u8], &[u8]) = (&[1, 2, 3, 4], &[5]);
        assert_eq!(split(&s, 4), (head, tail));
        assert_eq!(split(&s, 0), (&[][..], &s[..]));
        assert_eq!(split(&s, 5), (&s[..], &[][..]));
        // A cut past the end gives all of the slice as the head and an empty tail.
        assert_eq!(split(&s, 6), (&s[..], &[][..]));
    }

    #[test]
    fn split_mut_keeps_every_element_once() {
        let mut s = [1_u8, 2, 3, 4, 5];
        for (cut, at) in [(0, 0), (4, 4), (5, 5), (6, 5)] {
            let want = s;
            let (h, t) = split_mut(&mut s, cut);
            assert_eq!((h.len(), t.len()), (at, 5 - at), "cut {cut}");
            assert!(h.iter().chain(t.iter()).eq(want.iter()), "cut {cut}");
        }
    }

    /// xorshift64 with shifts 13, 7, 17 is linear over GF(2): each step is a symmetric
    /// difference of bit sets, worked by hand. The second seed has common bits in all
    /// three steps, so an `|=` differs.
    #[test]
    fn rng_is_xorshift64_13_7_17() {
        let bits = |set: &[u32]| set.iter().fold(0_u64, |x, &b| x | (1 << b));
        assert_eq!(Rng(1).next(), bits(&[0, 6, 13, 17, 23, 30]));
        let mut r = Rng(bits(&[0, 13, 20, 37]));
        let want = bits(&[0, 13, 17, 19, 20, 33, 36, 43, 47, 54, 60]);
        assert_eq!(r.next(), want);
        assert_eq!(r.0, want);
    }

    macro_rules! suite {
        ($m:ident, $t:ty, $from:expr, $nf:ident, $cb:ident, $cs:ident) => {
            mod $m {
                use super::*;
                type T = $t;

                fn lanes(count: usize, seed: u64) -> std::vec::Vec<[T; 6]> {
                    let mut rng = Rng(seed);
                    let specials: [T; 12] = [
                        0.0, -0.0, T::NAN, T::INFINITY, T::NEG_INFINITY, T::MAX, T::MIN,
                        T::from_bits(1), T::MIN_POSITIVE, 1.0, -1.0, 0.5,
                    ];
                    let from: fn(u64) -> T = $from;
                    let draw = |r: &mut Rng| {
                        let x = r.next();
                        if x % 5 == 0 {
                            specials.get((x >> 8) as usize % specials.len()).copied().unwrap_or_default()
                        } else {
                            from(r.next())
                        }
                    };
                    (0..count).map(|_| [(); 6].map(|()| draw(&mut rng))).collect()
                }

                fn col(v: &[[T; 6]], i: usize) -> std::vec::Vec<T> {
                    v.iter().map(|l| l.get(i).copied().unwrap_or_default()).collect()
                }

                fn bits(v: &[T]) -> std::vec::Vec<u64> {
                    v.iter().map(|x| u64::from(x.to_bits())).collect()
                }

                fn check(v: &[[T; 6]]) {
                    let n = v.len();
                    let c: [std::vec::Vec<T>; 6] = core::array::from_fn(|i| col(v, i));
                    for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
                        let mut p: [std::vec::Vec<T>; 3] = core::array::from_fn(|_| std::vec![0.0; n]);
                        let mut q = p.clone();
                        if let [a, b, z] = &mut p[..] {
                            // SAFETY: this module is compiled only with NEON enabled.
                            unsafe { $nf(op, &c[0], &c[1], a, b, z) };
                        }
                        if let [a, b, z] = &mut q[..] {
                            kernel::nominal_and_factors(op, &c[0], &c[1], a, b, z);
                        }
                        for (actual, expected) in p.iter().zip(&q) {
                            assert_eq!(bits(actual), bits(expected), "factors {op:?} lanes {n}");
                        }
                    }
                    let lane = Lane { left: &c[0], right: &c[1], a_d: &c[2], b_d: &c[3], a_s: &c[4], b_s: &c[5] };
                    let (mut d1, mut s1) = (std::vec![0.0; n], std::vec![0.0; n]);
                    let (mut d2, mut s2) = (d1.clone(), s1.clone());
                    // SAFETY: this module is compiled only with NEON enabled.
                    unsafe { $cb(&lane, &mut d1, &mut s1) };
                    kernel::combine(&lane, &mut d2, &mut s2);
                    assert_eq!((bits(&d1), bits(&s1)), (bits(&d2), bits(&s2)), "combine {n}");
                    let (mut m1, mut m2) = (c[4].clone(), c[4].clone());
                    // SAFETY: this module is compiled only with NEON enabled.
                    unsafe { $cs(&c[0], &c[1], &c[2], &c[3], &mut m1) };
                    kernel::covariance_step(&c[0], &c[1], &c[2], &c[3], &mut m2);
                    assert_eq!(bits(&m1), bits(&m2), "covariance_step {n}");
                }

                #[test]
                fn random_and_special_lanes() {
                    check(&lanes(100_000, 0x9E37_79B9_7F4A_7C15));
                    let all = lanes(17, 7);
                    for n in 1..=17 {
                        check(all.get(..n).unwrap_or_default());
                    }
                }
            }
        };
    }

    suite!(
        f64s,
        f64,
        f64::from_bits,
        nominal_and_factors_f64,
        combine_f64,
        covariance_step_f64
    );
    suite!(
        f32s,
        f32,
        |x| f32::from_bits(u32::try_from(x & 0xFFFF_FFFF).unwrap_or(0)),
        nominal_and_factors_f32,
        combine_f32,
        covariance_step_f32
    );
}
