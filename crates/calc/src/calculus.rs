//! Adaptive real calculus. Use independent nodes, not a dyadic point sample,
//! so an oscillatory function cannot masquerade as a constant on the mesh.
use crate::{
    D, ONE, Result, ZERO, d, int,
    math::{dec, finite, max},
    require,
};
use std::sync::LazyLock;
const CONVERGE: &str = "无法收敛";
// Embedded Gauss 7 / Kronrod 15 nodes and weights, following the tabulation
// in QUADPACK DQK15 (https://www.netlib.org/quadpack/dqk15.f).
static KNOTS: LazyLock<[[D; 3]; 8]> = LazyLock::new(|| {
    [
        [
            dec("0.991455371120812639206854697526329"),
            dec("0.022935322010529224963732008058970"),
            dec("0"),
        ],
        [
            dec("0.949107912342758524526189684047851"),
            dec("0.063092092629978553290700663189204"),
            dec("0.129484966168869693270611432679082"),
        ],
        [
            dec("0.864864423359769072789712788640926"),
            dec("0.104790010322250183839876322541518"),
            dec("0"),
        ],
        [
            dec("0.741531185599394439863864773280788"),
            dec("0.140653259715525918745189590510238"),
            dec("0.279705391489276667901467771423780"),
        ],
        [
            dec("0.586087235467691130294144838258730"),
            dec("0.169004726639267902826583426598550"),
            dec("0"),
        ],
        [
            dec("0.405845151377397166906606412076961"),
            dec("0.190350578064785409913256402421014"),
            dec("0.381830050505118944950369775488975"),
        ],
        [
            dec("0.207784955007898467600689403773245"),
            dec("0.204432940075298892414161999234649"),
            dec("0"),
        ],
        [
            dec("0"),
            dec("0.209482141084727828012999174891714"),
            dec("0.417959183673469387755102040816327"),
        ],
    ]
});

pub fn integral(mut f: impl FnMut(D) -> Result<D>, a: D, b: D, tol: D) -> Result<D> {
    require(tol >= dec("1e-22") && tol < ONE, crate::MATH)?;
    if a == b {
        return Ok(ZERO);
    }
    let mut panels = Vec::with_capacity(64);
    let delta = (b - a) / d(3);
    for i in 0..3 {
        panels.push((
            a + delta * d(i),
            if i == 2 { b } else { a + delta * d(i + 1) },
            0,
            tol / d(3),
        ))
    }
    let (mut sum, mut scale, mut remaining) = (ZERO, ZERO, 4500);
    let decay = dec("0.72");
    let floor = dec("1e-23");
    while let Some((left, right, depth, eps)) = panels.pop() {
        remaining -= 1;
        require(remaining > 0, CONVERGE)?;
        let mid = (left + right) / d(2);
        let h = (right - left) / d(2);
        let (mut g, mut k, mut magnitude) = (ZERO, ZERO, ZERO);
        for &[p, u, v] in KNOTS.iter() {
            let offset = h * p;
            let x = finite(f(mid + offset)?)?;
            let y = if p.is_zero() {
                ZERO
            } else {
                finite(f(mid - offset)?)?
            };
            k += u * (x + y);
            g += v * (x + y);
            magnitude += u * (x.abs() + y.abs());
        }
        let error = ((k - g) * h).abs();
        let area = finite(k * h)?;
        if error <= max(eps, area.abs() * tol) || error <= magnitude * h.abs() * floor {
            sum += area;
            scale += magnitude * h.abs();
        } else {
            require(depth < 88 && left != mid && right != mid, CONVERGE)?;
            panels.push((mid, right, depth + 1, eps * decay));
            panels.push((left, mid, depth + 1, eps * decay));
        }
    }
    finite(if sum.abs() <= scale * dec("1e-21") {
        ZERO
    } else {
        sum
    })
}
pub fn derivative(mut f: impl FnMut(D) -> Result<D>, x: D, tol: D) -> Result<D> {
    require(tol >= dec("1e-22") && tol < ONE, crate::MATH)?;
    let center = finite(f(x)?)?;
    let mut h = max(ONE, x.abs()) * dec("1e-5");
    let (mut prev, mut extrap): (Option<D>, Option<D>) = (None, None);
    for _ in 0..24 {
        let a = finite(f(x + h)?)?;
        let b = finite(f(x - h)?)?;
        let r = (a - center) / h;
        let l = (center - b) / h;
        // Direct symmetry avoids subtracting two noisy slopes at an extremum.
        let v = crate::math::add_guarded(a, -b) / (h * d(2));
        if let Some(old) = prev {
            let next = (v * d(100) - old) / d(99);
            let scale = max(ONE, next.abs());
            if let Some(last) = extrap
                && (next - last).abs() <= scale * tol
                && (r - l).abs() <= scale * dec("1e-6")
            {
                return finite(next);
            }
            extrap = Some(next);
        }
        prev = Some(v);
        h /= d(10);
    }
    Err(CONVERGE)
}
pub fn series(mut f: impl FnMut(D) -> Result<D>, a: D, b: D, product: bool) -> Result<D> {
    let lo = int(a, -9999999999, 9999999999)?;
    let hi = int(b, lo, 9999999999)?;
    // Non-trivial series use the cancellable expression evaluation budget.
    let mut out = if product { ONE } else { ZERO };
    for i in lo..=hi {
        let x = f(d(i))?;
        out = finite(if product { out * x } else { out + x })?;
    }
    Ok(out)
}
pub fn solve(f: impl FnMut(D) -> Result<D>, mut x: D) -> Result<D> {
    newton(f, &mut x)?.ok_or("无法求解")
}
/// A batch of Newton iterations. Preserve the latest estimate on exhaustion
/// to support Continue without committing it to the user's variable.
pub fn newton(mut f: impl FnMut(D) -> Result<D>, guess: &mut D) -> Result<Option<D>> {
    let mut x = *guess;
    let error = "无法求解";
    let mut y = f(x)?;
    for _ in 0..100 {
        if y.is_zero() {
            return Ok(Some(x));
        }
        let slope = derivative(&mut f, x, dec("1e-12")).map_err(|_| error)?;
        if slope.is_zero() {
            x += ONE;
            y = f(x)?;
            continue;
        }
        let dx = y / slope;
        let z = x - dx;
        require(z.abs() < dec("1e100"), error)?;
        let residual = f(z)?;
        if residual.abs() < dec("1e-20") && dx.abs() <= max(z.abs(), ONE) * dec("1e-15") {
            return Ok(Some(z));
        }
        x = z;
        y = residual;
    }
    *guess = x;
    Ok(None)
}
