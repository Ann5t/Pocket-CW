//! Black-box regressions. Drive the same keys used by the two mobile shells.
use pocket_calc::{
    app::Calculator,
    catalog::constant,
    math::{dec, near},
    *,
};

fn enter(c: &mut Calculator, seq: &str) {
    for key in seq.split_whitespace() {
        if key.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            for b in key.as_bytes() {
                c.press(&(*b as char).to_string());
            }
        } else {
            c.press(key);
        }
    }
}

fn check(seq: &str, expected: &str) {
    let mut c = Calculator::default();
    enter(&mut c, seq);
    assert_eq!(
        c.output(),
        expected,
        "{seq} in {} {}",
        c.title(),
        c.ed.text()
    );
}

#[test]
fn quantities_keep_their_exponents() {
    assert!(near(
        constant("ℏ").unwrap() * d(2) * PI,
        constant("h").unwrap(),
        dec("1e-36")
    ));
    check("▤ ▲ ▲ ▲ ▲ OK OK ▼ OK EXE", "1.054571818×10⁻³⁴");
    for n in [39, 40, 41, 45, 80, 99] {
        check(
            &format!("1{} EXE", "0".repeat(n)),
            &format!("1×10{}", format::superscript(n as i64)),
        );
    }
    check(&format!("1{} EXE", "0".repeat(100)), MATH);
}

#[test]
fn dedicated_power_of_ten_is_multiplication() {
    for t in ["×10ⁿ", "× 10 □ⁿ"] {
        check(&format!("6 ÷ 2 {t} 3 EXE"), "3000");
        check(&format!("6 ÷ 2 {t} (−) 3 EXE"), "3/1000");
        check(&format!("6 ÷ ( 2 {t} 3 ▶ ) EXE"), "3/1000");
        check(&format!("2 {t} 2 ▶ □² EXE"), "20000");
    }
}

#[test]
fn ranges_and_representation() {
    check("200 ⇧ − 100 EXE", MATH);
    check("▤ OK ▼ ▼ OK 𝑥 ▼ 1 ▲ 1000000 EXE", "5.000005×10¹¹");
    check("99 √ 999 EXE", "3129.089165");
    check("☷ OK ▼ OK ▼ OK AC ⇧ ÷ sin 𝑥 ) ▶ ⇧ 7 ▤₋ 2 EXE", "0");
    check("▤ ▼ ▼ ▼ ▼ OK OK 230.3 ) EXE", MATH);
    check("▤ ▼ ▼ ▼ ▼ OK ▼ ▼ ▼ ▼ ▼ OK 0.99999999999 ) EXE", MATH);
    check("⌂ ▼ ▼ ▶ OK ⇧ 9 □ⁿ 9999999999 EXE", "-i");
    check("⌂ ▼ ▼ ▶ OK ⇧ 9 □ⁿ 10000000000 EXE", MATH);
    check("⌂ ▼ ▼ ▶ ▶ OK 格式 1 ⇧ 3 + 1 EXE", "00000020");
}

#[test]
fn do_not_erase_small_slopes_or_snap_near_a_quarter_turn() {
    let tiny = dec("1e-38");
    assert!(near(
        calculus::derivative(|x| Ok(tiny * x), ONE, dec("1e-16")).unwrap(),
        tiny,
        dec("1e-25")
    ));
    check("tan 90.00009 ) EXE", "-636619.7724");
    check("▤ ▼ ▼ ▼ OK ▼ ▼ ▼ ▼ OK (−) 2 ⇧ ) 45 ) EXE", MATH);
    check("2036162 EXE 格式 ▼ ▼ OK", "2×(1018081)");
    check("5.5 ▤ OK ▼ ▼ ▼ OK 2 EXE", "2   余数=1.5");
    check("5.5 ▤ OK ▼ ▼ ▼ OK 2 EXE AC ⇧ 格式 EXE", "2");
    check("☷ OK OK ▼ ▼ OK AC 5 ▤ ▲ ▲ ▲ OK OK ▼ OK EXE", "1.968503937");
}

