//! Real root isolation on monotone intervals and a stable quadratic solver.
//! Candidate roots must pass a residual check against the original polynomial.
use crate::{
    D, MATH, ONE, Result, SYNTAX, Z, ZERO, d,
    format::{self, Mode, Prefs},
    math::{dec, finite, max},
    require,
};
use std::cmp::Ordering;
const FAIL: &str = "无法收敛";
pub fn polynomial(a: &[D], x: D) -> D {
    a.iter().fold(ZERO, |s, t| s * x + t)
}
pub fn derivative(a: &[D]) -> Vec<D> {
    a.iter()
        .take(a.len().saturating_sub(1))
        .enumerate()
        .map(|(i, t)| *t * d((a.len() - i - 1) as i64))
        .collect()
}
fn scale(a: &[D], x: D) -> D {
    a.iter().fold(ZERO, |s, t| s * x.abs() + t.abs())
}
fn cmp(a: &D, b: &D) -> Ordering {
    a.partial_cmp(b).unwrap_or(Ordering::Equal)
}
fn quadratic(a: D, b: D, c: D) -> Result<[Z; 2]> {
    let delta = finite(b * b - a * c * d(4))?;
    if delta < ZERO {
        let r = -b / (a * d(2));
        let i = (-delta).sqrt() / (a.abs() * d(2));
        return Ok([Z::new(r, i), Z::new(r, -i)]);
    }
    // Choose the branch that adds magnitudes, then recover the other
    // root using their product. Subtracting nearly equal terms loses it.
    let q = if b < ZERO {
        delta.sqrt() - b
    } else {
        -delta.sqrt() - b
    } / d(2);
    if q.is_zero() {
        return Ok([ZERO.into(); 2]);
    }
    Ok([finite(q / a)?.into(), finite(c / q)?.into()])
}
fn near_zero(a: &[D], x: D) -> bool {
    polynomial(a, x).abs() <= scale(a, x) * dec("1e-33")
}
fn bracket(a: &[D], mut l: D, mut r: D) -> Result<D> {
    let neg = polynomial(a, l) < ZERO;
    for _ in 0..920 {
        let mid = (l + r) / d(2);
        let v = finite(polynomial(a, mid))?;
        if v.is_zero() || mid == l || mid == r {
            return Ok(mid);
        }
        if (v < ZERO) == neg { l = mid } else { r = mid }
    }
    Err(FAIL)
}
fn isolate(a: &[D]) -> Result<Vec<D>> {
    let n = a.len() - 1;
    if n == 1 {
        return Ok(vec![finite(-a[1] / a[0])?]);
    }
    if n == 2 {
        let mut roots = quadratic(a[0], a[1], a[2])?
            .iter()
            .filter_map(|z| z.real().ok())
            .collect::<Vec<_>>();
        roots.sort_by(cmp);
        return Ok(roots);
    }
    if a[n].is_zero() {
        let mut roots = isolate(&a[..n])?;
        roots.push(ZERO);
        roots.sort_by(cmp);
        return Ok(roots);
    }
    let stationary = isolate(&derivative(a))?;
    let mut bound = ZERO;
    for (i, t) in a[1..].iter().enumerate() {
        if t.is_zero() {
            continue;
        }
        let v = finite((*t / a[0]).abs())?;
        let mag = if i == 0 {
            v
        } else {
            v.pow(&(ONE / d((i + 1) as i64)))
        };
        bound = max(bound, finite(mag)?);
    }
    bound = finite(bound * d(2) + ONE)?;
    let mut points = vec![-bound];
    points.extend(&stationary);
    points.dedup();
    points.push(bound);
    let mut roots = vec![];
    let mut prev = false;
    for i in 1..points.len() {
        let (l, r) = (points[i - 1], points[i]);
        let repeated = i < points.len() - 1 && near_zero(a, r);
        if repeated {
            let copies = 1 + stationary.iter().filter(|&&v| v == r).count();
            roots.extend(std::iter::repeat_n(r, copies));
        } else if !prev && (polynomial(a, l) < ZERO) != (polynomial(a, r) < ZERO) {
            roots.push(bracket(a, l, r)?);
        }
        prev = repeated;
    }
    Ok(roots)
}
fn conjugates(a: &[D]) -> Result<Vec<Z>> {
    // Factor the depressed quartic into two real-coefficient quadratics.
    let (b, c, k, e) = (a[1] / a[0], a[2] / a[0], a[3] / a[0], a[4] / a[0]);
    let p = c - b * b * d(3) / d(8);
    let q = k - b * c / d(2) + b * b * b / d(8);
    let r = e - b * k / d(4) + b * b * c / d(16) - b * b * b * b * d(3) / d(256);
    let z = *isolate(&[ONE, p * d(2), p * p - r * d(4), -q * q])?
        .last()
        .ok_or(FAIL)?;
    require(z >= ZERO, FAIL)?;
    let pairs = if z.is_zero() {
        let [u, v] = quadratic(ONE, p, r)?;
        [(ZERO, -u.real()?), (ZERO, -v.real()?)]
    } else {
        let m = z.sqrt();
        let s = p + z;
        let t = q / m;
        [(m, (s - t) / d(2)), (-m, (s + t) / d(2))]
    };
    let mut xs = vec![];
    for (v, w) in pairs {
        for x in quadratic(ONE, v, w)? {
            xs.push(x - Z::from(b / d(4)))
        }
    }
    Ok(xs)
}
fn normalized(a: &[D]) -> Result<Vec<D>> {
    require((3..=5).contains(&a.len()) && !a[0].is_zero(), MATH)?;
    let mut m = ZERO;
    for &x in a {
        m = max(m, finite(x)?.abs())
    }
    if m > dec("1e30") || m < dec("1e-25") {
        let mut out = vec![];
        for &x in a {
            let t = finite(x / m)?;
            require(x.is_zero() || !t.is_zero(), FAIL)?;
            out.push(t)
        }
        return Ok(out);
    }
    Ok(a.to_vec())
}
pub fn roots(input: &[D]) -> Result<Vec<Z>> {
    let a = normalized(input)?;
    let mut real = isolate(&a)?;
    let mut xs: Vec<Z> = real.iter().copied().map(Z::from).collect();
    if xs.len() < a.len() - 1 {
        if a.len() == 5 && xs.is_empty() {
            xs = conjugates(&a)?
        } else {
            real.sort_by(|x, y| cmp(&x.abs(), &y.abs()));
            let mut reduced = a.clone();
            for r in real {
                let mut b = vec![reduced[0]];
                for &v in &reduced[1..reduced.len() - 1] {
                    b.push(b[b.len() - 1] * r + v)
                }
                reduced = b
            }
            require(reduced.len() == 3, FAIL)?;
            xs.extend(quadratic(reduced[0], reduced[1], reduced[2])?);
        }
    }
    require(xs.len() == a.len() - 1, FAIL)?;
    for x in &mut xs {
        let residual = a.iter().fold(Z::from(ZERO), |s, &v| s * (*x) + Z::from(v));
        let size = finite(scale(&a, x.norm()))?;
        require(finite(residual.norm())? <= size * dec("1e-21"), FAIL)?;
        *x = x.limited()?
    }
    xs.sort_by(|a, b| {
        b.i.is_zero()
            .cmp(&a.i.is_zero())
            .then(cmp(&b.r, &a.r))
            .then(cmp(&b.i, &a.i))
    });
    Ok(xs)
}
pub fn extrema(a: &[D]) -> Result<Vec<(bool, D, D)>> {
    require((3..=5).contains(&a.len()) && !a[0].is_zero(), MATH)?;
    let da = derivative(a);
    let dd = derivative(&da);
    let mut out = vec![];
    for x in isolate(&da)? {
        if !near_zero(&dd, x) {
            out.push((polynomial(&dd, x) < ZERO, x, finite(polynomial(a, x))?))
        }
    }
    Ok(out)
}
pub fn inequality(input: &[D], sign: &str, prefs: &Prefs) -> Result<String> {
    require(matches!(sign, "<" | ">" | "≤" | "≥"), SYNTAX)?;
    let a = normalized(input)?;
    let xs = isolate(&a)?;
    let mut unique = xs.clone();
    unique.dedup();
    let eq = matches!(sign, "≤" | "≥");
    let positive = matches!(sign, ">" | "≥");
    let mut accepted = vec![(a[0] > ZERO) == positive];
    for x in unique.iter().rev() {
        let odd = xs.iter().filter(|y| *y == x).count() % 2 == 1;
        accepted.insert(0, accepted[0] ^ odd)
    }
    let label = |i: usize| format::real(unique[i], prefs, Mode::Standard);
    if !eq && unique.len() == 1 && accepted.iter().all(|&a| a) {
        return Ok(format!("x ≠ {}", label(0)?));
    }
    let mut good = vec![];
    for (i, &yes) in accepted.iter().enumerate() {
        good.push(yes);
        if i < unique.len() {
            good.push(eq)
        }
    }
    let mut parts = vec![];
    let mut i = 0;
    while i < good.len() {
        if !good[i] {
            i += 1;
            continue;
        }
        let lo = i;
        while i + 1 < good.len() && good[i + 1] {
            i += 1
        }
        if lo == 0 && i == good.len() - 1 {
            return Ok("全体实数".into());
        }
        if lo == i && i % 2 == 1 {
            parts.push(format!("x = {}", label(i / 2)?))
        } else {
            let mut term = String::new();
            if lo > 0 {
                term += &label((lo - 1) / 2)?;
                term += if lo % 2 == 1 { " ≤ " } else { " < " }
            }
            term.push('x');
            if i + 1 < good.len() {
                term += if i % 2 == 1 { " ≤ " } else { " < " };
                term += &label(i / 2)?
            }
            parts.push(term)
        }
        i += 1;
    }
    Ok(if parts.is_empty() {
        "无解".into()
    } else {
        parts.join(" 或 ")
    })
}
