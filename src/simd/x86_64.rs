//! AVX2 kernels. Same operations, order and operand order as the scalar kernels; no FMA.
use crate::batch::kernel::{self, Lane, Op};
use core::arch::x86_64::{
    __m256, __m256d, _CMP_EQ_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_blendv_pd, _mm256_blendv_ps,
    _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_or_pd, _mm256_or_ps, _mm256_set1_pd, _mm256_set1_ps,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps, _mm256_xor_pd, _mm256_xor_ps,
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

macro_rules! avx2_kernels {
    (
        $t:ty, $w:expr, $v:ty, $nf:ident, $cb:ident, $cs:ident,
        load $load:ident, store $store:ident, set1 $set1:ident, add $add:ident,
        sub $sub:ident, mul $mul:ident, div $div:ident, or $or:ident, xor $xor:ident,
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
                $cmp::<_CMP_EQ_OQ>($x, $set1(0.0))
            };
        }

        /// Vector version of [`kernel::nominal_and_factors`].
        ///
        /// # Safety
        /// The CPU must support AVX2.
        #[target_feature(enable = "avx2")]
        #[cfg_attr(not(test), allow(dead_code))] // not every kernel is dispatched; see `mod.rs`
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
            let (one, neg_one, sign) = ($set1(1.0), $set1(-1.0), $set1(-0.0));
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
                        (q, $div(one, b), $xor($div(q, b), sign))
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
        /// The CPU must support AVX2.
        #[target_feature(enable = "avx2")]
        #[cfg_attr(not(test), allow(dead_code))] // not every kernel is dispatched; see `mod.rs`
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
                let (ma, mb): ($v, $v) = (zero!(ad), zero!(bd));
                let pa = $blend($mul(l, ad), z, ma);
                let pb = $blend($mul(r, bd), z, mb);
                st!(o.0, $add(pa, pb));
                st!(o.1, $blend(a_s, b_s, ma));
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
        /// The CPU must support AVX2.
        #[target_feature(enable = "avx2")]
        #[cfg_attr(not(test), allow(dead_code))] // not every kernel is dispatched; see `mod.rs`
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
                st!(s, $blend($add(old, term), old, skip));
            }
            kernel::covariance_step(dat, dbt, iat, ibt, st_);
        }
    };
}