#[test]
fn catalogue_reference_digits() {
    // CODATA 2018, rounded to the ten displayed digits. Compare numeric
    // readings rather than using the conversion factors from the engine.
    let expected = [
        ("h", "6.62607015e-34"),
        ("ℏ", "1.054571818e-34"),
        ("c", "299792458"),
        ("ε₀", "8.854187813e-12"),
        ("μ₀", "0.000001256637062"),
        ("Z₀", "376.7303137"),
        ("G", "6.6743e-11"),
        ("lP", "1.616255e-35"),
        ("tP", "5.391247e-44"),
        ("μN", "5.050783746e-27"),
        ("μB", "9.274010078e-24"),
        ("e", "1.602176634e-19"),
        ("Φ₀", "2.067833848e-15"),
        ("G₀", "0.0000774809173"),
        ("KJ", "483597848400000"),
        ("RK", "25812.80746"),
        ("mp", "1.672621924e-27"),
        ("mn", "1.674927498e-27"),
        ("me", "9.109383702e-31"),
        ("mμ", "1.883531627e-28"),
        ("a₀", "5.291772109e-11"),
        ("α", "0.007297352569"),
        ("re", "2.817940326e-15"),
        ("λC", "2.426310239e-12"),
        ("γp", "267522187.4"),
        ("λCp", "1.321409855e-15"),
        ("λCn", "1.319590906e-15"),
        ("R∞", "10973731.57"),
        ("μp", "1.410606797e-26"),
        ("μe", "-9.284764704e-24"),
        ("μn", "-9.6623651e-27"),
        ("μμ", "-4.4904483e-26"),
        ("mu", "1.660539067e-27"),
        ("F", "96485.33212"),
        ("NA", "6.02214076e+23"),
        ("k", "1.380649e-23"),
        ("Vm", "0.02241396955"),
        ("R", "8.314462618"),
        ("c₁", "3.741771852e-16"),
        ("c₂", "0.01438776878"),
        ("σ", "5.670374419e-8"),
        ("gn", "9.80665"),
        ("atm", "101325"),
        ("RK-90", "25812.807"),
        ("KJ-90", "483597900000000"),
        ("t", "273.15"),
        ("mτ", "3.16754e-27"),
    ];
    assert_eq!(
        expected.len(),
        catalog::CONSTANTS
            .iter()
            .map(|(_, s)| s.len())
            .sum::<usize>()
    );
    for (name, value) in expected {
        let rounded = format::round_result(constant(name).unwrap(), format::Precision::Norm1);
        assert!(
            near(rounded, dec(value), dec("1e-25")),
            "{name}: {rounded} vs {value}"
        );
    }
}

#[test]
fn engineering_mode_keeps_a_prefix_until_exit() {
    let mut c = Calculator::default();
    enter(&mut c, "☷ OK ▼ ▼ ▼ OK ▲ OK AC 1024000 EXE 格式 ▼ ▼ ▼ OK");
    for (key, value) in [
        ("", "1024k"),
        ("▶", "1024000"),
        ("◀", "1024k"),
        ("9", "1024k"),
        ("↶", "1024k"),
        ("2 + 2 EXE", "4"),
    ] {
        enter(&mut c, key);
        assert_eq!(c.output(), value, "{key}");
    }
}

#[test]
fn verification_chains_and_ans() {
    for (input, expected) in [
        ("5 ▤ OK ▲ OK 6 ▤ OK ▲ ▲ OK 4", SYNTAX),
        ("4 ▤ OK ▼ ▼ ▼ OK 6 ▤ OK ▼ OK 8", SYNTAX),
        ("1 ▤ OK ▲ OK 1 ▤ OK ▼ ▼ ▼ OK 1 + 1", "True"),
        ("2 + 3 ▤ OK OK 5 ▤ OK ▼ OK 2 + 5 ▤ OK OK 8", "False"),
        ("2 + 3 ▤ OK OK 5 ▤ OK ▼ OK 2 + 5 ▤ OK OK 7", "True"),
        ("2 ▤ OK OK 3", "False"),
    ] {
        check(&format!("••• ▼ ▼ OK {input} EXE"), expected);
    }
    for (x, rhs) in [(2, 1), (3, 0)] {
        check(
            &format!("73 EXE ••• ▼ ▼ OK 2 ▤ OK OK {x} EXE ••• ▼ ▼ OK ⇧ 格式 EXE"),
            &rhs.to_string(),
        );
    }
    let mut c = Calculator::default();
    enter(&mut c, "••• ▼ ▼ OK 4 √ 9 ▶ ▤ OK OK 12 EXE ▤ OK OK");
    assert_eq!(c.ed.text(), "12=");
    enter(&mut c, "12 EXE ⌂ OK");
    assert!(c.verify);
    enter(&mut c, "⌂ ▼ ▼ ▶ OK");
    assert!(!c.verify);
    check("⌂ ▼ ▼ ▶ OK ••• ▼ OK ⇧ 9 ▤ OK ▲ OK ⇧ 9 EXE", MATH);
    check("⌂ ▼ ▼ ▶ OK ••• ▼ OK ⇧ 9 ▤ OK ▼ ▼ ▼ OK ⇧ 9 EXE", MATH);
}

#[test]
fn store_complex_values_and_execute_one_statement_at_a_time() {
    for keys in [
        "1 + 2 ⇧ 9 EXE 变 OK OK",
        "1 + 2 ⇧ 9 ▤ ▲ ▲ OK ▼ OK EXE",
        "变 1 + 2 ⇧ 9 EXE ↶",
    ] {
        check(&format!("⌂ ▼ ▼ ▶ OK {keys} AC ⇧ 4 EXE"), "1+2i");
        check(&format!("⌂ ▼ ▼ ▶ OK {keys} ⌂ ▲ ▲ ◀ OK ⇧ 4 − ⇧ 4 EXE"), MATH);
    }
    check(
        "1 ▤ ▲ ▲ OK ▼ OK ▤ ▲ ▲ OK OK 2 ▤ ▲ ▲ OK ▼ OK EXE AC ⇧ 4 EXE",
        "1",
    );
    check(
        "1 ▤ ▲ ▲ OK ▼ OK ▤ ▲ ▲ OK OK 2 ▤ ▲ ▲ OK ▼ OK EXE EXE AC ⇧ 4 EXE",
        "2",
    );
    let mut c = Calculator::default();
    enter(&mut c, "1 + 2 ▤ ▲ ▲ OK OK 1 ÷ 0 EXE");
    assert_eq!(c.output(), "3");
    let mut c = Calculator::restore(&c.save());
    c.press("EXE");
    assert_eq!(c.output(), MATH);
    assert_eq!(c.ctx.ans.real(), Ok(d(3)));
}

