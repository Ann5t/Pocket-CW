use crate::{
    D, MATH, ONE, PI, Result, ZERO, d, int, limit,
    math::{dec, finite, max, min},
    require,
};
pub const NAMES: [&str; 7] = [
    "二项概率密度",
    "二项累积分布",
    "正态概率密度",
    "正态累积分布",
    "反正态累积分布",
    "泊松概率密度",
    "泊松累积分布",
];
pub const PARAMS: [&[&str]; 7] = [
    &["x", "N", "p"],
    &["x", "N", "p"],
    &["x", "μ", "σ"],
    &["下限", "上限", "μ", "σ"],
    &["区域", "μ", "σ"],
    &["x", "λ"],
    &["x", "λ"],
];
const FAIL: &str = "无法收敛";
fn safe(x: D) -> D {
    if x.abs() < dec("1e-90") {
        dec("1e-90")
    } else {
        x
    }
}
fn probability(v: D) -> Result<D> {
    require(v >= dec("-1e-16") && v <= dec("1.0000000000000001"), MATH)?;
    limit(max(ZERO, min(ONE, v)))
}
fn log_fact(n: i64) -> D {
    if n <= 30 {
        return (2..=n).fold(ONE, |s, i| s * d(i)).ln();
    }
    let x = d(n);
    let u = ONE / (x * x);
    let terms = [
        (1, 12),
        (-1, 360),
        (1, 1260),
        (-1, 1680),
        (1, 1188),
        (-691, 360360),
        (1, 156),
        (-3617, 122400),
    ];
    let corr = terms
        .iter()
        .rev()
        .fold(ZERO, |s, &(a, b)| s * u + d(a) / d(b));
    (x + ONE / d(2)) * x.ln() - x + (d(2) * PI).ln() / d(2) + corr / x
}
// Evaluate the smaller tail directly. Continued fractions avoid summing
// thousands of terms and avoid subtracting two CDFs very close to 1.
fn beta_tail(x: D, a: i64, b: i64) -> Result<D> {
    let exponent = log_fact(a + b - 1) - log_fact(a - 1) - log_fact(b - 1)
        + x.ln() * d(a)
        + (ONE - x).ln() * d(b);
    if exponent < d(-260) {
        return Ok(ZERO);
    }
    let mut c = ONE;
    let mut r = ONE / safe(ONE - x * d(a + b) / d(a + 1));
    let mut f = r;
    let eps = dec("1e-22");
    for i in 1..3000 {
        let k = 2 * i;
        let u = x * d(i) * d(b - i) / d(a + k - 1) / d(a + k);
        let v = x * d(-a - i) * d(a + b + i) / d(a + k) / d(a + k + 1);
        let mut step = ONE;
        for w in [u, v] {
            r = ONE / safe(ONE + w * r);
            c = safe(ONE + w / c);
            step = r * c;
            f *= step;
        }
        if (step - ONE).abs() < eps {
            return finite(exponent.exp() * f / d(a));
        }
    }
    Err(FAIL)
}
fn beta(x: D, a: i64, b: i64) -> Result<D> {
    if x.is_zero() || x == ONE {
        return Ok(x);
    }
    if x > d(a + 1) / d(a + b + 2) {
        Ok(ONE - beta_tail(ONE - x, b, a)?)
    } else {
        beta_tail(x, a, b)
    }
}
fn gamma_q(a: D, x: D, log_gamma: D) -> Result<D> {
    if x.is_zero() {
        return Ok(ONE);
    }
    let exponent = x.ln() * a - x - log_gamma;
    if exponent < d(-260) {
        return Ok(if x > a { ZERO } else { ONE });
    }
    let f = exponent.exp();
    let eps = dec("1e-22");
    if x < a + ONE {
        let mut term = ONE / a;
        let mut sum = term;
        for i in 1..=12000 {
            term = term * x / (a + d(i));
            sum += term;
            if term.abs() < sum.abs() * eps {
                return finite(ONE - sum * f);
            }
        }
    } else {
        let mut b = x + ONE - a;
        let mut c = dec("1e90");
        let mut r = ONE / b;
        let mut h = r;
        for i in 1..=4000 {
            let v = d(i) * (a - d(i));
            b += d(2);
            r = ONE / safe(v * r + b);
            c = safe(b + v / c);
            let t = r * c;
            h *= t;
            if (t - ONE).abs() < eps {
                return finite(f * h);
            }
        }
    }
    Err(FAIL)
}
fn normal_tail(z: D) -> Result<D> {
    if z.abs() > d(24) {
        return Ok(ZERO);
    }
    Ok(gamma_q(ONE / d(2), z * z / d(2), PI.ln() / d(2))? / d(2))
}
fn inverse(p: D) -> Result<D> {
    require(p > ZERO && p < ONE, MATH)?;
    let half = ONE / d(2);
    if p == half {
        return Ok(ZERO);
    }
    let lower = p < half;
    let goal = if lower { p } else { ONE - p };
    let (mut lo, mut hi) = (ZERO, d(24));
    for _ in 0..84 {
        let mid = (lo + hi) / d(2);
        if normal_tail(mid)? > goal {
            lo = mid
        } else {
            hi = mid
        }
    }
    Ok(if lower { -hi } else { hi })
}
pub fn validate(kind: usize, label: &str, x: D) -> Result<()> {
    finite(x)?;
    match label {
        "σ" => require(x > ZERO, "σ 必须大于 0")?,
        "λ" => require(x > ZERO, "λ 必须大于 0")?,
        "区域" => require(x >= ZERO && x <= ONE, "区域须在 0 到 1 之间")?,
        "p" => require(x >= ZERO && x <= ONE, "概率须在 0 到 1 之间")?,
        "N" | "x" if !(2..5).contains(&kind) => {
            int(x, 0, 9999999999)?;
        }
        _ => {}
    }
    Ok(())
}
pub fn evaluate(k: usize, args: &[D]) -> Result<D> {
    let names = PARAMS.get(k).ok_or(MATH)?;
    require(args.len() == names.len(), MATH)?;
    for (&x, name) in args.iter().zip(*names) {
        validate(k, name, x)?
    }
    let x = args[0];
    let a = args[1];
    let b = args.get(2).copied().unwrap_or(ZERO);
    match k {
        0 | 1 => {
            let n = int(a, 0, 9999999999)?;
            let v = int(x, 0, n)?;
            if b.is_zero() {
                return Ok(if v == 0 || k == 1 { ONE } else { ZERO });
            }
            if b == ONE {
                return Ok(if v == n { ONE } else { ZERO });
            }
            if k == 1 {
                return if v == n {
                    Ok(ONE)
                } else {
                    probability(beta(ONE - b, n - v, v + 1)?)
                };
            }
            let exponent = log_fact(n) - log_fact(v) - log_fact(n - v)
                + b.ln() * d(v)
                + (ONE - b).ln() * d(n - v);
            probability(if exponent < d(-260) {
                ZERO
            } else {
                exponent.exp()
            })
        }
        2 => {
            let z = (x - a) / b;
            if z.abs() > d(32) {
                return Ok(ZERO);
            }
            limit((z * z / d(-2)).exp() / b / (PI * d(2)).sqrt())
        }
        3 => {
            require(a >= x, MATH)?;
            let (lo, hi) = ((x - b) / args[3], (a - b) / args[3]);
            let (l, r) = (normal_tail(lo)?, normal_tail(hi)?);
            probability(if lo >= ZERO {
                l - r
            } else if hi <= ZERO {
                r - l
            } else {
                ONE - l - r
            })
        }
        4 => limit(a + b * inverse(x)?),
        5 | 6 => {
            let n = int(x, 0, 9999999999)?;
            if k == 5 {
                let t = a.ln() * d(n) - a - log_fact(n);
                probability(if t < d(-260) { ZERO } else { t.exp() })
            } else {
                probability(gamma_q(d(n + 1), a, log_fact(n))?)
            }
        }
        _ => Err(MATH),
    }
}
