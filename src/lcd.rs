//! Construct the LCD independently of the host. Slint renders both the
//! visible pieces and their touch targets at the current physical size.
use crate::{Bounds, Part, formula};
use pocket_calc::{
    app::{Calculator, Grid, Menu},
    format::Precision,
};
use std::sync::LazyLock;

static FONT: LazyLock<ttf_parser::Face<'static>> = LazyLock::new(|| {
    ttf_parser::Face::parse(include_bytes!("../assets/fonts/PocketSans.ttf"), 0)
        .expect("bundled font")
});
pub fn measure(s: &str) -> f32 {
    let font = &*FONT;
    let em = f32::from(font.units_per_em());
    s.chars()
        .map(|c| {
            font.glyph_index(c)
                .and_then(|i| font.glyph_hor_advance(i))
                .map_or(1., |x| f32::from(x) / em)
        })
        .sum()
}
pub fn text(s: &str, area: Bounds, font: f32, align: i32) -> Part {
    let allowed = area.w / (measure(s) + 0.12).max(0.2);
    let font = font.min(allowed).min(area.h * 0.86).max(1.);
    Part {
        r#box: area,
        text: s.into(),
        font,
        align,
        ..Default::default()
    }
}
pub fn bar(area: Bounds) -> Part {
    Part {
        r#box: area,
        filled: true,
        ..Default::default()
    }
}
pub fn hit(action: String, area: Bounds) -> Part {
    Part {
        r#box: area,
        action: action.into(),
        ..Default::default()
    }
}
fn label(s: &str, b: Bounds, size: f32, align: i32, inv: bool, bold: bool) -> Part {
    Part {
        inverted: inv,
        bold,
        ..text(s, b, size, align)
    }
}
type Rect = Bounds;
struct Lcd {
    parts: Vec<Part>,
    width: f32,
    height: f32,
    em: f32,
    pad: f32,
}
impl Lcd {
    fn status(&mut self, title: &str, info: &str) -> Rect {
        let p = self.pad;
        let h = (self.em * 1.52).min(self.height * 0.183);
        let w = self.width - p * 2.;
        let info_w = ((measure(info) + 0.3) * self.em * 0.9).min(w * 0.62);
        self.parts.push(label(
            title,
            Rect::new(p, h * 0.07, w - info_w - self.em * 0.28, h),
            self.em * 0.92,
            0,
            false,
            true,
        ));
        if !info.is_empty() {
            self.parts.push(label(
                info,
                Rect::new(p + w - info_w, h * 0.07, info_w, h),
                self.em * 0.88,
                2,
                false,
                true,
            ))
        }
        Rect::new(p, h * 1.14, w, self.height - h * 1.14 - p * 0.8)
    }
    fn message(&mut self, title: &str, hint: &str) {
        let p = self.pad;
        self.parts.push(label(
            title,
            Rect::new(
                p,
                self.height * 0.18,
                self.width - p * 2.,
                self.height * 0.39,
            ),
            self.em * 1.53,
            1,
            false,
            true,
        ));
        self.parts.push(text(
            hint,
            Rect::new(
                p,
                self.height * 0.55,
                self.width - p * 2.,
                self.height * 0.25,
            ),
            self.em,
            1,
        ));
    }
    fn entries(&mut self, m: &Menu) {
        let n = m.items.len();
        let area = self.status(&m.title, &format!("{} / {n}", m.index + 1));
        let cols = if m.home { 3 } else { 1 };
        let rows = if m.home {
            4
        } else if area.h / self.em > 8.5 {
            5
        } else {
            4
        };
        let start = if m.home { 0 } else { (m.index / rows) * rows };
        let cw = area.w / cols as f32;
        let rh = area.h / rows as f32;
        let size = (rh * 0.69).min(self.em * 1.28);
        for (i, item) in m.items.iter().enumerate().skip(start).take(cols * rows) {
            let x = area.x + ((i - start) % cols) as f32 * cw;
            let y = area.y + ((i - start) / cols) as f32 * rh;
            let selected = i == m.index;
            if selected {
                self.parts.push(Part {
                    radius: self.em * 0.16,
                    ..bar(Rect::new(x, y, cw, rh))
                })
            }
            let gap = self.em * 0.43;
            let detail = if !item.detail.is_empty() {
                item.detail.clone()
            } else if item.expands() && !m.home {
                "›".into()
            } else {
                String::new()
            };
            let dw = if detail.is_empty() {
                0.
            } else {
                ((measure(&detail) + 0.6) * size).min(cw * 0.57)
            };
            self.parts.push(label(
                &item.label,
                Rect::new(x + gap, y, cw - 2. * gap - dw, rh),
                size,
                if m.home { 1 } else { 0 },
                selected,
                selected,
            ));
            if !detail.is_empty() {
                self.parts.push(label(
                    &detail,
                    Rect::new(x + cw - dw - gap, y, dw, rh),
                    size,
                    2,
                    selected,
                    false,
                ))
            }
            self.parts
                .push(hit(format!("pick/{i}"), Rect::new(x, y, cw, rh)));
        }
    }
    fn grid(&mut self, c: &Calculator, g: &Grid) {
        let info = if c.shift {
            "S".into()
        } else if g.numbered() {
            format!("{} / {}", g.r + 1, g.max)
        } else {
            format!("{} / {}", g.c + 1, g.cols.len())
        };
        let a = self.status(&c.grid_title(), &info);
        let editing = g.editing && !c.grabbing();
        let extra = if editing {
            (a.h * 0.44).min(self.em * 4.7)
        } else {
            (a.h * 0.23).min(self.em * 2.)
        };
        let usable = a.h - extra;
        let rows = if !g.numbered() {
            1
        } else if editing {
            2
        } else {
            3
        };
        let start = g.r.saturating_sub(1).min(g.max.saturating_sub(rows));
        let row_num = if g.numbered() { self.em * 1.66 } else { 0. };
        let cols = g.cols.len().min(5);
        let first = g.c.saturating_sub(2).min(g.cols.len().saturating_sub(cols));
        let cw = (a.w - row_num) / cols as f32;
        let rh = usable / (rows + 1) as f32;
        let size = (rh * 0.72).min(self.em * 1.23);
        let gap = self.em * 0.13;
        let line = (self.em * 0.05).max(1.);
        for j in first..first + cols {
            let x = a.x + row_num + (j - first) as f32 * cw;
            self.parts.push(label(
                &g.cols[j],
                Rect::new(x + gap, a.y, cw - 2. * gap, rh),
                size,
                1,
                false,
                true,
            ));
            if j > first || g.numbered() {
                self.parts.push(bar(Rect::new(x, a.y, line, usable)))
            }
        }
        for i in start..(start + rows).min(g.max) {
            let y = a.y + (i - start + 1) as f32 * rh;
            self.parts.push(bar(Rect::new(a.x, y, a.w, line)));
            if g.numbered() {
                self.parts.push(text(
                    &(i + 1).to_string(),
                    Rect::new(a.x, y, row_num - gap, rh),
                    size * 0.9,
                    1,
                ))
            }
            for j in first..first + cols {
                let x = a.x + row_num + (j - first) as f32 * cw;
                let selected = i == g.r && j == g.c;
                let cell = Rect::new(x, y, cw, rh);
                if selected {
                    self.parts.push(bar(cell.clone()))
                }
                let v = c.cell_text(i, j);
                if !v.is_empty() {
                    self.parts.push(label(
                        &v,
                        Rect::new(x + gap, y, cw - 2. * gap, rh),
                        size,
                        2,
                        selected,
                        false,
                    ))
                }
                self.parts.push(hit(format!("cell/{i}/{j}"), cell));
            }
        }
        let y = a.y + usable;
        self.parts.push(bar(Rect::new(a.x, y, a.w, line)));
        let hint = c.grid_hint();
        if editing {
            let w = ((measure(&hint) + 0.32) * self.em).min(a.w * 0.4);
            self.parts.push(text(
                &hint,
                Rect::new(a.x, y + line, w, extra - line),
                self.em,
                0,
            ));
            self.parts.extend(formula::input(
                &c.ed,
                true,
                Rect::new(a.x + w, y + line * 2., a.w - w, extra - line * 3.),
                self.em * 1.44,
            ));
        } else {
            self.parts.push(text(
                &hint,
                Rect::new(a.x, y + line, a.w, extra - line),
                self.em * 1.04,
                0,
            ));
        }
    }
    fn expression(&mut self, c: &Calculator) {
        let p = c.ctx.prefs;
        let mut marks = vec![];
        if c.shift {
            marks.push("S")
        }
        if c.ed.wrap || c.ed.overwrite {
            marks.push("INS")
        }
        if c.verify {
            marks.push("验证")
        }
        if c.mode == 7 {
            marks.push(if p.polar { "∠" } else { "i" })
        }
        marks.push(if p.io < 2 { "M" } else { "L" });
        marks.push(p.angle.label());
        if let Precision::Sci(_) = p.precision {
            marks.push("SCI")
        }
        if let Precision::Fix(_) = p.precision {
            marks.push("FIX")
        }
        if p.eng {
            marks.push("E")
        }
        let a = self.status(&c.title(), &marks.join("  "));
        let size = self.em * if p.font == 1 && p.io >= 2 { 1.35 } else { 1.78 };
        if c.answer.is_some() {
            let out = c.output();
            let multiple = out.lines().count() > 1;
            let split = if multiple {
                0.33
            } else if out.contains('/') {
                0.48
            } else {
                0.57
            };
            let top = Rect::new(a.x, a.y, a.w, a.h * split);
            let bottom = Rect::new(a.x, a.y + a.h * split, a.w, a.h * (1. - split));
            self.parts
                .extend(formula::input(&c.ed, false, top, size * 0.94));
            self.parts
                .extend(formula::output(&out, p.io < 2, bottom, size * 1.16));
        } else {
            self.parts.extend(formula::input(&c.ed, true, a, size));
        }
    }
    fn fill(&mut self, c: &Calculator, busy: bool) {
        if c.off {
            return;
        }
        if busy {
            self.message("计算中…", "按 AC 取消");
            return;
        }
        if let Some(e) = c.error {
            self.message(e, "按返回键修改，AC 清除");
            return;
        }
        if let Some(m) = c.menus.last() {
            self.entries(m);
            return;
        }
        if let Some(p) = &c.pages {
            let line = &p.lines[p.index];
            let a = self.status(&p.title, &format!("{} / {}", p.index + 1, p.lines.len()));
            let h = if line.label.is_empty() { 0. } else { a.h * 0.3 };
            if !line.label.is_empty() {
                self.parts.push(text(
                    &line.label,
                    Rect::new(a.x, a.y, a.w, h),
                    self.em * 1.39,
                    0,
                ))
            }
            let value = c.output();
            let result = Rect::new(a.x, a.y + h, a.w, a.h - h);
            if line.text.is_some() {
                self.parts.push(text(&value, result, self.em * 1.66, 1))
            } else {
                self.parts.extend(formula::output(
                    &value,
                    c.ctx.prefs.io < 2,
                    result,
                    self.em * 2.16,
                ))
            }
            self.parts
                .push(hit("◀".into(), Rect::new(a.x, a.y, a.w * 0.4, a.h)));
            self.parts.push(hit(
                "EXE".into(),
                Rect::new(a.x + a.w * 0.4, a.y, a.w * 0.6, a.h),
            ));
            return;
        }
        if c.prompt.is_none()
            && let Some(g) = &c.grid
        {
            self.grid(c, g);
            return;
        }
        self.expression(c)
    }
}
pub fn screen(c: &Calculator, glass: &Bounds, busy: bool) -> Vec<Part> {
    let em = (glass.w / 22.).min(glass.h / 8.9);
    let mut lcd = Lcd {
        width: glass.w,
        height: glass.h,
        pad: em * 0.54,
        em,
        parts: vec![],
    };
    lcd.fill(c, busy);
    lcd.parts
}