#[test]
fn solver_and_ratio() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ ▶ ▶ OK ▼ ▼ OK 变 ▶ 4 EXE ↶ 𝑥 □² − ⇧ 5 ▤₋ 2 ▶ ⇧ ( 0 EXE OK 1 EXE EXE",
    );
    assert_eq!(c.output(), "1.414213562");
    assert_eq!(c.ctx.get("B").unwrap().real(), Ok(d(4)));
    c.press("EXE");
    assert_eq!(c.ed.text(), "x²−(B)/(2)=0");
    let mut no_root = Calculator::default();
    enter(
        &mut no_root,
        "⌂ ▼ ▶ ▶ OK ▼ ▼ OK 𝑥 □² + 1 ⇧ ( 0 EXE 1 EXE EXE",
    );
    assert_eq!(no_root.title(), "尚未收敛");
    enter(&mut no_root, "OK");
    assert_eq!(no_root.title(), "尚未收敛");
    enter(&mut no_root, "▼ OK");
    assert_eq!(no_root.ed.text(), "x²+1=0");
    for entry in ["OK", "▼ OK"] {
        for xyz in ["0 EXE 8 EXE 12", "3 EXE 0 EXE 12", "3 EXE 8 EXE 0"] {
            check(&format!("⌂ ▼ ▼ ▼ ▶ ▶ OK {entry} {xyz} EXE EXE"), MATH);
        }
    }
    check(
        "⌂ ▼ ▶ ▶ OK ▼ OK OK 2 EXE 3 EXE 4 EXE EXE 格式 ▼ OK",
        "√2∠122.0277601",
    );
}

#[test]
fn manual_edit_sequences() {
    check("1 + 7 ▤₋ 6 ◀ ◀ ⇧ ⌫ √ EXE", "(6+√42)/6");
    for exit in ["OK", "AC", "↶"] {
        check(&format!("14 ÷ 0 × 2 EXE {exit} ◀ 1 EXE"), "14/5");
    }
    for (mode, frac) in [("", "234 ▤₋ 678"), ("☷ OK OK ▼ ▼ OK AC", "234 ▤₋ 678")] {
        for (factor, result) in [("", "117/339"), ("3", "78/226")] {
            check(
                &format!("{mode} ••• ▼ OK ▼ OK AC {frac} EXE ▤ OK ▼ ▼ ▼ ▼ OK {factor} EXE"),
                result,
            );
        }
    }
    let mut c = Calculator::default();
    enter(&mut c, "6 ÷ 2 ( 1 + 2 ) EXE");
    assert_eq!(c.ed.text(), "6÷(2(1+2))");
    enter(&mut c, "AC 6 ÷ 2 ⇧ 7 EXE");
    assert_eq!(c.ed.text(), "6÷(2π)");
    enter(&mut c, "AC 6 ÷ ( 2 × 3 ) EXE");
    assert_eq!(c.ed.text(), "6÷(2×3)");
}

#[test]
fn linear_and_menu_keys() {
    let linear = "☷ OK OK ▼ ▼ OK AC";
    check(&format!("{linear} 5 ⇧ √ 32 ) EXE"), "2");
    check(&format!("{linear} 2 □ⁿ 2 ) + 1 EXE"), "5");
    check(&format!("{linear} 6 ÷ 2 ×10ⁿ 3 ) EXE"), "3000");
    let mut c = Calculator::default();
    enter(&mut c, "☷ ▶");
    assert_eq!(c.title(), "计算设置");
    c.press("◀");
    assert_eq!(c.title(), "设置");
    enter(&mut c, "AC 2 + 2 EXE 3 + 3 EXE ⌂ ↶ ▲");
    assert_ne!(c.output(), "4");
}

#[test]
fn menus_and_shortcuts_obey_application_limits() {
    let mut c = Calculator::default();
    enter(&mut c, "☷ OK OK ▼ ▼ OK AC logₐ ⇧ 9");
    assert!(c.ed.empty());
    enter(&mut c, "⌂ ▼ ▼ ▶ OK ⇧ ÷ ⇧ ×");
    assert!(c.ed.empty());
    enter(&mut c, "▤ ▼ OK");
    assert_eq!(c.menus.last().unwrap().items.len(), 2);
    let mut c = Calculator::default();
    enter(&mut c, "⌂ ▼ ▶ ▶ OK ▼ ▼ OK 𝑥 ▤ OK OK 1 EXE 2 EXE OK");
    assert_eq!(c.output(), "1");
    let mut c = Calculator::default();
    enter(&mut c, "⌂ ▼ ▼ OK OK OK f(x)");
    assert_eq!(c.menus.last().unwrap().items.len(), 2);
}

