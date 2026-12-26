use crate::{
    D, MATH, ONE, Result, ZERO, d,
    equations::roots,
    int,
    linear::simultaneous,
    math::{dec, finite},
    require,
};
use serde::{Deserialize, Serialize};

pub const MODELS: [&str; 7] = [
    "y=ax+b",
    "y=ax²+bx+c",
    "y=a+b·ln(x)",
    "y=a·e^(bx)",
    "y=a·b^x",
    "y=a·x^b",
    "y=a+b/x",
];
pub type Values = Vec<(String, D)>;
#[derive(Clone, Copy)]
struct Sample {
    x: D,
    y: D,
    w: D,
}
fn samples(rows: &[Vec<D>], pair: bool, freq: bool) -> Result<Vec<Sample>> {
    let mut a = vec![];
    for r in rows {
        let x = finite(*r.first().ok_or(MATH)?)?;
        let y = if pair {
            finite(*r.get(1).ok_or(MATH)?)?
        } else {
            ZERO
        };
        let w = if freq {
            r.get(1 + usize::from(pair)).copied().unwrap_or(ONE)
        } else {
            ONE
        };
        if int(w, 0, 9999999999)? > 0 {
            a.push(Sample { x, y, w })
        }
    }
    require(!a.is_empty(), "请先输入数据")?;
    Ok(a)
}
fn total(a: &[Sample], f: impl Fn(&Sample) -> D) -> D {
    a.iter().fold(ZERO, |s, t| s + t.w * f(t))
}
pub fn summarize(rows: &[Vec<D>], pair: bool, freq: bool) -> Result<Values> {
    let a = samples(rows, pair, freq)?;
    let n = total(&a, |_| ONE);
    let mut out = vec![];
    let mut extremes = vec![];
    for name in if pair { &["x", "y"][..] } else { &["x"][..] } {
        let col = |t: &Sample| if *name == "x" { t.x } else { t.y };
        let sum = total(&a, col);
        let avg = sum / n;
        let sq = total(&a, |v| col(v) * col(v));
        let dev = total(&a, |v| {
            let d = col(v) - avg;
            d * d
        });
        let var = dev / n;
        let mut sorted = a.clone();
        sorted.sort_by(|u, v| {
            col(u)
                .partial_cmp(&col(v))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        out.extend([
            (if *name == "x" { "x̄" } else { "ȳ" }.into(), avg),
            (format!("Σ{name}"), sum),
            (format!("Σ{name}²"), sq),
            (format!("σ²{name}"), var),
            (format!("σ{name}"), var.sqrt()),
        ]);
        if n > ONE {
            let s = dev / (n - ONE);
            out.extend([(format!("s²{name}"), s), (format!("s{name}"), s.sqrt())]);
        }
        if *name == "x" {
            out.push(("n".into(), n))
        }
        let tail = if pair { &mut extremes } else { &mut out };
        tail.push((format!("min({name})"), col(&sorted[0])));
        if !pair {
            // Query weighted order statistics without expanding frequencies.
            let item = |mut idx: i64| -> Result<D> {
                for s in &sorted {
                    let w = s.w.to_i64().ok_or(MATH)?;
                    if idx < w {
                        return Ok(col(s));
                    }
                    idx -= w;
                }
                Err(MATH)
            };
            let median = |lo, len| -> Result<D> {
                Ok((item(lo + (len - 1) / 2)? + item(lo + len / 2)?) / d(2))
            };
            let size = n.to_i64().ok_or(MATH)?;
            let h = (size / 2).max(1);
            tail.extend([
                ("Q1".into(), median(0, h)?),
                ("Med".into(), median(0, size)?),
                ("Q3".into(), median(size - h, h)?),
            ]);
        }
        tail.push((format!("max({name})"), col(&sorted[sorted.len() - 1])));
    }
    if pair {
        out.extend([
            ("Σxy".into(), total(&a, |s| s.x * s.y)),
            ("Σx³".into(), total(&a, |s| s.x * s.x * s.x)),
            ("Σx²y".into(), total(&a, |s| s.x * s.x * s.y)),
            ("Σx⁴".into(), total(&a, |s| s.x * s.x * s.x * s.x)),
        ]);
        out.extend(extremes)
    }
    for (_, v) in &out {
        finite(*v)?;
    }
    Ok(out)
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Fit {
    pub kind: usize,
    pub a: D,
    pub b: D,
    pub c: Option<D>,
    pub r: Option<D>,
}
impl Fit {
    pub fn values(&self) -> Values {
        let mut out = vec![("a".into(), self.a), ("b".into(), self.b)];
        if let Some(v) = self.c {
            out.push(("c".into(), v))
        }
        if let Some(v) = self.r {
            out.push(("r".into(), v))
        }
        out
    }
    pub fn estimate(&self, op: &str, v: D) -> Result<D> {
        let (a, b) = (self.a, self.b);
        let y = op == "ŷ";
        let result = match (self.kind, y) {
            (0, true) => a * v + b,
            (0, false) => (v - b) / a,
            (1, true) => (a * v + b) * v + self.c.ok_or(MATH)?,
            (1, false) => {
                roots(&[a, b, self.c.ok_or(MATH)? - v])?[usize::from(op == "x̂₂")].real()?
            }
            (2, true) => a + b * v.ln(),
            (2, false) => ((v - a) / b).exp(),
            (3, true) => a * (b * v).exp(),
            (3, false) => (v / a).ln() / b,
            (4, true) => a * b.pow(&v),
            (4, false) => (v / a).ln() / b.ln(),
            (5, true) => a * v.pow(&b),
            (5, false) => (v / a).pow(&(ONE / b)),
            (6, true) => a + b / v,
            (6, false) => b / (v - a),
            _ => return Err(MATH),
        };
        finite(result)
    }
}
pub fn regression(rows: &[Vec<D>], kind: usize, freq: bool) -> Result<Fit> {
    require(kind < MODELS.len(), MATH)?;
    let mut a = samples(rows, true, freq)?;
    let n = total(&a, |_| ONE);
    let error = "无法回归";
    if kind == 1 {
        // Centering avoids losing the variation when the x origin is large.
        let x = total(&a, |s| s.x) / n;
        for t in &mut a {
            t.x -= x
        }
        let x2 = total(&a, |t| t.x * t.x);
        let x3 = total(&a, |t| t.x * t.x * t.x);
        let x4 = total(&a, |t| t.x * t.x * t.x * t.x);
        let sx = total(&a, |t| t.x);
        let sol = simultaneous(vec![
            vec![x4, x3, x2, total(&a, |t| t.x * t.x * t.y)],
            vec![x3, x2, sx, total(&a, |t| t.x * t.y)],
            vec![x2, sx, n, total(&a, |t| t.y)],
        ])
        .map_err(|_| error)?;
        return Ok(Fit {
            kind,
            a: sol[0],
            b: sol[1] - d(2) * sol[0] * x,
            c: Some(sol[2] + x * (sol[0] * x - sol[1])),
            r: None,
        });
    }
    for t in &mut a {
        if matches!(kind, 2 | 5) {
            require(t.x > ZERO, MATH)?;
            t.x = t.x.ln()
        }
        if matches!(kind, 3..=5) {
            require(t.y > ZERO, MATH)?;
            t.y = t.y.ln()
        }
        if kind == 6 {
            require(!t.x.is_zero(), MATH)?;
            t.x = ONE / t.x
        }
    }
    let x = total(&a, |s| s.x) / n;
    let y = total(&a, |s| s.y) / n;
    let xx = total(&a, |s| (s.x - x) * (s.x - x));
    let yy = total(&a, |s| (s.y - y) * (s.y - y));
    let xy = total(&a, |s| (s.x - x) * (s.y - y));
    require(!xx.is_zero(), error)?;
    let slope = finite(xy / xx)?;
    let intercept = y - slope * x;
    let r = if yy.is_zero() {
        None
    } else {
        let r = finite(xy / xx.sqrt() / yy.sqrt())?;
        Some(if (r.abs() - ONE).abs() < dec("1e-30") {
            r.signum()
        } else {
            r
        })
    };
    let (a, b) = match kind {
        0 => (slope, intercept),
        4 => (intercept.exp(), slope.exp()),
        3 | 5 => (intercept.exp(), slope),
        _ => (intercept, slope),
    };
    Ok(Fit {
        kind,
        a: finite(a)?,
        b: finite(b)?,
        c: None,
        r,
    })
}
