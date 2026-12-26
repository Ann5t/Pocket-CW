use pocket_calc::{engine::Context, sheet::*, *};
#[test]
fn references_constants_and_transactional_edits() {
    let e = Context::default();
    let mut s = Sheet::default();
    let a = key(0, 0);
    let b = key(0, 1);
    let c = key(0, 2);
    let end = key(44, 4);
    for (k, v) in [(a, "7"), (b, "=A1+1"), (c, "A1+1"), (end, "=B1+C1")] {
        s.edit(k, chars(v), &e).unwrap()
    }
    assert_eq!(s.pass(&e).read(end), Ok(d(16)));
    s.edit(a, chars("4"), &e).unwrap();
    assert_eq!(s.pass(&e).read(end), Ok(d(13)));
    assert_eq!(s.edit(a, chars("=E45"), &e), Err("循环引用"));
    assert_eq!(s.edit(a, chars("=B46"), &e), Err("单元格超出范围"));
    assert_eq!(s.pass(&e).read(a), Ok(d(4)));
    s.edit(key(1, 0), editor::tokens("= Sum( A 1 : C 1 )"), &e)
        .unwrap();
    assert_eq!(s.pass(&e).read(key(1, 0)), Ok(d(17)));
    let x = offset(&chars("=$A1+B$1+$C$1"), 1, 1).unwrap();
    assert_eq!(editor::plain(&x), "=$A2+C$1+$C$1");
    s.fill(&chars("=B1+1"), &chars("D1:D3"), &e).unwrap();
    assert_eq!(s.pass(&e).read(3), Ok(d(6)));
    assert_eq!(s.pass(&e).read(13), Ok(ONE));
    s.paste(1, 6, false, &e).unwrap();
    assert_eq!(s.pass(&e).read(6), Ok(d(18)));
    assert!(s.edit(15, chars(&"1".repeat(50)), &e).is_err())
}
#[test]
fn storage_budget_and_table_limits() {
    let mut s = Sheet::default();
    let e = Context::default();
    for k in 0..121 {
        s.edit(k, chars("1"), &e).unwrap()
    }
    assert_eq!(s.used(), 1694);
    assert_eq!(s.edit(224, chars("1"), &e), Err("存储器已满"));
    assert_eq!(s.used(), 1694);
    assert_eq!(table(ONE, d(46), ONE, false), Err("表格范围超出 45 行"));
    assert_eq!(table(ONE, d(31), ONE, true), Err("表格范围超出 30 行"));
    assert_eq!(table(ONE, d(45), ONE, false).unwrap().len(), 45);
    assert_eq!(table(d(3), ONE, -ONE, true).unwrap(), [d(3), d(2), ONE]);
    assert!(table(ZERO, ONE, ZERO, true).is_err())
}

#[test]
fn manual_recalculation_is_persistent_without_stale_values_after_deletion() {
    let env = Context::default();
    let mut s = Sheet::default();
    s.edit(0, chars("7"), &env).unwrap();
    s.edit(1, chars("=A1+7"), &env).unwrap();
    s.set_automatic(false, &env);
    s.edit(0, chars("2"), &env).unwrap();
    let mut s: Sheet = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(s.display(1, &env), Ok(d(14)));
    s.recalculate(&env);
    assert_eq!(s.display(1, &env), Ok(d(9)));
    s.remove(1);
    s.edit(1, chars("=A1+3"), &env).unwrap();
    assert_eq!(s.display(1, &env), Ok(d(5)));
    s.edit(0, chars("3"), &env).unwrap();
    s.set_automatic(true, &env);
    assert_eq!(s.display(1, &env), Ok(d(6)));
    s.clear();
    assert!(s.cells.is_empty());
}

#[test]
fn mode_changes_keep_definitions_but_clear_table_rows() {
    use pocket_calc::app::Calculator;
    let mut c = Calculator::default();
    c.sequence("f(x) ▼ ▼ OK 𝑥 □² + 1 EXE ⌂ ▼ ▶ OK 3 EXE");
    assert_eq!(c.cell_text(0, 1), "10");
    c.sequence("⌂ ▲ ◀ OK f(x) OK 3 ) EXE");
    assert_eq!(c.output(), "10");
    c.sequence("⌂ ▼ ▶ OK");
    assert_eq!(c.cell_text(0, 1), "");
    c.sequence("3 EXE ••• ▼ ▼ OK ▼ OK");
    assert_eq!(c.cell_text(0, 1), "");
    c.sequence("3 EXE");
    assert_eq!(c.cell_text(0, 1), "10");
    c.sequence("⌂ ▲ ◀ OK ☷ OK OK ▼ OK AC");
    assert!(!c.ctx.defs[0].is_empty(), "still mathematical input");
    c.sequence("☷ OK OK ▼ ▼ OK AC");
    assert!(c.ctx.defs[0].is_empty(), "switch to linear input");
}