#[test]
fn stats_wraps_after_last_input_and_remembers_rows() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▶ OK ▼ OK 170 EXE 179 EXE 173 EXE ▼ ▶ 66 EXE 75 EXE 68 EXE",
    );
    assert_eq!(c.cell_text(0, 1), "66");
    enter(&mut c, "↶ OK");
    assert_eq!(c.cell_text(2, 1), "68");
    enter(&mut c, "⌂ OK ▼ OK OK ▼ ▼ OK OK ••• ▼ ▼ ▼ OK");
    assert_eq!(c.title(), "选择回归类型");
    enter(&mut c, "▼ OK");
    assert_eq!(c.title(), "统计计算");
    enter(&mut c, "AC ↶");
    assert_eq!(c.cell_text(1, 1), "75");
    enter(&mut c, "↶ ▲ OK");
    assert_eq!(c.cell_text(0, 0), "");
    assert_eq!(c.title(), "单变量统计");
    enter(&mut c, "••• ▼ OK");
    assert_eq!(c.title(), "频数");
    enter(&mut c, "▲ OK");
    assert_eq!(c.grid.as_ref().unwrap().cols.len(), 2, "{}", c.title());
    enter(&mut c, "1 EXE 2 EXE ▼ ▶ 3 EXE 4 EXE ↶ OK");
    assert_eq!(
        c.cell_text(1, 1),
        "4",
        "{} {} {:?}",
        c.title(),
        c.output(),
        c.grid
    );
}

#[test]
fn list_follows_distribution_types_and_parameters_outlive_list() {
    let mut c = Calculator::default();
    enter(&mut c, "⌂ ▶ ▶ OK ▼ OK OK 2 EXE 3 EXE 4 EXE 5 EXE ↶ OK");
    assert_eq!(c.cell_text(3, 0), "5");
    enter(&mut c, "↶ ↶ OK OK OK 5 EXE 0.5 EXE OK");
    assert_eq!(c.cell_text(1, 1), "0.3125");
    enter(&mut c, "⌂ OK ▼ OK OK");
    assert_eq!(c.cell_text(0, 0), "2");
    enter(&mut c, "⌂ ◀ ◀ OK ⌂ ▶ ▶ OK OK OK");
    assert_eq!(c.cell_text(0, 0), "");
    enter(&mut c, "1 EXE OK");
    assert_eq!(c.cell_text(0, 0), "5");
    assert_eq!(c.cell_text(0, 1), "0.5");
    for p in [ZERO, ONE] {
        assert!(distribution::validate(4, "区域", p).is_ok());
        assert_eq!(distribution::evaluate(4, &[p, ZERO, ONE]), Err(MATH));
    }
}

#[test]
fn sheet_rounds_constants_and_refreshes_only_on_recalculation_or_edit() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ OK 12345678915 EXE ⇧ ( ⇧ 4 1 − 1234567891 × 10 EXE",
    );
    assert_eq!(c.cell_value(0, 0), Ok(Some(d(12345678920))));
    assert_eq!(c.cell_text(1, 0), "10");
    enter(&mut c, "⇧ ( sin 30 ) EXE ☷ OK ▼ OK ▼ OK AC");
    assert_eq!(c.cell_text(2, 0), "0.5");
    let mut c = Calculator::restore(&c.save());
    assert_eq!(c.cell_text(2, 0), "0.5");
    enter(&mut c, "••• ▼ ▼ ▼ ▼ ▼ OK");
    assert_eq!(c.cell_text(2, 0), "-0.9880316241");
}

#[test]
fn sheet_relative_paste_and_fill_examples() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ OK 7 × 5 EXE 7 × 6 EXE ⇧ 4 2 + 7 EXE ⇧ ▲ ▶ ••• ▼ OK 2 ⇧ 4 1 − 3 EXE",
    );
    assert_eq!(c.ed.text(), "B1:B1");
    enter(&mut c, "OK ▼ ⌫ 3 EXE OK");
    assert_eq!(c.cell_text(0, 1), "67");
    assert_eq!(c.cell_text(2, 1), "95");
    enter(&mut c, "▶ ••• ▼ ▼ OK ⇧ 5 1 × 3 EXE OK ▼ ⌫ 3 EXE OK");
    assert_eq!(c.cell_text(2, 2), "285");
    enter(&mut c, "◀ ••• ▼ ▼ ▼ OK ◀ OK");
    assert_eq!(c.cell_text(0, 0), "错误");
    assert!(c.grid_hint().contains("?1"));
    assert_eq!(c.cell_text(0, 1), "错误");
    enter(&mut c, "AC 11 EXE");
    assert_eq!(c.cell_text(0, 1), "19");
    assert_eq!(c.cell_text(0, 2), "201");
}

