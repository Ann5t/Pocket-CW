use pocket_calc::{distribution::evaluate, math::dec, stats::*, *};
#[test]
fn weighted_quartiles() {
    let rows = vec![vec![d(2), d(2)], vec![d(3), ONE], vec![d(4), d(2)]];
    let s = summarize(&rows, false, true).unwrap();
    for (name, n) in [
        ("x̄", "3"),
        ("s²x", "1"),
        ("σ²x", "0.8"),
        ("n", "5"),
        ("Q1", "2"),
        ("Med", "3"),
        ("Q3", "4"),
    ] {
        assert_eq!(s.iter().find(|(k, _)| k == name).unwrap().1, dec(n));
    }
    let s = summarize(
        &[vec![ONE, d(5000000)], vec![d(2), d(5000000)]],
        false,
        true,
    )
    .unwrap();
    assert_eq!(s.iter().find(|(k, _)| k == "Med").unwrap().1, dec("1.5"));
    assert!(summarize(&[vec![d(3), -ONE]], false, true).is_err());
}
#[test]
fn seven_fits() {
    for kind in 0..7 {
        let f = |x: D| match kind {
            0 => d(2) * x + ONE,
            1 => x * x + d(2) * x + ONE,
            2 => d(2) + d(3) * x.ln(),
            3 => d(2) * (x / d(5)).exp(),
            4 => d(3) * d(2).pow(&x),
            5 => d(2) * x * x * x,
            _ => d(4) + d(5) / x,
        };
        let data = (1..=5).map(|i| vec![d(i), f(d(i))]).collect::<Vec<_>>();
        let fit = regression(&data, kind, false).unwrap();
        let x = dec("3.5");
        let y = f(x);
        assert!(
            (fit.estimate("ŷ", x).unwrap() - y).abs() < dec("1e-20"),
            "{kind} {fit:?}"
        );
        assert!(
            (fit.estimate("x̂", y).unwrap() - x).abs() < dec("1e-20"),
            "{kind} {fit:?}"
        );
    }
}
#[test]
fn seven_distributions() {
    for (k, args, want) in [
        (0, "3 5 0.5", "0.3125"),
        (1, "3 5 0.5", "0.8125"),
        (2, "36 35 2", "0.17603266338214974"),
        (3, "-1 1 0 1", "0.6826894921370859"),
        (4, "0.975 0 1", "1.959963984540054"),
        (5, "3 2", "0.1804470443154836"),
        (6, "3 2", "0.857123460498547"),
        (1, "499 1000 0.5", "0.4873874909108196"),
        (1, "0 0 0", "1"),
    ] {
        let v = evaluate(k, &args.split_whitespace().map(dec).collect::<Vec<_>>()).unwrap();
        assert!((v - dec(want)).abs() < dec("1e-13"), "{k}: {v}");
    }
    let tail = evaluate(3, &[d(6), d(7), ZERO, ONE]).unwrap();
    assert!((tail - dec("9.85307832493812e-10")).abs() < dec("1e-22"));
    for (k, s) in [
        (2, "0 0 -1"),
        (3, "1 -1 0 1"),
        (1, "1 3 2"),
        (5, "-1 3"),
        (4, "0.2 0 0"),
    ] {
        assert!(evaluate(k, &s.split_whitespace().map(dec).collect::<Vec<_>>()).is_err());
    }
}
