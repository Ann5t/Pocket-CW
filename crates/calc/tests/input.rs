use pocket_calc::app::Calculator;
#[test]
fn keyboard_contract() {
    let mut calc = Calculator::default();
    let mut failures = vec![];
    let mut count = 0;
    for (i, line) in include_str!("keys.txt").lines().enumerate() {
        if line.starts_with('#') {
            continue;
        }
        if line.is_empty() {
            calc = Calculator::default();
            continue;
        }
        let fields = line.split('|').collect::<Vec<_>>();
        calc.sequence(fields[0]);
        let value = match fields[1] {
            "out" => calc.output(),
            "entry" => calc.ed.text(),
            "off" => calc.off.to_string(),
            t if t.starts_with("cell") => {
                let (r, c) = t[4..].split_once(',').unwrap();
                calc.cell_text(r.parse().unwrap(), c.parse().unwrap())
            }
            t if t.starts_with("item") => calc
                .menus
                .last()
                .and_then(|m| m.items.get(t[4..].parse::<usize>().unwrap()))
                .map(|v| v.detail.to_string())
                .unwrap_or_default(),
            t => panic!("{t}"),
        };
        if value != fields[2].replace("\\n", "\n") || calc.error.is_some() && fields[1] != "out" {
            failures.push(format!(
                "{} {} -> {value:?} title={} ed={} error={:?}",
                i + 1,
                line,
                calc.title(),
                calc.ed.text(),
                calc.error
            ));
        }
        count += 1;
    }
    println!("{count} checks, {} failures", failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn snapshot_and_draft() {
    let mut c = Calculator::default();
    c.sequence("skin ☷ OK ▼ OK ▼ OK AC 7 + 8");
    let mut c = Calculator::restore(&c.save());
    assert!(c.ctx.prefs.dark);
    assert_eq!(c.ed.text(), "7+8");
    assert_eq!(c.ctx.prefs.angle, pocket_calc::Angle::Radian);
    c.sequence("EXE");
    assert_eq!(c.output(), "15");
    assert_eq!(Calculator::restore(&c.save()).output(), "15");
    assert_eq!(Calculator::restore("broken").title(), "计算")
}