#[test]
fn table_check_never_discloses_an_unanswered_or_incorrect_cell() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ ▶ OK ••• ▼ OK OK 𝑥 □² + 1 ▤₋ 2 EXE ••• ▼ OK ▼ OK 𝑥 □² − 1 ▤₋ 2 EXE ••• OK (−) 1 EXE 1 EXE 0.5 EXE EXE",
    );
    assert_eq!(c.ctx.get("x").unwrap().real(), Ok(ONE));
    assert_eq!(c.cell_text(0, 1), "1.5");
    enter(&mut c, "••• ▲ ▲ ▲ OK ▶");
    assert!(c.verify);
    assert_eq!(c.cell_value(0, 1), Ok(None));
    enter(&mut c, "变 OK OK");
    assert_ne!(c.ctx.get("A").unwrap().real(), Ok(dec("1.5")));
    enter(&mut c, "AC AC ▶ 0 EXE");
    assert_eq!(c.output(), "False");
    c.press("OK");
    assert_eq!(c.grid.as_ref().unwrap().r, 0);
    assert_eq!(c.cell_value(0, 1), Ok(None));
    enter(&mut c, "1.5 EXE");
    assert_eq!(c.output(), "True");
    c.press("OK");
    assert_eq!(c.grid.as_ref().unwrap().r, 1);
    enter(&mut c, "▲ 变 OK OK");
    assert_eq!(c.ctx.get("A").unwrap().real(), Ok(dec("1.5")));
    enter(&mut c, "••• ▼ ▼ ▼ OK ▲ OK");
    assert_eq!(c.cell_value(0, 1), Ok(None));
    enter(&mut c, "••• ▲ ▲ ▲ OK");
    assert_eq!(c.cell_text(0, 1), "1.5");
}

#[test]
fn table_refresh_is_explicit_after_external_changes() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ ▶ OK ••• ▼ OK OK sin 𝑥 ) EXE ••• ▼ OK ▼ OK f(x) OK 𝑥 ) + 1 EXE 30 EXE ☷ OK ▼ OK ▼ OK AC",
    );
    assert_eq!(c.cell_text(0, 1), "0.5");
    assert_eq!(c.cell_text(0, 2), "1.5");
    enter(&mut c, "••• ▼ ▼ ▼ ▼ OK");
    assert_eq!(c.cell_text(0, 1), "-0.9880316241");
    enter(&mut c, "••• ▼ OK OK AC 𝑥 EXE");
    assert_eq!(c.cell_text(0, 1), "30");
    assert_ne!(c.cell_text(0, 2), "31");
    enter(&mut c, "••• ▼ ▼ ▼ ▼ OK");
    assert_eq!(c.cell_text(0, 2), "31");
}

#[test]
fn select_or_copy_matrix_and_vector_answers() {
    for (app, data, pick, expected, name) in [
        ("⌂ ▼ ▼ ▼ OK", "1 EXE 2 EXE 3 EXE 4 EXE", "▼ ▶", 8, "Mat"),
        ("⌂ ▼ ▼ ▼ ▶ OK", "1 EXE 2 EXE", "▶", 4, "Vct"),
    ] {
        let mut c = Calculator::default();
        enter(
            &mut c,
            &format!("{app} ••• OK OK {data} OK ▤ OK OK × 2 EXE {pick}"),
        );
        assert_eq!(c.title(), format!("{name}Ans"));
        assert_eq!(c.selected_element(), Some(d(expected)));
        let mut c = Calculator::restore(&c.save());
        enter(&mut c, "变 OK OK");
        assert_eq!(c.ctx.get("A").unwrap().real(), Ok(d(expected)));
        enter(&mut c, "cell/0/0 变 ▶ OK OK");
        assert_eq!(c.ctx.get("B").unwrap().real(), Ok(d(2)));
        enter(&mut c, "+ ▤ OK OK EXE");
        assert_eq!(c.selected_element(), Some(d(3)));
        enter(&mut c, "••• OK ▲ OK");
        assert_eq!(c.title(), format!("{name}D"));
        assert_eq!(c.cell_text(0, 1), "6");
        enter(&mut c, "••• OK ▼ OK OK");
        assert_eq!(
            c.ctx
                .get(&format!("{name}B"))
                .unwrap()
                .array()
                .unwrap()
                .rows[0][1],
            d(6)
        );
        enter(&mut c, "AC ▤ OK ▼ ▼ ▼ ▼ OK EXE OK");
        assert_eq!(c.ed.text(), format!("{name}Ans"));
        assert!(c.answer.is_none());
        enter(&mut c, "EXE AC");
        assert!(c.ed.empty());
        enter(&mut c, "⌂ ▲ OK");
        assert!(!c.ctx.vars.contains_key(&format!("{name}Ans")));
        assert!(c.ctx.vars.contains_key(&format!("{name}D")));
    }
}

