//! Construct the LCD independently of the host. Slint renders both the
//! visible pieces and their touch targets at the current physical size.
mod worksheet;
use crate::{Bounds, Part, formula};
use pocket_calc::{
    app::{Calculator, Grid, GridKind, Menu},
    format::{Mode, Precision},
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
    fn scroll_thumb(&mut self, area: &Rect, top: usize, shown: usize, count: usize) {
        if count <= shown {
            return;
        }
        let w = (self.em * 0.16).max(1.);
        self.parts.push(bar(Rect::new(
            area.x + area.w - w,
            area.y + area.h * top as f32 / count as f32,
            w,
            area.h * shown as f32 / count as f32,
        )));
    }
    fn home(&mut self, m: &Menu) {
        // Original 24 × 14 LCD line drawings. The icon and its label are a
        // single target, so a finger can land anywhere within the same tile.
        const ICONS: [&str; 12] = [
            "M4 2L8 6M8 2L4 6M4 10H9M6.5 7.5V12.5M15 4H21M15 9H21M15 12H21",
            "M2 1V13H22M5 12V8H8V12M11 12V2H14V12M17 12V5H20V12",
            "M1 12H23M2 10C8 10 8 2 12 2S16 10 22 10M12 6V11",
            "M3 1H21V13H3ZM3 5H21M3 9H21M9 5V13M15 5V13",
            "M3 1H21V13H3ZM12 1V13M3 5H21M6 8H9M6 10.5H9M15 8H18M15 10.5H18",
            "M2 5L7 11M7 5L2 11M10 6H15M10 9H15M18 5Q18 1 21 2Q24 3 20 7V8M20 11V11.5",
            "M2 5L7 11M7 5L2 11M16 3L10 7L16 11M21 2V12M19 4L21 2M19 12H23",
            "M2 10H16M5 13V2M5 10L13 4M12 4H14V6M20 5V11M20 2V2.5",
            "M2 4L4 2V12M8 2H12V12H8ZM16 4L18 2V12M21 4L23 2V12",
            "M6 1H3V13H6M18 1H21V13H18M8 4H10M14 4H16M8 10H10M14 10H16",
            "M3 12H19M3 12L11 2M3 12L21 4M15 3L21 4L18 9",
            "M2 6L5 11L8 6M11.5 4V5M11.5 10V11M15 5L21 11M21 5L15 11",
        ];
        let p = self.pad * 0.6;
        let a = Rect::new(p, p, self.width - 2. * p, self.height - 2. * p);
        self.scroll_thumb(&a, m.top, 6, m.items.len());
        let w = (a.w - self.em * 0.4) / 3.;
        let h = a.h / 2.;
        for (i, item) in m.items.iter().enumerate().skip(m.top).take(6) {
            let x = p + ((i - m.top) % 3) as f32 * w;
            let y = p + ((i - m.top) / 3) as f32 * h;
            let selected = i == m.index;
            if selected {
                self.parts.push(Part {
                    radius: self.em * 0.14,
                    ..bar(Rect::new(x, y, w, h))
                });
            }
            let iw = (h * 0.79).min(w * 0.63);
            self.parts.push(Part {
                r#box: Rect::new(x + (w - iw) / 2., y + h * 0.065, iw, iw * 14. / 24.),
                path: ICONS[i].into(),
                line: (iw * 0.069).max(1.),
                inverted: selected,
                ..Default::default()
            });
            self.parts.push(label(
                &item.label,
                Rect::new(x + w * 0.035, y + h * 0.523, w * 0.93, h * 0.455),
                self.em * 1.29,
                1,
                selected,
                selected,
            ));
            self.parts
                .push(hit(format!("pick/{i}"), Rect::new(x, y, w, h)));
        }
    }
    fn entries(&mut self, m: &Menu, verify: bool) {
        if m.home {
            self.home(m);
            return;
        }
        if m.stats_values() {
            self.stats(m);
            return;
        }
        let n = m.items.len();
        let check = if verify { "✓  " } else { "" };
        let area = self.status(&m.title, &format!("{check}{} / {n}", m.index + 1));
        let rows = m.rows_per_page();
        let start = (m.index / rows) * rows;
        self.scroll_thumb(&area, start, rows, n);
        let cw = area.w - if n > rows { self.em * 0.4 } else { 0. };
        let choices = m.items.iter().any(|v| v.detail == "✓");
        let rh = area.h / rows as f32;
        let size = (rh * 0.69).min(self.em * 1.28);
        for (i, item) in m.items.iter().enumerate().skip(start).take(rows) {
            let x = area.x;
            let y = area.y + (i - start) as f32 * rh;
            let selected = i == m.index;
            if selected {
                self.parts.push(Part {
                    radius: self.em * 0.16,
                    ..bar(Rect::new(x, y, cw, rh))
                })
            }
            let gap = self.em * 0.43;
            let radio = if choices { size * 1.28 } else { 0. };
            if choices {
                let s = size * 0.92;
                self.parts.push(Part {
                    r#box: Rect::new(x + gap, y + (rh - s) / 2., s, s),
                    path: "M12 2A10 10 0 1 1 11.99 2Z".into(),
                    line: (s * 0.09).max(1.),
                    inverted: selected,
                    ..Default::default()
                });
                if item.detail == "✓" {
                    self.parts.push(Part {
                        inverted: selected,
                        radius: s * 0.23,
                        ..bar(Rect::new(
                            x + gap + s * 0.27,
                            y + rh * 0.5 - s * 0.23,
                            s * 0.46,
                            s * 0.46,
                        ))
                    });
                }
            }
            let detail = if !item.detail.is_empty() && item.detail != "✓" {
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
                Rect::new(x + gap + radio, y, cw - 2. * gap - dw - radio, rh),
                size,
                0,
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
    fn answer(&mut self, c: &Calculator, mut area: Rect, size: f32) {
        let Some(answer) = &c.answer else {
            return;
        };
        let natural = c.ctx.prefs.io < 2;
        if let Some((a, b, _)) = &answer.output.extra
            && let Some((first, second)) = c.output().split_once("   ")
            && let Some((_, v)) = second.split_once('=')
        {
            let b = if b == "余数" { "R" } else { b };
            if natural {
                let sep = if c.ctx.prefs.comma { ';' } else { ',' };
                self.parts.extend(formula::relation(
                    &format!("{first}{sep}{b}={v}"),
                    true,
                    area,
                    size,
                ));
            } else {
                let x = first.split_once('=').map_or(first, |(_, v)| v);
                let rh = area.h / 2.;
                for (i, (name, value)) in [(a.as_str(), x), (b, v)].into_iter().enumerate() {
                    let y = area.y + rh * i as f32;
                    let w = if name.is_empty() { 0. } else { size * 1.75 };
                    if w > 0. {
                        self.parts.push(text(
                            &format!("{name}="),
                            Rect::new(area.x, y, w, rh),
                            size,
                            0,
                        ));
                    }
                    self.parts.push(text(
                        &value.replace('-', "−"),
                        Rect::new(area.x + w, y, area.w - w, rh),
                        size,
                        2,
                    ));
                }
            }
            return;
        }
        if let Some((s, left, right)) = c.answer_window() {
            let line = format!(
                "{}{}{}",
                if left { "◁" } else { " " },
                s,
                if right { "▷" } else { " " }
            );
            self.parts.push(text(&line, area, size, 2));
            return;
        }
        let mut out = c.output();
        if c.ctx.base == 2 && out.len() == 32 && out.is_ascii() {
            out = (0..2)
                .map(|i| {
                    (0..4)
                        .map(|j| {
                            let k = 16 * i + 4 * j;
                            &out[k..k + 4]
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        if answer.reducible() && matches!(answer.mode, Mode::Standard) {
            let w = size * 0.67;
            self.parts.push(text(
                "⇩",
                Rect::new(area.x + area.w - w, area.y, w, area.h),
                size,
                1,
            ));
            area.w -= w;
        }
        if let Some(f) = answer.factor {
            self.parts
                .extend(formula::simplified(&out, natural, f, area, size));
        } else {
            self.parts
                .extend(formula::output(&out, natural, area, size));
        }
    }
    fn multiline(&mut self, c: &Calculator, a: Rect) {
        let lines = if c.ctx.prefs.font == 1 { 6 } else { 4 };
        let rh = a.h / lines as f32;
        let result = c
            .answer
            .as_ref()
            .map_or(0, |a| 1 + usize::from(a.output.extra.is_some()));
        let (mut current, count) =
            formula::linear_input(&c.ed, result == 0, a.clone(), rh, lines - result);
        let history = if c.ed.empty() || c.prompt.is_some() {
            vec![]
        } else {
            c.recent_lines((lines - count - result) / 2)
        };
        let shift = 2. * history.len() as f32 * rh;
        for (i, (expr, value)) in history.into_iter().enumerate() {
            let y = a.y + i as f32 * rh * 2.;
            self.parts
                .push(text(&expr, Rect::new(a.x, y, a.w, rh), rh * 0.73, 0));
            self.parts
                .push(text(&value, Rect::new(a.x, y + rh, a.w, rh), rh * 0.73, 2));
        }
        for p in &mut current {
            p.r#box.y += shift;
        }
        self.parts.extend(current);
        if result > 0 {
            self.answer(
                c,
                Rect::new(
                    a.x,
                    a.y + shift + rh * count as f32,
                    a.w,
                    rh * result as f32,
                ),
                rh * 0.75,
            );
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
            marks.push("✓")
        }
        if c.manual && c.mode == 0 {
            marks.push("⇩")
        }
        if c.next_clause.is_some() {
            marks.push("暂停")
        }
        if c.answer
            .as_ref()
            .is_some_and(|v| matches!(v.mode, Mode::Eng(_)))
        {
            marks.push("◀ ENG ▶")
        }
        let (prev, next) = c.history_arrows();
        if prev {
            marks.push("△")
        }
        if next {
            marks.push("▽")
        }
        if c.mode == 7 {
            marks.push(if p.polar { "∠" } else { "i" })
        }
        if p.io < 2 {
            marks.push("√□");
        }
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
        if p.io >= 2 && c.mode != 8 && c.ed.root.iter().all(|t| t.slots.is_empty()) {
            self.multiline(c, a);
            return;
        }
        let size = self.em * 1.78;
        if c.answer.is_some() {
            let out = c.output();
            let multiple = out.lines().count() > 1 || c.ctx.base == 2;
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
            self.answer(c, bottom, size * 1.16);
        } else {
            self.parts.extend(formula::input(&c.ed, true, a, size));
        }
    }
    fn inequality(&mut self, value: &str, area: Rect, math: bool, comma: bool) {
        // Same intervals as the spoken output. Never split a mixed number
        // or a decimal comma when laying out the endpoint labels.
        let mut endpoints = Vec::new();
        let mut template = String::new();
        let mut expanded = String::new();
        let sep = if comma { "; " } else { ", " };
        for (i, interval) in value.split(" 或 ").enumerate() {
            if i > 0 {
                template.push_str(sep);
                expanded.push_str(sep);
            }
            for word in interval.split_inclusive(['<', '≤', '≠', '=', '>', '≥']) {
                let trimmed = word.trim();
                let body = trimmed
                    .trim_end_matches(['<', '≤', '≠', '=', '>', '≥'])
                    .trim();
                if body == "x" {
                    template.push('x');
                } else if !body.is_empty() {
                    let name = (b'a' + endpoints.len() as u8) as char;
                    template.push(name);
                    endpoints.push((name, body));
                }
                expanded.push_str(body);
                if let Some(op) = trimmed.chars().last().filter(|c| "<≤≠=>≥".contains(*c)) {
                    template.push(op);
                    expanded.push(op);
                }
            }
        }
        let n = if math {
            2
        } else {
            (1 + endpoints.len()).max(3)
        };
        let h = area.h / n as f32;
        self.parts.push(text(
            &template,
            Rect::new(area.x, area.y, area.w, h * 0.87),
            self.em * if math { 1.56 } else { 1.28 },
            0,
        ));
        if math {
            let lines = if measure(&expanded) > 18. {
                expanded.split(sep).collect::<Vec<_>>()
            } else {
                vec![expanded.as_str()]
            };
            let rh = area.h * 0.59 / lines.len() as f32;
            for (i, line) in lines.into_iter().enumerate() {
                self.parts.extend(formula::relation(
                    line,
                    true,
                    Rect::new(area.x, area.y + area.h * 0.41 + i as f32 * rh, area.w, rh),
                    self.em * 1.77,
                ));
            }
        } else {
            for (i, (name, v)) in endpoints.iter().enumerate() {
                let y = area.y + (i + 1) as f32 * h;
                self.parts.push(text(
                    &format!("{name}="),
                    Rect::new(area.x, y, area.w * 0.14, h),
                    self.em * 1.32,
                    0,
                ));
                self.parts.push(text(
                    v,
                    Rect::new(area.x + area.w * 0.14, y, area.w * 0.86, h),
                    self.em * 1.32,
                    2,
                ));
            }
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
            self.message(e, "按 OK、返回或 AC 修改");
            return;
        }
        if let Some(m) = c.menus.last() {
            self.entries(m, c.verify);
            return;
        }
        if let Some(p) = &c.pages {
            let line = &p.lines[p.index];
            if p.equation_choices() {
                let a = self.status(&p.title, "✓");
                let h = a.h * 0.25;
                self.parts.push(label(
                    &c.output(),
                    Rect::new(a.x, a.y, a.w, h * 1.5),
                    self.em * 1.6,
                    0,
                    false,
                    true,
                ));
                for (i, choice) in p.lines.iter().enumerate() {
                    let row = Rect::new(a.x, a.y + (2 + i) as f32 * h, a.w, h);
                    let selected = i == p.index;
                    if selected {
                        self.parts.push(bar(row.clone()));
                    }
                    let pad = self.em * 0.28;
                    self.parts.push(label(
                        &choice.label,
                        Rect::new(a.x + pad, row.y, a.w - 2. * pad, h),
                        self.em * 1.13,
                        0,
                        selected,
                        false,
                    ));
                    self.parts.push(hit(format!("confirm/{i}"), row));
                }
                return;
            }
            if p.title == "求解方程" && p.lines.len() == 2 {
                let a = self.status(&p.title, c.ctx.prefs.angle.label());
                self.parts.extend(
                    formula::input(
                        &c.solver_input(),
                        false,
                        Rect::new(a.x, a.y, a.w, a.h * 0.46),
                        self.em * 1.55,
                    )
                    .into_iter()
                    .filter(|p| p.action.is_empty()),
                );
                let rh = a.h * 0.27;
                for (i, line) in p.lines.iter().enumerate() {
                    let y = a.y + a.h * 0.46 + rh * i as f32;
                    self.parts.push(text(
                        &line.label,
                        Rect::new(a.x, y, a.w * 0.25, rh),
                        rh * 0.72,
                        0,
                    ));
                    self.parts.push(text(
                        &line.show(&c.ctx.prefs, true),
                        Rect::new(a.x + a.w * 0.25, y, a.w * 0.75, rh),
                        rh * 0.77,
                        2,
                    ));
                }
                return;
            }
            let info = if p.lines.len() == 1 {
                String::new()
            } else {
                format!(
                    "{} {} / {} {}",
                    if p.index > 0 { "△" } else { "" },
                    p.index + 1,
                    p.lines.len(),
                    if p.index + 1 < p.lines.len() {
                        "▽"
                    } else {
                        ""
                    }
                )
            };
            let poly = p.title == "多项式方程";
            let title = if poly {
                c.grid.as_ref().map_or(p.title.as_str(), |g| &g.title)
            } else {
                &p.title
            };
            let info = if poly && c.output().contains('∠') {
                format!("∠  {info}")
            } else if poly && c.output().ends_with('i') {
                format!("i  {info}")
            } else {
                info
            };
            let info = if c.verify {
                format!("✓  {info}")
            } else {
                info
            };
            let a = self.status(title, &info);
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
            if p.title == "不等式" && value.contains('x') {
                self.inequality(&value, result, c.ctx.prefs.io == 0, c.ctx.prefs.comma);
            } else if line.value.is_none() {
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
        if let Some(g) = c.answer_grid() {
            self.grid(c, &g);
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
    if c.ctx.prefs.english {
        for item in &mut lcd.parts {
            if !item.text.is_empty() {
                let label = crate::language::display(&item.text, true);
                item.font = item
                    .font
                    .min(item.r#box.w / (measure(&label) + 0.12).max(0.2));
                item.text = label.into();
            }
        }
    }
    lcd.parts
}