avx2_kernels! {
    f64, 4, __m256d, nominal_and_factors_f64, combine_f64, covariance_step_f64,
    load _mm256_loadu_pd, store _mm256_storeu_pd, set1 _mm256_set1_pd, add _mm256_add_pd,
    sub _mm256_sub_pd, mul _mm256_mul_pd, div _mm256_div_pd, or _mm256_or_pd, xor _mm256_xor_pd,
    cmp _mm256_cmp_pd, blend _mm256_blendv_pd
}
avx2_kernels! {
    f32, 8, __m256, nominal_and_factors_f32, combine_f32, covariance_step_f32,
    load _mm256_loadu_ps, store _mm256_storeu_ps, set1 _mm256_set1_ps, add _mm256_add_ps,
    sub _mm256_sub_ps, mul _mm256_mul_ps, div _mm256_div_ps, or _mm256_or_ps, xor _mm256_xor_ps,
    cmp _mm256_cmp_ps, blend _mm256_blendv_ps
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;

    fn detected() -> bool {
        let ok = std::is_x86_feature_detected!("avx2");
        if !ok {
            let _ = std::io::Write::write_all(&mut std::io::stderr(), b"SKIPPED: no avx2\n");
        }
        ok
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    /// The number with exactly the bits of `set`.
    fn with_bits(set: &[u32]) -> u64 {
        set.iter().fold(0, |x, &b| x | (1_u64 << b))
    }

    #[test]
    fn split_keeps_every_element_once() {
        let s = [1_u8, 2, 3, 4, 5];
        assert_eq!(split(&s, 4), (&s[..4], &s[4..]));
        assert_eq!(split(&s, 0), (&[][..], &s[..]));
        assert_eq!(split(&s, 5), (&s[..], &[][..]));
        // A cut past the end gives all of the slice as the head and an empty tail.
        assert_eq!(split(&s, 6), (&s[..], &[][..]));
        assert_eq!(split::<u8>(&[], 0), (&[][..], &[][..]));
    }

    #[test]
    fn split_mut_keeps_every_element_once() {
        let mut s = [1_u8, 2, 3, 4, 5];
        let (h, t) = split_mut(&mut s, 4);
        assert_eq!((&*h, &*t), (&[1, 2, 3, 4][..], &[5][..]));
        h[0] = 9;
        t[0] = 8;
        assert_eq!(s, [9, 2, 3, 4, 8]);
        let (h, t) = split_mut(&mut s, 0);
        assert_eq!((h.len(), t.len()), (0, 5));
        let (h, t) = split_mut(&mut s, 5);
        assert_eq!((h.len(), t.len()), (5, 0));
        // A cut past the end gives all of the slice as the head and an empty tail.
        let (h, t) = split_mut(&mut s, 6);
        assert_eq!((&*h, t.len()), (&[9, 2, 3, 4, 8][..], 0));
    }

    #[test]
    fn detected_reports_the_cpu() {
        let available = std::is_x86_feature_detected!("avx2");
        if std::env::var_os("UNCERTAIN_TEST_DETECTION_CHILD").is_some() {
            assert_eq!(detected(), available);
            return;
        }
        // Capture the helper's notice, including when a runner masks AVX2 support.
        let runner =
            std::env::var("CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER").unwrap_or_default();
        let exe = std::env::current_exe().unwrap();
        let mut words = runner.split_whitespace();
        let mut child = match words.next() {
            Some(first) => {
                let mut command = std::process::Command::new(first);
                command.args(words).arg(exe);
                command
            }
            None => std::process::Command::new(exe),
        };
        let path = module_path!().split_once("::").map_or("", |(_, m)| m);
        let name = std::format!("{path}::detected_reports_the_cpu");
        let out = child
            .args([name.as_str(), "--exact", "--nocapture"])
            .env("UNCERTAIN_TEST_DETECTION_CHILD", "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{out:?}");
        assert!(stdout.contains("1 passed"), "{stdout}");
        assert_eq!(stdout.contains("SKIPPED: no avx2"), !available);
    }

    #[test]
    fn with_bits_treats_repeated_positions_as_a_set() {
        assert_eq!(with_bits(&[]), 0);
        assert_eq!(with_bits(&[0, 0]), 1);
        assert_eq!(with_bits(&[63, 0, 63, 0]), (1_u64 << 63) | 1);
    }

    /// xorshift64 with shifts 13, 7, 17 is linear over GF(2): each step is a symmetric
    /// difference of bit sets. The expected values below are those set operations, worked
    /// by hand. The seed makes all three steps have common bits, so an `|=` differs.
    #[test]
    fn rng_is_xorshift64_13_7_17() {
        // Seed 1: {0} -> {0, 13} -> {0, 6, 13} -> {0, 6, 13, 17, 23, 30}.
        assert_eq!(Rng(1).next(), with_bits(&[0, 6, 13, 17, 23, 30]));
        // Seed {0, 13, 20, 37}:
        // << 13 gives {0, 20, 26, 33, 37, 50} (13 is common);
        // >> 7 gives {0, 13, 19, 20, 30, 33, 37, 43, 50} (26 is common);
        // << 17 gives the set below (30, 37 and 50 are common).
        let mut r = Rng(with_bits(&[0, 13, 20, 37]));
        let want = with_bits(&[0, 13, 17, 19, 20, 33, 36, 43, 47, 54, 60]);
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
                            specials.get((x >> 8) as usize % specials.len()).copied().unwrap_or(0.0)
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
                    let [c0, c1, c2, c3, c4, c5]: [std::vec::Vec<T>; 6] =
                        core::array::from_fn(|i| col(v, i));
                    for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
                        let mut p = std::vec![std::vec![0.0; n]; 3];
                        let mut q = p.clone();
                        if let [a, b, z] = &mut p[..] {
                            // SAFETY: the caller checked AVX2 with `detected`.
                            unsafe { $nf(op, &c0, &c1, a, b, z) };
                        }
                        if let [a, b, z] = &mut q[..] {
                            kernel::nominal_and_factors(op, &c0, &c1, a, b, z);
                        }
                        for (x, y) in p.iter().zip(&q) {
                            assert_eq!(bits(x), bits(y), "factors {op:?} lanes {n}");
                        }
                    }
                    let lane = Lane { left: &c0, right: &c1, a_d: &c2, b_d: &c3, a_s: &c4, b_s: &c5 };
                    let (mut d1, mut s1) = (std::vec![0.0; n], std::vec![0.0; n]);
                    let (mut d2, mut s2) = (d1.clone(), s1.clone());
                    // SAFETY: the caller checked AVX2 with `detected`.
                    unsafe { $cb(&lane, &mut d1, &mut s1) };
                    kernel::combine(&lane, &mut d2, &mut s2);
                    assert_eq!((bits(&d1), bits(&s1)), (bits(&d2), bits(&s2)), "combine {n}");
                    let (mut m1, mut m2) = (c4.clone(), c4.clone());
                    // SAFETY: the caller checked AVX2 with `detected`.
                    unsafe { $cs(&c0, &c1, &c2, &c3, &mut m1) };
                    kernel::covariance_step(&c0, &c1, &c2, &c3, &mut m2);
                    assert_eq!(bits(&m1), bits(&m2), "covariance_step {n}");
                }

                #[test]
                fn random_and_special_lanes() {
                    if !detected() {
                        return;
                    }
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