#[test]
fn public_arithmetic_uses_23_significant_digits() {
    for (zeroes, want) in [(21, "1×10⁻²²"), (22, "0"), (35, "0")] {
        check(&format!("1 + 0.{}1 − 1 EXE", "0".repeat(zeroes)), want);
        check(&format!("1 + 0.{}1 EXE − 1 EXE", "0".repeat(zeroes)), want);
    }
    check("1 + 5 ×10ⁿ (−) 23 ▶ − 1 EXE", "1×10⁻²²");
    check("1 ×10ⁿ (−) 99 EXE", "1×10⁻⁹⁹");
    check("1 ×10ⁿ (−) 38 EXE", "1×10⁻³⁸");
    check("1 ÷ 3 EXE", "1/3");
    check("1 ÷ 3 × 3 EXE", "1");
    check("√ 2 ▶ □² − 2 EXE", "0");
    check("☷ OK ▼ OK ▼ OK AC sin ⇧ 7 ) EXE", "0");
    check("☷ OK ▼ OK ▼ OK AC tan ⇧ 7 ÷ 2 ) EXE", MATH);
    let mut c = Calculator::default();
    enter(&mut c, "1 ÷ 3 EXE");
    assert!((c.ctx.ans.real().unwrap() - dec("0.33333333333333333333333")).is_zero());
    enter(&mut c, "AC 123456789012345678901235 EXE");
    assert!((c.ctx.ans.real().unwrap() - dec("123456789012345678901240")).is_zero());
    enter(&mut c, "AC 999999999999999999999995 EXE");
    assert!((c.ctx.ans.real().unwrap() - dec("1e24")).is_zero());
}

#[test]
fn reset_paths_only_discard_the_documented_data() {
    let mut c = Calculator::default();
    enter(&mut c, "3 + 4 EXE 变 OK OK AC 5 EXE");
    assert_eq!(c.ctx.get("A").unwrap().real(), Ok(d(7)));
    enter(&mut c, "☷ ▼ OK OK ▲ OK AC ☷ ▼ OK ▼ OK ▲ OK AC");
    assert!(c.ctx.prefs.english);
    let contrast = c.ctx.prefs.contrast;
    enter(&mut c, "☷ ▼ ▼ OK OK ▼ OK OK");
    assert_eq!(c.ctx.ans.real(), Ok(d(5)));
    assert_eq!(c.ctx.get("A").unwrap().real(), Ok(d(7)));
    assert_eq!(c.ctx.prefs.contrast, contrast);
    assert!(c.ctx.prefs.english);
    enter(&mut c, "☷ ▼ ▼ OK ▼ ▼ OK ▼ OK OK");
    assert_eq!(c.ctx.get("A").unwrap().real(), Ok(ZERO));
    assert_eq!(c.ctx.ans.real(), Ok(ZERO));
    assert!(c.ctx.prefs.english);
    assert_eq!(c.ctx.prefs.contrast, contrast);
    enter(
        &mut c,
        "2 EXE 变 OK OK AC 3 EXE ⌂ ▼ ▶ OK ••• ▼ ▼ OK ▼ OK 7 EXE ▲",
    );
    assert_eq!(c.grid.as_ref().unwrap().cols.len(), 2);
    enter(&mut c, "☷ ▼ ▼ OK ▼ OK ▼ OK");
    assert_eq!(c.ctx.get("A").unwrap().real(), Ok(ZERO));
    assert_eq!(c.ctx.ans.real(), Ok(ZERO));
    assert_eq!(c.mode, 4);
    assert_eq!(c.cell_text(0, 0), "7");
    enter(&mut c, "ON ⌂ ▼ ▶ OK");
    assert_eq!(c.grid.as_ref().unwrap().cols.len(), 2);
    assert!(c.cell_text(0, 0).is_empty());
}

#[test]
fn leaving_home_never_bypasses_an_application_type_menu() {
    for (seq, title) in [
        ("▶", "统计"),
        ("▶ ▶", "分布"),
        ("▼ ▶ ▶", "方程"),
        ("▼ ▼", "不等式"),
        ("▲ ▶ ▶", "比例"),
    ] {
        let mut c = Calculator::default();
        enter(&mut c, &format!("⌂ {seq} OK"));
        assert_eq!(c.title(), title);
        for keys in ["⌂ AC", "⌂ ↶", "↶ ↶", "⌂ ☷ AC ↶"] {
            enter(&mut c, keys);
            assert!(!c.menus.is_empty(), "{title} {keys}");
            assert_eq!(c.title(), title);
        }
    }
}

#[test]
fn solver_back_keeps_the_guess_separate_from_the_solution() {
    let mut c = Calculator::default();
    enter(&mut c, "⌂ ▼ ▶ ▶ OK ▼ ▼ OK 𝑥 □² ⇧ ( 9 EXE 2 EXE EXE");
    assert_eq!(c.output(), "3");
    enter(&mut c, "↶");
    assert_eq!(c.cell_text(0, 0), "2");
    assert_eq!(c.ctx.get("x").unwrap().real(), Ok(d(3)));
    enter(&mut c, "▼");
    assert!(c.grid.as_ref().unwrap().ready);
    enter(&mut c, "▲");
    assert!(!c.grid.as_ref().unwrap().ready);
    enter(&mut c, "1 EXE EXE AC");
    assert_eq!(c.ed.text(), "x²=9");
    enter(
        &mut c,
        "AC 变 ▶ 4 EXE ↶ 𝑥 □² − ⇧ 5 ▤₋ 2 ▶ ⇧ ( 0 EXE OK 1 EXE EXE",
    );
    assert_eq!(c.output(), "1.414213562");
    enter(&mut c, "↶");
    assert_eq!(c.title(), "求解变量");
    enter(&mut c, "OK");
    assert_eq!(c.cell_text(0, 0), "1");
    assert_eq!(c.ctx.get("B").unwrap().real(), Ok(d(4)));
    enter(&mut c, "(−) 1 EXE EXE");
    assert_eq!(c.output(), "-1.414213562");
    assert!(c.pages.as_ref().unwrap().lines[1].show(&c.ctx.prefs, true) == "0");
}

