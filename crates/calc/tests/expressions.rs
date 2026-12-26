use pocket_calc::{
    editor::tokens,
    engine::{Context, base_text},
    linear::{matrix, simultaneous, vector},
    math::dec,
    *,
};
#[test]
fn precedence_and_domain() {
    let e = Context::default();
    for (s, r) in [
        ("6 ÷ 2 ( 1 + 2 )", 1),
        ("(-) 2 ²", -4),
        ("( (-) 2 ) ²", 4),
        ("4 sin( 3 0 ) ( 3 0 + 1 0 × 3 )", 120),
        ("5 nPr 2", 20),
        ("5 nCr 2", 10),
        ("2 . 5 4 cm→in", 1),
        ("3 2 °F→°C", 0),
        ("const:c", 299792458),
        ("sum( x ² , 1 , 4 )", 30),
        ("product( x , 1 , 4 )", 24),
    ] {
        let y = e
            .scalar(&tokens(s))
            .unwrap_or_else(|err| panic!("{s}: {err}"));
        assert!((y - d(r)).abs() < dec("1e-30"), "{s}: {y}");
    }
    for (s, r) in [
        ("1 ÷ ( 0 . 1 + 0 . 2 − 0 . 3 )", MATH),
        ("1 ÷ cos( 9 0 )", MATH),
        ("1 . 2 . 3", SYNTAX),
        ("1 +", SYNTAX),
        ("1 ÷ 0", MATH),
        ("0 ^ 0", MATH),
        ("1 0 ^ 1 0 0", MATH),
    ] {
        assert_eq!(e.scalar(&tokens(s)), Err(r), "{s}")
    }
    assert_eq!(
        catalog::CONSTANTS.iter().map(|g| g.1.len()).sum::<usize>(),
        47
    );
    assert!(e.verify(&tokens("1 ÷ 3 < 2 ÷ 3 ≤ 1")).unwrap())
}
#[test]
fn transactional_ans_and_definitions() {
    let mut e = Context::default();
    e.execute(&tokens("5 →C : C + 2")).unwrap();
    assert_eq!(e.ans.real(), Ok(d(7)));
    assert_eq!(e.scalar(&tokens("C")), Ok(d(5)));
    assert_eq!(e.execute(&tokens("8 →C : 1 ÷ 0")), Err(MATH));
    assert_eq!(e.scalar(&tokens("C")), Ok(d(5)));
    assert_eq!(e.scalar(&tokens("E")), Ok(ZERO));
    assert_eq!(e.ans.real(), Ok(d(7)));
    e.define(0, tokens("x ² + 1")).unwrap();
    e.define(1, tokens("f( x ) × 2 − x")).unwrap();
    assert_eq!(e.scalar(&tokens("g( 3 )")), Ok(d(17)));
    assert_eq!(e.define(0, tokens("g( x )")), Err("循环引用"));
    e.execute(&tokens("integral( x , 0 , 1 )")).unwrap();
    assert!((e.ans.real().unwrap() - dec("0.5")).abs() < dec("1e-30"));
    e.execute(&tokens("Ans × 2")).unwrap();
    assert!((e.ans.real().unwrap() - ONE).abs() < dec("1e-30"));
}
#[test]
fn oscillatory_and_derivative() {
    let mut e = Context::default();
    e.prefs.angle = Angle::Radian;
    assert_eq!(e.scalar(&tokens("diff( x , 1 0 ^ 1 2 )")), Ok(ONE));
    assert_eq!(
        e.scalar(&tokens("integral( cos( 5 1 2 π x ) , 0 , 1 )")),
        Ok(ZERO)
    );
}
#[test]
fn bases() {
    let mut e = Context {
        base: 16,
        ..Context::default()
    };
    assert_eq!(e.scalar(&tokens("F F F F F F F F")), Ok(-ONE));
    assert_eq!(base_text(-ONE, 2).unwrap(), "1".repeat(32));
    assert_eq!(base_text(-ONE, 8).unwrap(), "37777777777");
    e.base = 10;
    assert_eq!(e.scalar(&tokens("Not( 0 )")), Ok(-ONE));
    assert_eq!(e.scalar(&tokens("5 ÷ 2 × 3")), Ok(d(6)));
}
#[test]
fn linear_algebra() {
    let a = vec![vec![d(2), ONE, d(5)], vec![ONE, -ONE, ONE]];
    assert_eq!(simultaneous(a).unwrap(), vec![d(2), ONE]);
    assert_eq!(
        simultaneous(vec![vec![ONE, ONE, d(5)], vec![d(2), d(2), d(10)]]),
        Err("无穷多解")
    );
    assert_eq!(
        simultaneous(vec![vec![ONE, ONE, d(5)], vec![d(2), d(2), d(9)]]),
        Err("无解")
    );
    let mut e = Context::default();
    e.set(
        "MatA",
        matrix(vec![vec![d(2), ONE], vec![ONE, d(2)]], false).unwrap(),
    );
    assert_eq!(e.scalar(&tokens("Det( MatA )")), Ok(d(3)));
    e.set("VctA", vector(vec![d(3), d(4)]).unwrap());
    e.set("VctB", vector(vec![-d(4), d(3)]).unwrap());
    assert_eq!(e.scalar(&tokens("Abs( VctA )")), Ok(d(5)));
    assert_eq!(e.scalar(&tokens("VctA • VctB")), Ok(ZERO));
    assert!((e.scalar(&tokens("Angle( VctA , VctB )")).unwrap() - d(90)).abs() < dec("1e-30"));
    assert_eq!(
        e.calculate(&tokens("VctA × VctB")).unwrap(),
        vector(vec![ZERO, ZERO, d(25)]).unwrap().into()
    );
}
