use pocket_calc::{
    calculus::*,
    editor::*,
    format::{Mode, Precision, Prefs, real},
    math::{dec, ratio},
    *,
};
#[test]
fn templates_use_distinct_slots() {
    let mut e = Editor::default();
    for s in ["5", "3", "2", "exp", "(-)", "9"] {
        e.insert(s).unwrap()
    }
    e.horizontal(true);
    e.insert("×").unwrap();
    e.insert("2").unwrap();
    assert_eq!(e.text(), "532×10^(−9)×2");
    let mut e = Editor::default();
    e.insert("1").unwrap();
    e.insert("frac").unwrap();
    e.insert("frac").unwrap();
    e.insert("2").unwrap();
    e.vertical(false);
    e.insert("3").unwrap();
    assert_eq!(e.text(), "(1)/((2)/(3))");
    e.undo();
    assert_eq!(e.text(), "(1)/((2)/())");
    e.undo();
    assert!(e.valid());
}
#[test]
fn decimal_display() {
    for (x, v) in [
        ("1e-9", "1×10⁻⁹"),
        ("1.064e-6", "1.064×10⁻⁶"),
        ("0", "0"),
        ("9.9999999998", "10"),
        ("1.2345678945", "1.234567895"),
        ("-345", "-345"),
    ] {
        assert_eq!(real(dec(x), &Prefs::default(), Mode::Decimal).unwrap(), v);
    }
    let mut p = Prefs::default();
    assert_eq!(ratio(ONE / d(3), 999), Some((1, 3)));
    for (x, v) in [
        (d(5) / d(6), "5/6"),
        (PI / d(2), "π/2"),
        (d(2).sqrt() / d(2), "√2/2"),
        (d(8).sqrt(), "2√2"),
    ] {
        assert_eq!(real(x, &p, Mode::Standard).unwrap(), v);
    }
    p.precision = Precision::Fix(3);
    assert_eq!(real(ONE / d(6), &p, Mode::Decimal).unwrap(), "0.167");
    p.precision = Precision::Sci(3);
    assert_eq!(real(ONE / d(6), &p, Mode::Decimal).unwrap(), "1.67×10⁻¹");
}
#[test]
fn domains_and_complex() {
    assert_eq!(Angle::Degree.trig("cos", d(90)).unwrap(), ZERO);
    assert!(Angle::Degree.trig("tan", d(90)).is_err());
    assert!(Angle::Degree.trig("asin", d(2)).is_err());
    assert_eq!(dec("0.1") + dec("0.2") - dec("0.3"), ZERO);
    assert_eq!(Z::from(-ONE).root(d(2), true).unwrap(), Z::new(ZERO, ONE));
    assert_eq!(Z::from(d(-8)).root(d(3), false).unwrap().r, d(-2));
    assert_eq!(d(-1).to_i64(), Some(-1));
    assert_eq!(limit(dec("1e100")), Err(MATH));
}
#[test]
fn real_calculus() {
    let tol = dec("1e-12");
    assert!((integral(|x| Ok(x * x), ZERO, d(3), tol).unwrap() - d(9)).abs() < dec("1e-30"));
    assert!((integral(|x| Ok(x.sin()), ZERO, PI, tol).unwrap() - d(2)).abs() < dec("1e-15"));
    assert!(derivative(|x| Ok(x.abs()), ZERO, tol).is_err());
    assert_eq!(derivative(Ok, dec("1e12"), tol).unwrap(), ONE);
    assert_eq!(derivative(|x| Ok(x * x * x), d(4), tol).unwrap(), d(48));
}
#[test]
fn normalize_mixed_precision_inputs() {
    for s in ["3", "7.2", "999999999.999999999", "1.000000000000001"] {
        let x = dec(s);
        assert!((d(1) / x * x - ONE).abs() < dec("1e-36"));
        assert_eq!(d(1) / x, ONE / x);
    }
}