#[test]
fn vertical_parameter_selection_and_return_to_last_field() {
    let mut c = Calculator::default();
    enter(&mut c, "⌂ ▶ ▶ OK ▼ ▼ OK ▼ ▼ ▼");
    assert!(c.grid.as_ref().unwrap().ready);
    enter(&mut c, "▲ 2 EXE ▲ ▲ 35 EXE ▲ ▲ 36 EXE ▼ ▼ OK");
    assert_eq!(c.output(), "0.1760326634");
    enter(&mut c, "OK cell/0/2");
    assert!(!c.grid.as_ref().unwrap().ready);
    assert_eq!(c.cell_text(0, 2), "2");
    enter(&mut c, "▼ OK");
    assert_eq!(c.output(), "0.1760326634");
}

#[test]
fn manual_statistics_result_pages() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▶ OK OK ••• ▼ OK ▲ OK AC 1 EXE 2 EXE 3 EXE 4 EXE 5 EXE 6 EXE 7 EXE 8 EXE 9 EXE 10 EXE ▼ ▶ ▼ 2 EXE ▼ 2 EXE 2 EXE 2 EXE 3 EXE 4 EXE 2 EXE OK OK",
    );
    let report = c.menus.last().unwrap();
    assert!(report.stats_values());
    for (i, v) in [
        "5.95",
        "119",
        "837",
        "6.4475",
        "2.539192785",
        "6.786842105",
        "2.605156829",
        "20",
        "1",
        "4",
        "6.5",
        "8",
        "10",
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(report.items[i].detail, v, "{}", report.items[i].label);
    }
    enter(&mut c, "▼");
    assert_eq!(c.menus.last().unwrap().index, 6);
    enter(&mut c, "︾");
    assert_eq!(c.menus.last().unwrap().index, 12);
    enter(&mut c, "▲ ︽");
    assert_eq!(c.menus.last().unwrap().index, 0);
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▶ OK ▼ OK 1 EXE 1.2 EXE 1.5 EXE 1.6 EXE 1.9 EXE 2.1 EXE 2.4 EXE 2.5 EXE 2.7 EXE 3 EXE ▼ ▶ 1 EXE 1.1 EXE 1.2 EXE 1.3 EXE 1.4 EXE 1.5 EXE 1.6 EXE 1.7 EXE 1.8 EXE 2 EXE OK OK ▼ ︾ ▼",
    );
    let report = c.menus.last().unwrap();
    assert_eq!(report.index, 18);
    assert_eq!(report.items[8].label, "ȳ");
    assert_eq!(report.items[15].detail, "30.96");
    assert_eq!(report.items[18].detail, "253.5541");
    assert_eq!(report.items[22].detail, "2");
}
#[test]
fn column_vector_selection() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ ▼ ▼ ▶ OK ••• OK OK 1 EXE 2 EXE OK ▤ OK OK × 2 EXE ▼",
    );
    assert_eq!(c.selected_element(), Some(d(4)));
    enter(&mut c, "▲");
    assert_eq!(c.selected_element(), Some(d(2)));
}

#[test]
fn manual_result_ceiling_and_out_of_range_powers() {
    check("9.999999999 ×10ⁿ 99 EXE", "9.999999999×10⁹⁹");
    check("(−) 9.999999999 ×10ⁿ 99 EXE", "-9.999999999×10⁹⁹");
    check("9.9999999999 ×10ⁿ 99 EXE", MATH);
    check("9.9999999999 ×10ⁿ 99 ▶ × 0 EXE", MATH);
    check("10 □ⁿ 99.99999999 EXE", "9.99999977×10⁹⁹");
    check("10 □ⁿ 99.999999999 EXE", MATH);
    check("100 □ⁿ (−) 6 ×10ⁿ 99 EXE", MATH);
    check("0.1 □ⁿ 9 ×10ⁿ 99 EXE", "0");
    check("1 ×10ⁿ (−) 99 ▶ ÷ 10 EXE", "0");
}

