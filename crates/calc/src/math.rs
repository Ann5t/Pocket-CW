//! Decimal arithmetic and domain checks shared by every calculator application.
use crate::{D, DIM, MATH, ONE, PI, Result, ZERO, require};
use serde::{Deserialize, Serialize};

// num-bigfloat's integer conversion leaves a short mantissa. Mixing that
// with a parsed, full-width denominator loses division precision. Adding
// decimal zero normalizes the mantissa without changing the value.
pub fn d(n: i64) -> D {
    D::from(n) + ZERO
}
pub fn dec(s: &str) -> D {
    D::parse(s).expect("constant decimal literal")
}
pub fn pow10(n: i32) -> D {
    dec(&format!("1e{n}"))
}
pub fn max(a: D, b: D) -> D {
    if a >= b { a } else { b }
}
pub fn min(a: D, b: D) -> D {
    if a <= b { a } else { b }
}
pub fn finite(x: D) -> Result<D> {
    require(!x.is_inf() && !x.is_nan(), MATH)?;
    Ok(x)
}
pub fn limit(x: D) -> Result<D> {
    finite(x)?;
    require(x.abs() < dec("1e100"), MATH)?;
    Ok(if x.abs() < dec("1e-99") { ZERO } else { x })
}
pub fn int(x: D, low: i64, high: i64) -> Result<i64> {
    require(x.frac().is_zero() && x >= d(low) && x <= d(high), MATH)?;
    x.to_i64().ok_or(MATH)
}
pub fn near(a: D, b: D, tol: D) -> bool {
    (a - b).abs() <= max(a.abs(), b.abs()) * tol
}
// BigFloat has 40 significant decimal digits. Reserve its final few digits
// for accumulated rounding error. Only compare at the operands' own scale:
// a standalone 1e-99 must stay a valid, nonzero calculator input.
pub fn add_guarded(a: D, b: D) -> D {
    let result = a + b;
    if !result.is_zero()
        && (a < ZERO) != (b < ZERO)
        && result.abs() <= max(a.abs(), b.abs()) * dec("1e-37")
    {
        ZERO
    } else {
        result
    }
}

pub fn rounded(x: D) -> D {
    let v = (x.abs() + dec("0.5")).floor();
    if x < ZERO { -v } else { v }
}
pub fn choose(x: D, y: D, perm: bool) -> Result<D> {
    let a = int(x, 0, 9999999999)?;
    let b = int(y, 0, a)?;
    let mut res = ONE;
    for i in 1..=if perm { b } else { b.min(a - b) } {
        res = limit(res * d(a - i + 1) / if perm { ONE } else { d(i) })?;
    }
    Ok(res)
}

