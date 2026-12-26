//! No direct launches. Slint has to turn every press/release into an action.
use pocketcw::{Bounds, Runtime, lcd};
use std::time::{Duration, Instant};
const SIZES: &[(u32, u32)] = &[
    (320, 480),
    (320, 568),
    (360, 640),
    (360, 800),
    (375, 667),
    (390, 684),
    (393, 873),
    (412, 915),
    (430, 932),
    (540, 720),
    (568, 320),
    (740, 360),
    (844, 390),
    (1024, 768),
    (1280, 900),
];
struct Device {
    app: Runtime,
    now: u64,
    taps: usize,
    checks: usize,
}
impl Device {
    fn new() -> Self {
        Self {
            app: Runtime::new(390, 798, "", 7).unwrap(),
            now: 1,
            taps: 0,
            checks: 0,
        }
    }
    fn tap_at(&mut self, x: f32, y: f32) {
        self.now += 80;
        self.app.tick(self.now);
        self.app.pointer(0, x, y, self.now);
        self.app.pointer(1, x, y, self.now + 20);
        self.taps += 1;
    }
    fn key(&mut self, k: &str) {
        let (x, y) = self.app.surface.layout.hit(k).expect("known key").center();
        let rev = self.app.revision;
        self.tap_at(x, y);
        assert_eq!(self.app.revision, rev + 1, "tap {k} at {x},{y}");
        let start = Instant::now();
        while self.app.busy() {
            assert!(start.elapsed() < Duration::from_secs(20));
            self.now += 10;
            std::thread::sleep(Duration::from_millis(2));
            self.app.tick(self.now);
        }
    }
    fn tap(&mut self, keys: &str) {
        for k in keys.split_whitespace() {
            self.key(k)
        }
    }
    fn target(&mut self, action: &str) {
        let glass = &self.app.surface.layout.shell.display;
        let parts = lcd::screen(&self.app.calc, glass, false);
        let (x, y) = parts
            .iter()
            .find(|p| p.action.as_str() == action)
            .unwrap_or_else(|| panic!("{}: no {action}", self.app.summary()))
            .r#box
            .center();
        self.tap_at(x + glass.x, y + glass.y);
    }
    fn check(&mut self, prop: &str, want: &str) {
        let c = &self.app.calc;
        let value = match prop {
            "out" => c.output(),
            "entry" => c.ed.text(),
            "off" => c.off.to_string(),
            "title" => c.title(),
            t if t.starts_with("cell") => {
                let (r, j) = t[4..].split_once(',').unwrap();
                c.cell_text(r.parse().unwrap(), j.parse().unwrap())
            }
            t if t.starts_with("item") => c.menus.last().unwrap().items
                [t[4..].parse::<usize>().unwrap()]
            .detail
            .clone(),
            _ => panic!("unknown property"),
        };
        assert_eq!(
            value,
            want.replace("\\n", "\n"),
            "check {}: {} {:?}",
            self.checks,
            self.app.summary(),
            self.app.surface.size()
        );
        let glass = &self.app.surface.layout.shell.display;
        let parts = lcd::screen(c, glass, false);
        if c.off {
            assert!(parts.is_empty())
        } else {
            assert!(!parts.is_empty());
            for part in &parts {
                let b = &part.r#box;
                assert!(
                    b.y >= -1. && b.y + b.h <= glass.h + 1. && b.h >= 0. && b.w >= 0.,
                    "{:?} {:?} {:?} {}",
                    glass,
                    b,
                    part.text,
                    self.app.summary()
                );
            }
            if prop == "out" && !value.is_empty() {
                let visible = parts
                    .iter()
                    .filter(|p| p.action.is_empty())
                    .map(|p| p.text.as_str())
                    .collect::<String>();
                for symbol in value.chars().filter(|c| c.is_alphanumeric()) {
                    // The screen separates intervals with a comma, the spoken output uses 或.
                    let mark = if symbol == '或' && c.title() == "不等式" {
                        ','
                    } else {
                        symbol
                    };
                    assert!(visible.contains(mark), "missing {mark} in {visible}");
                }
            }
        }
        self.app.render();
        self.checks += 1;
    }
}
#[test]
fn slint_pointer_paths() {
    let mut d = Device::new();
    d.app.render();
    for line in include_str!("../crates/calc/tests/keys.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        if line.is_empty() {
            d.app.restore("", 1);
            d.app.render();
            continue;
        }
        let fields = line.split('|').collect::<Vec<_>>();
        d.tap(fields[0]);
        d.check(fields[1], fields[2])
    }
    d.app.restore("", 1);
    d.app.render();
    for line in include_str!("manual-keys.txt")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let mut fields = line.split('|');
        d.tap(fields.next().unwrap());
        let want = fields.next().unwrap();
        let got = d.app.summary();
        assert!(
            got == want || got.ends_with(&format!(" {want}")),
            "{line}: {got}"
        );
        d.app.render();
        if d.app.calc.ctx.prefs.english {
            let glass = &d.app.surface.layout.shell.display;
            for part in lcd::screen(&d.app.calc, glass, false) {
                assert!(
                    !part
                        .text
                        .chars()
                        .any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)),
                    "untranslated text in {line}: {}",
                    part.text
                );
            }
        }
        d.checks += 1;
    }
    // Select a field and tap Execute on the LCD, without using the d-pad.
    d.tap("⌂ ▶ ▶ OK ▼ ▼ OK 3 6 EXE 3 5 EXE 1 EXE");
    d.target("cell/0/2");
    d.tap("2 EXE");
    d.target("EXE");
    d.check("out", "0.1760326634");
    for &(w, h) in SIZES {
        d.app.restore("", 1);
        d.app.resize(w, h);
        d.app.render();
        let layout = &d.app.surface.layout;
        assert_eq!(layout.keys.len(), 48);
        let viewport = Bounds::new(0., 0., w as f32, h as f32);
        for k in &layout.keys {
            let b = &k.area;
            assert!(
                viewport.contains(b.x, b.y) && viewport.contains(b.x + b.w - 0.1, b.y + b.h - 0.1)
            );
            assert_eq!(
                layout.key_at(b.x + b.w / 2., b.y + b.h / 2.),
                Some(k.key.as_str())
            );
        }
        d.tap("▤₋ 1 ▼ ▤₋ 2 ▼ 3");
        d.check("entry", "(1)/((2)/(3))");
        d.tap("EXE");
        d.check("out", "3/2");
        d.tap("AC 1 1 1 1 1 + 1 EXE");
        d.check("out", "11112");
        d.tap("skin ⌂ ▼ ▼ ▼ ▶ ▶ OK");
        d.check("title", "比例");
        d.tap("⌂ ▲ ▲ ▲ ◀ ◀ OK 1 2 + 3 ⌫ 4 EXE");
        d.check("out", "16");
        d.tap("⌂");
        d.app.render();
        d.tap("︾");
        d.target("pick/11");
        d.check("title", "比例");
        d.tap("⌂ ︽");
        d.target("pick/3");
        d.check("title", "数据表格");
        d.target("cell/1/2");
        d.tap("9 EXE");
        d.check("cell1,2", "9");
    }
    d.app.resize(390, 798);
    d.app.restore("", 3);
    d.app.render();
    d.tap("1 + 3");
    d.target("cursor/2");
    d.tap("2 EXE");
    d.check("out", "24");
    d.tap("AC 3 3 3 3 3");
    let (x, y) = d.app.surface.layout.hit("⌫").unwrap().center();
    d.app.pointer(0, x, y, d.now);
    d.app.tick(d.now + 455);
    d.app.tick(d.now + 565);
    d.app.pointer(1, x, y, d.now + 570);
    d.now += 600;
    d.check("entry", "333");
    let (x, y) = d.app.surface.layout.hit("4").unwrap().center();
    d.app.pointer(0, x, y, d.now);
    d.app.pointer(2, x + 80., y, d.now + 10);
    d.app.pointer(1, x + 80., y, d.now + 12);
    d.check("entry", "333");
    d.tap("AC ☷ OK ▼ OK ▼ OK AC ⇧ × cos 5 1 2 ⇧ 7 𝑥 ) ▼ 0 ▲ 1");
    let (x, y) = d.app.surface.layout.hit("EXE").unwrap().center();
    d.tap_at(x, y);
    assert!(d.app.busy());
    let (x, y) = d.app.surface.layout.hit("AC").unwrap().center();
    d.app.pointer(0, x, y, d.now + 25);
    d.app.pointer(1, x, y, d.now + 35);
    d.tap("AC 7 EXE");
    d.check("out", "7");
    assert!(!d.app.busy());
    d.tap("AC ⇧ × 𝑥 ▼ 0 ▲ 1");
    for key in ["EXE", "+", "2", "EXE"] {
        let (x, y) = d.app.surface.layout.hit(key).unwrap().center();
        d.app.pointer(0, x, y, d.now);
        d.app.pointer(1, x, y, d.now + 2);
        d.now += 3;
        d.taps += 1;
    }
    assert!(d.app.busy());
    let begin = Instant::now();
    while d.app.busy() {
        assert!(begin.elapsed() < Duration::from_secs(10));
        d.now += 20;
        std::thread::sleep(Duration::from_millis(2));
        d.app.tick(d.now);
    }
    assert_eq!(
        d.app.calc.ctx.ans.real().unwrap(),
        pocket_calc::math::dec("2.5")
    );
    d.tap("AC ☷ ▼ OK ▼ OK ▲ OK AC ⌂");
    assert!(d.app.summary().starts_with("Home "));
    d.tap("︾");
    d.target("pick/7");
    assert!(d.app.summary().starts_with("Complex"));
    d.tap("⌂ ︽");
    d.target("pick/0");
    d.tap("☷ ▼ OK ▼ OK ▼ OK AC");
    assert!(d.app.summary().starts_with("计算"));
    d.tap("ON ⌂ ▼ ▶ ▶ OK ▼ OK OK 1 EXE 2 EXE (−) 2 EXE ••• ▼ OK EXE ▼ ▼ OK (−) 1 EXE (−) 3 EXE OK");
    d.check("out", "True");
    d.target("confirm/0");
    d.check("title", "ax²+bx+c = 0");
    d.tap("EXE ▼ ▼ OK (−) 1 EXE (−) 3 EXE OK");
    d.target("confirm/1");
    d.check("out", "-1+√3");
    println!(
        "{} pointer taps, {} screen checks, {} additional sizes",
        d.taps,
        d.checks,
        SIZES.len()
    )
}
