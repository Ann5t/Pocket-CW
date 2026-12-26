//! Typeset natural input as nested boxes with a common mathematical axis.
//! Dimensions are in ems until the entire expression has been measured.
use crate::{
    Bounds, Part,
    lcd::{bar, hit, measure, text},
};
use pocket_calc::editor::{Editor, Path, Row, Token, face};

#[derive(Default)]
struct Typeset {
    width: f32,
    above: f32,
    below: f32,
    cursor: Option<f32>,
    parts: Vec<Part>,
}
impl Typeset {
    fn place(&mut self, mut child: Self, x: f32, y: f32) {
        self.above = self.above.max(child.above - y);
        self.below = self.below.max(child.below + y);
        self.width = self.width.max(x + child.width);
        if let Some(c) = child.cursor {
            self.cursor = Some(x + c)
        }
        for p in &mut child.parts {
            p.r#box.x += x;
            p.r#box.y += y;
        }
        self.parts.extend(child.parts)
    }
    fn push(&mut self, child: Self) {
        self.place(child, self.width, 0.)
    }
    fn pad(&mut self, d: f32) {
        self.width += d
    }
    fn rule(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.above = self.above.max(-y);
        self.below = self.below.max(y + h);
        self.parts.push(bar(Bounds::new(x, y, w, h)))
    }
    fn glyph(s: &str, em: f32) -> Self {
        let width = measure(s) * em;
        let mut t = text(
            s,
            Bounds::new(-0.08 * em, -0.64 * em, width + 0.16 * em, 1.28 * em),
            em,
            1,
        );
        t.font = em;
        Self {
            width,
            above: 0.64 * em,
            below: 0.64 * em,
            parts: vec![t],
            cursor: None,
        }
    }
    fn fraction(a: Self, b: Self, em: f32) -> Self {
        let mut result = Self::default();
        let width = a.width.max(b.width) + 0.32 * em;
        result.width = width;
        result.rule(0., -0.026 * em, width, 0.052 * em);
        let (x, y) = ((width - a.width) / 2., -a.below - 0.01 * em);
        result.place(a, x, y);
        let (x, y) = ((width - b.width) / 2., b.above + 0.01 * em);
        result.place(b, x, y);
        result
    }
    fn radical(child: Self, order: Option<Self>, em: f32) -> Self {
        let mut result = Self::default();
        if let Some(order) = order {
            let x = (order.width - 0.34 * em).max(0.);
            result.place(order, 0., -0.45 * em);
            result.width = x;
        }
        let w = 0.76 * em;
        let y = -child.above - 0.04 * em;
        let h = child.below - y;
        let x = result.width;
        let r = 24. * h / w;
        let path = format!(
            "M1 {}L6 {}L12 {}L20 {}H24",
            r - 11.,
            r - 13.,
            r - 1.,
            r / 24.
        );
        result.parts.push(Part {
            r#box: Bounds::new(x, y, w, h),
            path: path.into(),
            line: em * 0.062,
            ..Default::default()
        });
        result.rule(
            x + w * 0.82,
            y + h / 24. - 0.026 * em,
            w * 0.18 + child.width + 0.12 * em,
            em * 0.052,
        );
        result.place(child, x + w, 0.);
        result.pad(0.15 * em);
        result
    }
    fn symbol(op: &str, lower: Self, upper: Self, expr: Self, em: f32) -> Self {
        let mut out = Self::default();
        let integral = op == "integral";
        let mark = if integral {
            "∫"
        } else if op == "sum" {
            "Σ"
        } else {
            "Π"
        };
        let mut low = Self::default();
        if !integral {
            low.push(Self::glyph("𝑥=", em * 0.61))
        }
        low.push(lower);
        let size = em * if integral { 1.68 } else { 1.15 };
        let mark = Self::glyph(mark, size);
        if integral {
            let x = mark.width * 0.86;
            out.push(mark);
            let a = upper.below;
            out.place(upper, x, -0.56 * em - a * 0.46);
            let b = low.above;
            out.place(low, x * 0.63, 0.6 * em + b * 0.46);
        } else {
            let width = low.width.max(upper.width).max(mark.width);
            let dx = (width - mark.width) / 2.;
            out.place(mark, dx, 0.);
            let (x, y) = ((width - upper.width) / 2., -0.6 * em - upper.below);
            out.place(upper, x, y);
            let (x, y) = ((width - low.width) / 2., 0.6 * em + low.above);
            out.place(low, x, y);
        }
        out.pad(0.1 * em);
        out.push(Self::glyph("(", em));
        out.push(expr);
        out.push(Self::glyph(if integral { ") d𝑥" } else { ")" }, em));
        out
    }
    fn field(
        ed: &Editor,
        t: &Token,
        path: &mut Path,
        index: usize,
        em: f32,
        editing: bool,
    ) -> Self {
        let mut slot = |i: usize, size: f32| {
            path.push((index, i));
            let content = Self::row(ed, &t.slots[i], path, size, editing);
            path.pop();
            content
        };
        let mut out = Self::default();
        match t.tag.as_str() {
            "frac" | "mixed" => {
                let i = usize::from(t.tag == "mixed");
                if i == 1 {
                    out.push(slot(0, em));
                    out.pad(em * 0.07)
                }
                out.push(Self::fraction(
                    slot(i, em * 0.88),
                    slot(i + 1, em * 0.88),
                    em,
                ));
            }
            "sqrt" => out.push(Self::radical(slot(0, em), None, em)),
            "root" => {
                let order = slot(0, em * 0.62);
                out.push(Self::radical(slot(1, em), Some(order), em))
            }
            "pow" | "exp" => {
                if t.tag == "exp" {
                    out.push(Self::glyph("×10", em))
                }
                let exp = slot(0, em * 0.7);
                let y = -0.42 * em - (exp.below - 0.45 * em).max(0.);
                out.place(exp, out.width + 0.025 * em, y);
                out.pad(0.055 * em)
            }
            "logbase" => {
                out.push(Self::glyph("log", em));
                out.place(slot(0, em * 0.64), out.width, em * 0.31);
                out.push(Self::glyph("(", em));
                out.push(slot(1, em));
                out.push(Self::glyph(")", em))
            }
            "integral" | "sum" | "product" => {
                let expr = slot(0, em);
                let a = slot(1, em * 0.62);
                let b = slot(2, em * 0.62);
                out.push(Self::symbol(&t.tag, a, b, expr, em))
            }
            "diff" => {
                out.push(Self::fraction(
                    Self::glyph("d", em * 0.75),
                    Self::glyph("d𝑥", em * 0.75),
                    em,
                ));
                out.push(Self::glyph("(", em));
                out.push(slot(0, em));
                out.push(Self::glyph(")", em));
                out.rule(out.width, -out.above, em * 0.055, out.above + out.below);
                out.pad(0.12 * em);
                out.place(Self::glyph("𝑥=", em * 0.63), out.width, em * 0.43);
                out.place(slot(1, em * 0.65), out.width, em * 0.43)
            }
            "abs" => {
                let a = slot(0, em);
                let w = a.width + em * 0.32;
                for x in [0., w] {
                    out.rule(x, -a.above, em * 0.05, a.above + a.below)
                }
                out.place(a, em * 0.16, 0.);
                out.width = w + em * 0.05;
            }
            tag => {
                let s = match tag {
                    "var:A" => "𝐴",
                    "var:B" => "𝐵",
                    "var:C" => "𝐶",
                    "var:D" => "𝐷",
                    "var:E" => "𝐸",
                    "var:F" => "𝐹",
                    "x" => "𝑥",
                    "y" => "𝑦",
                    "z" => "𝑧",
                    "i" => "𝑖",
                    "f(" => "𝑓(",
                    "g(" => "𝑔(",
                    "Simp" => "▷Simp",
                    _ => face(tag),
                };
                let gap = if matches!(tag, "+" | "−" | "×" | "÷" | "=" | "<" | ">" | "≤" | "≥")
                {
                    em * 0.072
                } else {
                    0.
                };
                if s.chars().count() > 1 {
                    out.pad(0.04 * em);
                }
                out.pad(gap);
                out.push(Self::glyph(s, em));
                out.pad(gap)
            }
        }
        out
    }
    fn row(ed: &Editor, row: &Row, path: &mut Path, em: f32, editing: bool) -> Self {
        let mut out = Self {
            above: 0.65 * em,
            below: 0.65 * em,
            ..Default::default()
        };
        let mut stops = vec![0.];
        for (i, t) in row.iter().enumerate() {
            let token = Self::field(ed, t, path, i, em, editing);
            out.push(token);
            stops.push(out.width)
        }
        if row.is_empty() {
            out.width = 0.68 * em;
            if !path.is_empty() {
                out.parts.push(Part {
                    r#box: Bounds::new(0.04 * em, -0.36 * em, 0.57 * em, 0.72 * em),
                    path: "M1 1H23V29H1Z".into(),
                    line: 0.05 * em,
                    ..Default::default()
                })
            }
        }
        if editing && ed.path == *path {
            let x = stops.get(ed.pos).copied().unwrap_or(out.width);
            out.cursor = Some(x);
            if ed.overwrite || ed.wrap {
                out.rule(x, 0.51 * em, 0.54 * em, 0.08 * em)
            } else {
                out.rule(x - 0.036 * em, -0.53 * em, 0.072 * em, 1.06 * em)
            }
        }
        let mut prefix = "cursor/".to_string();
        for &(i, j) in path.iter() {
            prefix.push_str(&format!("{i}/{j}/"))
        }
        let mut targets = vec![];
        for (i, &x) in stops.iter().enumerate() {
            let l = if i > 0 {
                (x + stops[i - 1]) * 0.5
            } else {
                -0.08 * em
            };
            let r = stops
                .get(i + 1)
                .map_or(out.width + 0.2 * em, |z| (x + *z) * 0.5);
            targets.push(hit(
                format!("{prefix}{i}"),
                Bounds::new(l, -em * 0.62, r - l, em * 1.24),
            ));
        }
        targets.extend(out.parts);
        out.parts = targets;
        out
    }
    fn display(self, area: Bounds, max_size: f32, align_right: bool) -> Vec<Part> {
        let unit = (area.h / (self.above + self.below).max(0.001)).min(max_size);
        let scale = if align_right {
            unit.min(area.w / self.width.max(0.1))
        } else {
            unit.min((area.w / self.width.max(0.1)).max(max_size * 0.72))
        };
        let mut area = area;
        let bounds = area.clone();
        let marker = if !align_right && self.width * scale > area.w + 0.01 {
            (max_size * 0.54).min(area.w * 0.10)
        } else {
            0.
        };
        area.x += marker;
        area.w -= marker * 2.;
        let overflow = (self.width * scale - area.w).max(0.);
        let scroll = self.cursor.map_or(overflow, |x| {
            (x * scale - area.w * 0.86).clamp(0., overflow)
        });
        let x = if align_right {
            area.x + area.w - self.width * scale
        } else {
            area.x - scroll
        };
        let y = area.y
            + if align_right {
                area.h - self.below * scale
            } else {
                self.above * scale
            };
        let mut parts = vec![];
        for mut p in self.parts {
            let b = &mut p.r#box;
            b.x = x + b.x * scale;
            b.w *= scale;
            b.y = y + b.y * scale;
            b.h *= scale;
            if b.x + b.w < area.x || b.x > area.x + area.w {
                continue;
            }
            if !p.action.is_empty() {
                let right = (b.x + b.w).min(area.x + area.w);
                b.x = b.x.max(area.x);
                b.w = (right - b.x).max(0.);
            }
            if p.filled {
                b.h = b.h.max(1.);
                b.w = b.w.max(1.)
            }
            p.font *= scale;
            p.line = (p.line * scale).max(1.);
            parts.push(p)
        }
        if marker > 0. {
            for (left, visible) in [(true, scroll > 0.01), (false, scroll < overflow - 0.01)] {
                let x = if left {
                    bounds.x
                } else {
                    bounds.x + bounds.w - marker
                };
                parts.push(Part {
                    inverted: true,
                    ..bar(Bounds::new(x, bounds.y, marker, bounds.h))
                });
                if visible {
                    let h = (marker * 1.2).min(bounds.h);
                    parts.push(text(
                        if left { "◁" } else { "▷" },
                        Bounds::new(x, bounds.y + (bounds.h - h) * 0.5, marker, h),
                        marker,
                        1,
                    ));
                }
            }
        }
        parts
    }
}

