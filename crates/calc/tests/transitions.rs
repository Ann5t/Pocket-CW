//! Repeated editing, changing modes mid-entry, and restoring a draft.
use pocket_calc::app::{Calculator, KEYS};

fn consistent(c: &Calculator) {
    assert!(c.ed.valid(), "cursor outside expression");
    assert!(c.mode < 12);
    if let Some(g) = &c.grid {
        assert!(g.r < g.max && g.c < g.cols.len(), "{g:?}");
        c.grid_title();
        c.grid_hint();
    }
    if let Some(m) = c.menus.last() {
        assert!(m.index < m.items.len(), "{m:?}")
    }
    if let Some(p) = &c.pages {
        assert!(p.index < p.lines.len())
    }
    c.title();
    c.output();
}

#[test]
fn changing_mode_or_deleting_a_template_never_strands_the_cursor() {
    let keys: Vec<_> = KEYS
        .iter()
        .flat_map(|r| r.split_whitespace())
        .filter(|&k| k != "_" && k != "ON")
        .collect();
    let nav: Vec<_> = "OK EXE OK EXE ↶ AC 1 2 0 6 + 9 ⌫ ◀ ▶ ▼ ▲ ︾ ︽ ▤ ••• 变 f(x) ⇧ ☷ 格式 skin"
        .split_whitespace()
        .collect();
    let mut seed = 34_u32;
    let mut random = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) as usize) % n
    };
    let loops = if std::env::var_os("EXTENDED_CALCULATOR_TEST").is_some() {
        100
    } else {
        5
    };
    for _ in 0..loops {
        for app in 0..12 {
            let mut c = Calculator::default();
            c.press("⌂");
            for _ in 0..app / 3 {
                c.press("▼")
            }
            for _ in 0..app % 3 {
                c.press("▶")
            }
            c.press("OK");
            assert_eq!(c.mode, app);
            let mut path = vec![];
            for j in 0..180 {
                let k = if c.off {
                    "ON"
                } else if !c.menus.is_empty() {
                    ["OK", "OK", "▼", "▲", "▼", "▶", "︾", "↶", "EXE"][random(9)]
                } else if random(3) == 0 {
                    keys[random(keys.len())]
                } else {
                    nav[random(nav.len())]
                };
                path.push(k);
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    c.press(k);
                    consistent(&c);
                    if j % 37 == 36 {
                        let snapshot = c.save();
                        let restored = Calculator::restore(&snapshot);
                        assert_eq!(restored.mode, c.mode);
                        assert_eq!(restored.ed.text(), c.ed.text());
                        consistent(&restored);
                    }
                }))
                .is_err()
                {
                    panic!("home {app}: {}", path.join(" "))
                }
            }
        }
    }
}

#[test]
fn alternate_digit_and_navigation_keys_preserve_incomplete_work() {
    let mut c = Calculator::default();
    c.sequence("5 + 7 EXE AC ▤₋ 1 ▼ √ 2");
    let original = c.ed.text();
    c.sequence("skin ⌂ ↶ 变 ↶ f(x) ↶");
    assert_eq!(c.ed.text(), original);
    c = Calculator::restore(&c.save());
    assert!(c.ctx.prefs.dark);
    c.sequence("EXE");
    assert_eq!(c.output(), "√2/2");
    c.sequence("AC ⇧ × 𝑥 ▼ 0 ▲ 1 EXE 格式 ▼ OK × 2 EXE");
    assert_eq!(c.output(), "1");
}