/// Continued fractions only infer an exact display from agreement across
/// nearly all available digits. Do not turn an arbitrary decimal into pi.
pub fn ratio(x: D, bound: i64) -> Option<(i64, i64)> {
    if x.is_zero() {
        return Some((0, 1));
    }
    if x.abs() > d(10_000_000_000) || x.abs() < ONE / d(bound) || x.is_nan() {
        return None;
    }
    let mut v = x.abs();
    let (mut a, mut b, mut p, mut q) = (0_i128, 1_i128, 1_i128, 0_i128);
    for _ in 0..50 {
        let n = v.int().to_i128()?;
        if n > 10_000_000_000 {
            return None;
        }
        (a, b, p, q) = (p, q, a + p * n, b + q * n);
        if q > bound as i128 || p > i64::MAX as i128 {
            return None;
        }
        let r = p as i64 * if x < ZERO { -1 } else { 1 };
        let s = q as i64;
        if near(d(r) / d(s), x, dec("1e-30")) {
            return Some((r, s));
        }
        let t = v.frac();
        if t.is_zero() {
            break;
        }
        v = ONE / t;
    }
    None
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum Angle {
    #[default]
    Degree,
    Radian,
    Grad,
}
impl Angle {
    pub fn unit(self) -> D {
        match self {
            Self::Degree => PI / d(180),
            Self::Radian => ONE,
            Self::Grad => PI / d(200),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Degree => "D",
            Self::Radian => "R",
            Self::Grad => "G",
        }
    }
    pub fn trig(self, op: &str, x: D) -> Result<D> {
        let u = self.unit();
        match op {
            "asin" => return finite(x.asin() / u),
            "acos" => return finite(x.acos() / u),
            "atan" => return finite(x.atan() / u),
            _ => {}
        }
        let (quarter, range) = match self {
            Self::Degree => (d(90), d(9_000_000_000)),
            Self::Radian => (PI / d(2), dec("157079632.7")),
            Self::Grad => (d(100), d(10_000_000_000)),
        };
        require(x.abs() < range, MATH)?;
        let q = x / quarter;
        let n = rounded(q);
        if q == n || self == Self::Radian && !n.is_zero() && near(q, n, dec("1e-37")) {
            let k = n.to_i64().ok_or(MATH)?.rem_euclid(4) as usize;
            if op == "tan" {
                require(k.is_multiple_of(2), MATH)?;
                return Ok(ZERO);
            }
            return Ok([ZERO, ONE, ZERO, -ONE][(k + usize::from(op == "cos")) % 4]);
        }
        // Reduce to [-pi/4, pi/4] before evaluating the transcendental.
        let r = (x - n * quarter) * u;
        let k = n.to_i64().ok_or(MATH)?.rem_euclid(4) as usize;
        finite(match op {
            "sin" => match k {
                0 => r.sin(),
                1 => r.cos(),
                2 => -r.sin(),
                _ => -r.cos(),
            },
            "cos" => match k {
                0 => r.cos(),
                1 => -r.sin(),
                2 => -r.cos(),
                _ => r.sin(),
            },
            "tan" => {
                if k.is_multiple_of(2) {
                    r.tan()
                } else {
                    -ONE / r.tan()
                }
            }
            _ => return Err(crate::SYNTAX),
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Z {
    pub r: D,
    pub i: D,
}
impl From<D> for Z {
    fn from(r: D) -> Self {
        Self { r, i: ZERO }
    }
}
impl std::ops::Neg for Z {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.r, -self.i)
    }
}
impl std::ops::Add for Z {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.r + b.r, self.i + b.i)
    }
}
impl std::ops::Sub for Z {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + (-b)
    }
}
impl std::ops::Mul for Z {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        if self.i.is_zero() && b.i.is_zero() {
            return Self::from(self.r * b.r);
        }
        Self::new(self.r * b.r - self.i * b.i, self.r * b.i + self.i * b.r)
    }
}
impl Z {
    pub fn new(r: D, i: D) -> Self {
        Self { r, i }
    }
    pub fn real(self) -> Result<D> {
        require(self.i.is_zero(), MATH)?;
        finite(self.r)
    }
    pub fn limited(self) -> Result<Self> {
        Ok(Self::new(limit(self.r)?, limit(self.i)?))
    }
    pub fn norm(self) -> D {
        let a = max(self.r.abs(), self.i.abs());
        let b = min(self.r.abs(), self.i.abs());
        if b.is_zero() {
            return a;
        }
        let t = b / a;
        a * (ONE + t * t).sqrt()
    }
    pub fn arg(self, angle: Angle) -> Result<D> {
        require(!self.r.is_zero() || !self.i.is_zero(), MATH)?;
        let angle_rad = if self.r.is_zero() {
            if self.i < ZERO { -PI / d(2) } else { PI / d(2) }
        } else {
            let a = (self.i / self.r).atan();
            if self.r > ZERO {
                a
            } else if self.i < ZERO {
                a - PI
            } else {
                a + PI
            }
        };
        finite(angle_rad / angle.unit())
    }
    pub fn polar(r: D, t: D, a: Angle) -> Result<Self> {
        Ok(Self::new(r * a.trig("cos", t)?, r * a.trig("sin", t)?))
    }
    pub fn divide(self, z: Self) -> Result<Self> {
        if z.i.is_zero() {
            require(!z.r.is_zero(), MATH)?;
            return Ok(Self::new(self.r / z.r, self.i / z.r));
        }
        let scale = max(z.r.abs(), z.i.abs());
        let (u, v) = (z.r / scale, z.i / scale);
        let h = u * u + v * v;
        Ok(Self::new(
            (self.r * u + self.i * v) / h / scale,
            (self.i * u - self.r * v) / h / scale,
        ))
    }
    pub fn pow(self, y: D, complex: bool) -> Result<Self> {
        if self.norm().is_zero() {
            require(y > ZERO, MATH)?;
            return Ok(ZERO.into());
        }
        if y.is_zero() {
            return Ok(ONE.into());
        }
        if y.frac().is_zero() && y.abs() <= d(10_000) {
            let mut n = y.abs().to_i64().ok_or(MATH)?;
            let mut x = if y < ZERO {
                Self::from(ONE).divide(self)?
            } else {
                self
            };
            let mut out = Self::from(ONE);
            while n > 0 {
                if n % 2 == 1 {
                    out = out * x
                }
                n /= 2;
                if n > 0 {
                    x = x * x
                }
            }
            return Ok(out);
        }
        if self.i.is_zero() {
            if self.r >= ZERO || y.frac().is_zero() {
                return Ok(finite(self.r.pow(&y))?.into());
            }
            if let Some((n, q)) = ratio(y, 999999)
                && q % 2 == 1
            {
                let v = finite(self.r.abs().pow(&y))?;
                return Ok(if n % 2 == 0 { v } else { -v }.into());
            }
        }
        require(complex, MATH)?;
        Self::polar(
            self.norm().pow(&y),
            self.arg(Angle::Radian)? * y,
            Angle::Radian,
        )
    }
    pub fn root(self, n: D, complex: bool) -> Result<Self> {
        require(!n.is_zero(), MATH)?;
        if self.i.is_zero() {
            if n == d(2) && self.r >= ZERO {
                return Ok(finite(self.r.sqrt())?.into());
            }
            if n == d(3) {
                return Ok(finite(self.r.cbrt())?.into());
            }
        }
        self.pow(ONE / n, complex)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Array {
    pub rows: Vec<Vec<D>>,
    pub vector: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    N(Z),
    M(Array),
}
impl Default for Value {
    fn default() -> Self {
        ZERO.into()
    }
}
impl From<D> for Value {
    fn from(x: D) -> Self {
        Self::N(x.into())
    }
}
impl From<Z> for Value {
    fn from(x: Z) -> Self {
        Self::N(x)
    }
}
impl From<Array> for Value {
    fn from(x: Array) -> Self {
        Self::M(x)
    }
}
impl Value {
    pub fn z(&self) -> Result<Z> {
        match self {
            Self::N(x) => Ok(*x),
            _ => Err(DIM),
        }
    }
    pub fn real(&self) -> Result<D> {
        self.z()?.real()
    }
    pub fn array(&self) -> Result<&Array> {
        match self {
            Self::M(m) => Ok(m),
            _ => Err(DIM),
        }
    }
    pub fn limited(mut self) -> Result<Self> {
        match &mut self {
            Self::N(x) => *x = x.limited()?,
            Self::M(m) => {
                for cell in m.rows.iter_mut().flatten() {
                    *cell = limit(*cell)?
                }
            }
        }
        Ok(self)
    }
}