/// Line input has a flat cursor. Split only at token boundaries and map
/// each hit target back to its absolute position in the full expression.
pub fn linear_input(
    ed: &Editor,
    editing: bool,
    area: Bounds,
    rh: f32,
    lines: usize,
) -> (Vec<Part>, usize) {
    let size = rh * 0.73;
    let mut breaks = vec![0];
    let mut used = 0.;
    for (i, token) in ed.root.iter().enumerate() {
        let width = Typeset::field(ed, token, &mut vec![], i, 1., false).width * size;
        if used + width > area.w - size * 0.15 && used > 0. {
            breaks.push(i);
            used = 0.;
        }
        used += width;
    }
    let current = if editing {
        breaks.partition_point(|&i| i <= ed.pos).saturating_sub(1)
    } else {
        breaks.len() - 1
    };
    let first = current.saturating_sub(lines - 1);
    let count = lines.min(breaks.len() - first);
    breaks.push(ed.root.len());
    let mut result = vec![];
    for i in first..first + count {
        let start = breaks[i];
        let mut view = Editor::new(ed.root[start..breaks[i + 1]].to_vec());
        view.pos = ed.pos.saturating_sub(start).min(view.root.len());
        view.overwrite = ed.overwrite;
        let row = Bounds::new(area.x, area.y + rh * (i - first) as f32, area.w, rh);
        for mut part in input(&view, editing && i == current, row, size) {
            if let Some(k) = part
                .action
                .strip_prefix("cursor/")
                .and_then(|s| s.parse::<usize>().ok())
            {
                part.action = format!("cursor/{}", start + k).into();
            }
            result.push(part);
        }
    }
    (result, count)
}
pub fn input(ed: &Editor, editable: bool, area: Bounds, size: f32) -> Vec<Part> {
    Typeset::row(ed, &ed.root, &mut vec![], 1., editable).display(area, size, false)
}
fn result_term(mut s: &str, em: f32) -> Typeset {
    let mut out = Typeset::default();
    while let Some((prefix, rest)) = s.split_once('√') {
        let end = rest.bytes().take_while(u8::is_ascii_digit).count();
        if end == 0 {
            break;
        }
        if !prefix.is_empty() {
            out.push(Typeset::glyph(prefix, em))
        }
        out.push(Typeset::radical(Typeset::glyph(&rest[..end], em), None, em));
        s = &rest[end..];
    }
    if !s.is_empty() {
        out.push(Typeset::glyph(s, em))
    }
    out
}
pub fn output(s: &str, natural: bool, area: Bounds, size: f32) -> Vec<Part> {
    let s = s.replace('-', "−");
    if s.contains('\n') {
        let n = s.lines().count() as f32;
        return s
            .lines()
            .enumerate()
            .map(|(i, row)| {
                text(
                    row,
                    Bounds::new(area.x, area.y + i as f32 * area.h / n, area.w, area.h / n),
                    size,
                    2,
                )
            })
            .collect();
    }
    result_value(&s, natural).display(area, size, true)
}

