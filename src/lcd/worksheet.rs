//! Parameter lists, value tables and coefficient editors.
use super::*;
impl Lcd {
    pub(super) fn stats(&mut self, m: &Menu) {
        let n = m.items.len();
        let rows = m.rows_per_page();
        let start = m.index / rows * rows;
        let info = if n > rows {
            format!("{} / {}", start / rows + 1, n.div_ceil(rows))
        } else {
            String::new()
        };
        let a = self.status(&m.title, &info);
        let shown = rows.min(n.max(4));
        self.scroll_thumb(&a, start, shown, n);
        let rh = a.h / shown as f32;
        let size = (rh * 0.78).min(self.em * 1.45);
        for (i, item) in m.items.iter().enumerate().skip(start).take(shown) {
            let y = a.y + rh * (i - start) as f32;
            let x = a.x + a.w * 0.12;
            self.parts
                .push(text(&item.label, Rect::new(x, y, a.w * 0.22, rh), size, 0));
            self.parts.push(text(
                &format!("={}", item.detail),
                Rect::new(x + a.w * 0.22, y, a.w * 0.62, rh),
                size,
                0,
            ));
            self.parts
                .push(hit(format!("pick/{i}"), Rect::new(a.x, y, a.w, rh)));
        }
    }
    fn parameters(&mut self, c: &Calculator, g: &Grid) {
        let initial = g.kind == GridKind::Solver;
        let title = if initial {
            "输入"
        } else {
            match g.kind {
                GridKind::Range => "表格范围",
                GridKind::Verify(1 | 2) => "ax²+bx+c=0",
                GridKind::Verify(3) => "y=ax²+bx+c  最大值",
                GridKind::Verify(4) => "y=ax²+bx+c  最小值",
                _ => &g.title,
            }
        };
        let status = if c.shift {
            "S"
        } else if c.verify {
            "✓"
        } else {
            c.ctx.prefs.angle.label()
        };
        let mut a = self.status(title, status);
        let n = g.cols.len();
        let count = n + 1;
        let selected = if g.ready { n } else { g.c };
        let rh = a.h / 3.;
        if initial {
            self.parts.push(text(
                "初始值",
                Rect::new(a.x, a.y, a.w, rh),
                self.em * 1.23,
                0,
            ));
            a.y += rh;
            a.h -= rh;
        }
        let shown = if initial { 2 } else { 3 };
        let top = (selected + 1).saturating_sub(shown);
        self.scroll_thumb(&a, top, shown, count);
        let gap = self.em * 0.32;
        let w = a.w - if shown < count { gap * 2. } else { 0. };
        for i in top..(top + shown).min(count) {
            let y = a.y + (i - top) as f32 * rh;
            let row = Rect::new(a.x, y, w, rh);
            let edit = selected == i && g.editing;
            let inv = selected == i && !edit;
            if inv {
                self.parts.push(bar(row.clone()));
            }
            if i == n {
                self.parts.push(label(
                    "▶ 执行",
                    Rect::new(a.x + gap, y, w - gap, rh),
                    self.em * 1.28,
                    0,
                    inv,
                    true,
                ));
                self.parts.push(hit("EXE".into(), row));
                continue;
            }
            let name_w = if initial || matches!(g.kind, GridKind::Verify(_)) {
                self.em * 2.1
            } else {
                w * 0.29
            };
            let left = Rect::new(a.x + gap, y, name_w - gap, rh);
            self.parts
                .push(label(&g.cols[i], left, self.em * 1.25, 0, inv, true));
            let colon = if initial { "=" } else { ":" };
            self.parts.push(label(
                colon,
                Rect::new(a.x + name_w, y, self.em, rh),
                self.em * 1.32,
                1,
                inv,
                true,
            ));
            let field = Rect::new(a.x + name_w + self.em, y, w - name_w - self.em - gap, rh);
            self.parts.push(hit(format!("cell/0/{i}"), row));
            if edit {
                self.parts
                    .extend(formula::input(&c.ed, true, field, self.em * 1.45));
            } else {
                self.parts.push(label(
                    &c.cell_text(0, i),
                    field,
                    self.em * 1.4,
                    0,
                    inv,
                    false,
                ));
            }
        }
    }
    // In an equation the operators belong outside of the editable cells. A
    // negative next coefficient supplies its own sign in place of the plus.
    fn suffix(c: &Calculator, g: &Grid, r: usize, j: usize) -> String {
        use GridKind::*;
        let op = || {
            if c.cell_text(r, j + 1).starts_with('-') {
                ""
            } else {
                "+"
            }
        };
        match g.kind {
            Linear(n) if j < n => format!(
                "{}{}",
                ["x", "y", "z", "t"][j],
                if j + 1 == n { "=" } else { op() }
            ),
            Poly(n) | Ineq(n, _) if j < n => {
                format!("{}{}", ["", "x", "x²", "x³", "x⁴"][n - j], op())
            }
            Ineq(_, s) => [" >0", " <0", " ≥0", " ≤0"][s].into(),
            Ratio(i) => match (i, j) {
                (_, 0) => ":".into(),
                (0, 1) => "= X:".into(),
                (1, 1) => "=".into(),
                (1, 2) => ":X".into(),
                _ => String::new(),
            },
            _ => String::new(),
        }
    }
    fn coefficients(&mut self, c: &Calculator, g: &Grid) {
        let array = g.kind == GridKind::Array;
        let vector = g.vector();
        let title = if array {
            format!("{} =", g.title)
        } else {
            g.title.clone()
        };
        let status = if c.shift {
            "S"
        } else if c.verify {
            "✓"
        } else {
            c.ctx.prefs.angle.label()
        };
        let a = self.status(&title, status);
        let (rows, cols) = if vector {
            (g.cols.len(), 1)
        } else {
            (g.max, g.cols.len())
        };
        let foot = if g.editing { a.h * 0.42 } else { a.h * 0.30 };
        let rh = ((a.h - foot) / rows as f32).min(self.em * 2.0);
        let h = rh * rows as f32;
        let y = a.y + (a.h - foot - h) * 0.42;
        let gap = self.em * 0.14;
        let stroke = (self.em * 0.11).max(1.);
        let margin = if array { self.em * 0.76 } else { gap };
        let left = a.x + margin;
        let width = if array {
            (a.w - 2. * margin).min((cols as f32) * self.em * 7.6)
        } else {
            a.w - 2. * margin
        };
        if array {
            for (x, edge) in [
                (left - margin, left - margin),
                (left + width + margin - stroke, left + width),
            ] {
                self.parts.push(bar(Rect::new(x, y, stroke, h)));
                self.parts.push(bar(Rect::new(edge, y, margin, stroke)));
                self.parts
                    .push(bar(Rect::new(edge, y + h - stroke, margin, stroke)));
            }
        }
        let font = (rh * 0.79).min(self.em * if cols >= 4 { 1.03 } else { 1.29 });
        let cell = width / (cols as f32);
        for u in 0..rows {
            let y = y + rh * u as f32;
            for v in 0..cols {
                let (r, j) = if vector { (0, u) } else { (u, v) };
                let selected = g.r == r && g.c == j;
                let x = left + cell * v as f32;
                let suffix = Self::suffix(c, g, r, j);
                let sw = if suffix.is_empty() {
                    0.
                } else {
                    (font * (measure(&suffix) + 0.13)).min(cell * 0.55)
                };
                let body = Rect::new(x + gap, y, cell - sw - 2. * gap, rh);
                if selected {
                    self.parts.push(bar(body.clone()));
                } else if !array {
                    self.parts.push(bar(Rect::new(
                        body.x,
                        y + rh - stroke * 0.54,
                        body.w,
                        stroke * 0.54,
                    )));
                }
                let value = c.cell_text(r, j).replace('-', "−");
                self.parts.push(label(
                    &value,
                    Rect::new(body.x + gap, y, body.w - 2. * gap, rh),
                    font,
                    2,
                    selected,
                    false,
                ));
                if !suffix.is_empty() {
                    self.parts
                        .push(text(&suffix, Rect::new(x + cell - sw, y, sw, rh), font, 1));
                }
                self.parts
                    .push(hit(format!("cell/{r}/{j}"), Rect::new(x, y, cell, rh)));
            }
        }
        let lower = Rect::new(a.x, a.y + a.h - foot, a.w, foot);
        if g.editing {
            self.parts
                .extend(formula::input(&c.ed, true, lower, self.em * 1.59));
        } else {
            self.parts.extend(formula::output(
                &c.cell_text(g.r, g.c),
                false,
                lower,
                self.em * 1.68,
            ));
        }
    }
    pub(super) fn grid(&mut self, c: &Calculator, g: &Grid) {
        if matches!(
            g.kind,
            GridKind::Linear(_)
                | GridKind::Poly(_)
                | GridKind::Ineq(..)
                | GridKind::Ratio(_)
                | GridKind::Array
        ) {
            self.coefficients(c, g);
            return;
        }
        if g.parameters() {
            self.parameters(c, g);
            return;
        }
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
            4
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
}
