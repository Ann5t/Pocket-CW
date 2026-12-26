use pocket_calc::{equations::*, format::Prefs, math::dec, *};
fn poly(a: &[i64]) -> Vec<D> {
    a.iter().copied().map(d).collect()
}
#[test]
fn small_root_and_conjugates() {
    let xs = roots(&poly(&[1, 1_000_000_000, 1])).unwrap();
    assert!((xs[0].r + dec("1e-9")).abs() < dec("1e-26"));
    assert!((xs[0].r * xs[1].r - ONE).abs() < dec("1e-31"));
    for a in [
        &[1, 0, 0, 1][..],
        &[1, 0, 0, 0, 1],
        &[1, 0, 2, 0, 1],
        &[1, 0, -2, 0, -3],
        &[1, 4, 6, 4, 1],
        &[1, 0, 0, 0, -1],
        &[1, 7, 19, 13, 27],
    ] {
        let xs = roots(&poly(a)).unwrap_or_else(|err| panic!("{a:?} {err}"));
        assert_eq!(xs.len(), a.len() - 1);
        let sum = xs.iter().fold(Z::from(ZERO), |s, &v| s + v);
        assert!((sum.r + d(a[1])).abs() < dec("1e-20"));
        assert!(sum.i.abs() < dec("1e-20"))
    }
}
#[test]
fn constructed_polynomials() {
    let mut count = 0;
    for degree in 2..=4 {
        for k in 0..15 {
            let mut xs: Vec<_> = (0..degree)
                .map(|j| d((k * (2 * j + 3) + j * j) % 13 - 6))
                .collect();
            if k % 3 == 0 {
                xs[1] = xs[0]
            }
            let mut a = vec![ONE];
            for &v in &xs {
                let mut next = vec![ZERO; a.len() + 1];
                for (i, &c) in a.iter().enumerate() {
                    next[i] += c;
                    next[i + 1] -= v * c
                }
                a = next;
            }
            let got = roots(&a).unwrap_or_else(|e| panic!("{e} {xs:?}"));
            xs.sort_by(|x, y| y.partial_cmp(x).unwrap());
            for (v, x) in got.iter().zip(xs) {
                assert!(v.i.is_zero() && (v.r - x).abs() < dec("1e-24"), "{v:?} {x}")
            }
            count += 1;
        }
    }
    assert_eq!(count, 45);
}
#[test]
fn interval_signs_and_turning_points() {
    for (a, s, want) in [
        (&[1, 0, -1][..], "<", "-1 < x < 1"),
        (&[1, 0, -1], "≥", "x ≤ -1 或 1 ≤ x"),
        (&[1, 0, 0], "≤", "x = 0"),
        (&[1, 0, 0], ">", "x ≠ 0"),
        (&[1, 0, 0, 0, 1], "<", "无解"),
        (&[1, 0, 0, 0, 1], ">", "全体实数"),
        (&[1, 0, -5, 0, 4], "≤", "-2 ≤ x ≤ -1 或 1 ≤ x ≤ 2"),
    ] {
        assert_eq!(inequality(&poly(a), s, &Prefs::default()).unwrap(), want)
    }
    assert_eq!(
        extrema(&poly(&[1, -2, -3])).unwrap(),
        vec![(false, ONE, d(-4))]
    );
    assert!(extrema(&poly(&[1, 0, 0, 0])).unwrap().is_empty());
}