#[test]
fn base_digits_are_distinct_from_variables_and_invalid_values_do_not_wrap() {
    let a = "2 EXE 变 OK OK AC ⌂ ▼ ▼ ▶ ▶ OK";
    check(&format!("{a} ⇧ 4 EXE"), SYNTAX);
    check(&format!("{a} 变 OK ▼ OK EXE"), "2");
    check(&format!("{a} 格式 ⇧ 4 EXE"), "0000000A");
    check(&format!("{a} 格式 变 OK ▼ OK EXE"), "00000002");
    check(&format!("{a} ▤ ▼ ▼ OK ▼ OK ⇧ 4 EXE"), "10");
    check(&format!("{a} 2147483647 + 1 EXE"), MATH);
    check(&format!("{a} (−) 2147483648 EXE 格式"), "80000000");
    check(&format!("{a} 格式 格式 10 ÷ 11 EXE"), &"0".repeat(32));
    check(&format!("{a} 格式 格式 2 EXE"), SYNTAX);
    check(&format!("{a} 格式 格式 格式 37777777777 EXE 格式"), "-1");
    check(&format!("{a} 格式 格式 格式 40000000000 EXE"), MATH);
}

#[test]
fn reference_readouts_to_ten_digits() {
    // Decode the final displayed number, including a real fraction or an
    // exponent. Looking at Ans alone would miss display and menu defects.
    fn decode(s: &str) -> f64 {
        let mut plain = String::new();
        for c in s.replace("×10", "e").chars() {
            if let Some(i) = "⁰¹²³⁴⁵⁶⁷⁸⁹⁻".chars().position(|v| v == c) {
                plain.push("0123456789-".as_bytes()[i] as char)
            } else {
                plain.push(c)
            }
        }
        let (num, den) = plain.split_once('/').unwrap_or((&plain, "1"));
        let number = |v: &str| {
            v.parse::<f64>()
                .unwrap_or_else(|_| panic!("expected numeric readout, got {s}"))
        };
        number(num) / number(den)
    }
    let mut count = 0;
    for line in include_str!("number_cases.txt")
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let mut parts = line.split('|');
        let name = parts.next().unwrap();
        let mut c = Calculator::default();
        while let Some(keys) = parts.next() {
            let reference = parts.next().unwrap().parse::<f64>().unwrap();
            enter(&mut c, keys);
            let got = c.output();
            assert!(!got.is_empty() && c.error.is_none(), "{name} {keys}: {got}");
            assert_eq!(
                format!("{:.9e}", decode(&got)),
                format!("{reference:.9e}"),
                "{name} {keys}: {got}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 244);
}

#[test]
fn equation_verification_retry_and_confirm_like_manual_example_6() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ ▶ ▶ OK ▼ OK OK 1 EXE 2 EXE (−) 2 EXE ••• ▼ OK EXE OK",
    );
    assert_eq!(c.menus.last().unwrap().items.len(), 2);
    // Reject the wrong number of solutions, then change it using Back.
    enter(&mut c, "OK 0 EXE OK");
    assert_eq!(c.output(), "False");
    enter(&mut c, "▼");
    assert_eq!(c.output(), "False");
    enter(&mut c, "↶");
    assert_eq!(c.title(), "输入解");
    enter(&mut c, "↶");
    assert_eq!(c.title(), "二次方程答案");
    enter(&mut c, "OK ▼ OK (−) 1 + √ 3 ) EXE (−) 1 − √ 3 ) EXE");
    assert!(c.grid.as_ref().unwrap().ready && c.grid.as_ref().unwrap().parameters());
    enter(&mut c, "OK");
    assert_eq!(c.output(), "True");
    let p = c.pages.as_ref().unwrap();
    assert_eq!(p.lines[p.index].label, "返回方程");
    enter(&mut c, "OK EXE ▼ ▼ OK (−) 1 EXE (−) 3 EXE OK");
    assert_eq!(c.output(), "True");
    enter(&mut c, "▼");
    c = Calculator::restore(&c.save());
    let p = c.pages.as_ref().unwrap();
    assert_eq!(p.lines[p.index].label, "确认解");
    enter(&mut c, "OK");
    for x in ["-1+√3", "-1-√3", "-1", "-3"] {
        assert_eq!(c.output(), x);
        enter(&mut c, "EXE");
    }
    assert!(c.verify && c.pages.is_none());
    assert_eq!(c.cell_text(0, 2), "-2");
    enter(&mut c, "EXE");
    assert_eq!(c.title(), "二次方程答案");
}

#[test]
fn equation_verify_linear_and_no_real_roots() {
    let mut c = Calculator::default();
    enter(
        &mut c,
        "⌂ ▼ ▶ ▶ OK OK OK 1 EXE 1 EXE 3 EXE 1 EXE (−) 1 EXE 1 EXE ••• OK EXE OK 2 EXE 1 EXE OK",
    );
    assert_eq!(c.output(), "True");
    enter(&mut c, "confirm/1");
    assert_eq!(c.output(), "2");
    enter(&mut c, "EXE");
    assert_eq!(c.output(), "1");
    enter(
        &mut c,
        "ON ⌂ ▼ ▶ ▶ OK ▼ OK OK 1 EXE 0 EXE 1 EXE ••• OK ▼ OK ••• ▼ OK EXE OK",
    );
    assert_eq!(c.menus.last().unwrap().items.len(), 3);
    enter(&mut c, "▲ OK");
    assert_eq!(c.output(), "True");
    enter(&mut c, "▼ OK");
    assert_eq!(c.output(), "无实根");
}