pub fn simplified(s: &str, natural: bool, factor: i64, area: Bounds, size: f32) -> Vec<Part> {
    let mut t = Typeset::glyph(&format!("F={factor},"), 0.9);
    t.pad(0.21);
    t.push(result_value(&s.replace('-', "−"), natural));
    t.display(area, size, true)
}

pub fn relation(s: &str, natural: bool, area: Bounds, size: f32) -> Vec<Part> {
    let mut t = Typeset::default();
    let mut begin = 0;
    for (pos, ch) in s.char_indices() {
        if matches!(ch, '<' | '≤' | '≠' | '=' | ';' | ',' | '>' | '≥') {
            if pos > begin {
                t.push(result_value(&s[begin..pos].replace('-', "−"), natural));
            }
            t.push(Typeset::glyph(&ch.to_string(), 1.));
            begin = pos + ch.len_utf8();
        }
    }
    if begin < s.len() {
        t.push(result_value(&s[begin..].replace('-', "−"), natural));
    }
    t.display(area, size, true)
}

fn result_value(s: &str, natural: bool) -> Typeset {
    let mut result = Typeset::default();
    // A complex answer is formatted for speech as separate real and imaginary
    // terms. Keep the common bar over both terms on the textbook display.
    if natural {
        if let Some((r, t)) = s.split_once('∠') {
            result.push(result_value(r, true));
            result.push(Typeset::glyph("∠", 1.));
            result.push(result_value(t, true));
            return result;
        }
        if let Some(z) = s.strip_suffix('i') {
            if let Some((at, sign)) = z
                .char_indices()
                .skip(1)
                .find(|(_, c)| matches!(c, '+' | '−'))
            {
                let real = &z[..at];
                let imag = &z[at + sign.len_utf8()..];
                if let (Some((a, d)), Some((b, e))) = (real.split_once('/'), imag.split_once('/'))
                    && d == e
                    && !d.is_empty()
                    && d.bytes().all(|c| c.is_ascii_digit())
                    && !a.contains(' ')
                    && !b.contains(' ')
                {
                    let coeff = if b == "1" { "" } else { b };
                    return Typeset::fraction(
                        result_term(&format!("{a}{sign}{coeff}i"), 0.84),
                        result_term(d, 0.84),
                        1.,
                    );
                }
                result.push(result_value(real, true));
                result.push(Typeset::glyph(&sign.to_string(), 1.));
                if !imag.is_empty() {
                    result.push(result_value(imag, true));
                }
            } else if !z.is_empty() {
                result.push(result_value(z, true));
            }
            result.push(Typeset::glyph("i", 1.));
            return result;
        }
    }
    if natural
        && let Some((a, b)) = s.split_once('/')
        && (!a.contains(['+', 'i', '∠', '=']) || a.starts_with('(') && a.ends_with(')'))
        && b.chars().all(|c| c.is_ascii_digit())
    {
        let mut top = a
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(a);
        if let Some(body) = a.strip_prefix('−') {
            result.push(Typeset::glyph("−", 1.));
            top = body
        }
        if let Some((w, t)) = top.split_once(' ') {
            result.push(Typeset::glyph(w, 1.));
            result.pad(0.15);
            top = t
        }
        result.push(Typeset::fraction(
            result_term(top, 0.84),
            result_term(b, 0.84),
            1.,
        ))
    } else {
        result.push(result_term(s, 1.))
    }
    result
}
