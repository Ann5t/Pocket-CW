//! Decimal arithmetic and domain checks shared by every calculator application.
use crate::{D, DIM, MATH, ONE, PI, Result, ZERO, require};
use serde::{Deserialize, Serialize};

// num-bigfloat's integer conversion leaves a short mantissa. Mixing that
// with a parsed, full-width denominator loses division precision. Adding
// decimal zero normalizes the mantissa without changing the value.
pub fn d(n: i64) -> D {
    D::from(n) + ZERO
}
/// BigFloat stops scanning after 40 significant digits, even before an
/// exponent or the end of the integer part. Normalize long inputs first.
pub fn parse_decimal(s: &str) -> Option<D> {
    if s.len() <= 40 {
        return D::parse(s);
    }
    let (number, exponent) = match s.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i32>().ok()?),
        None => (s, 0),
    };
    let sign = if number.starts_with('-') { "-" } else { "" };
    let number = number.strip_prefix(['+', '-']).unwrap_or(number);
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    let digits = format!("{whole}{fraction}");
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let nonzero = digits.trim_start_matches('0');
    if nonzero.is_empty() {
        return Some(ZERO);
    }
    let mut power = exponent.checked_add(nonzero.len() as i32 - fraction.len() as i32 - 1)?;
    let mut mant = nonzero.as_bytes()[..nonzero.len().min(40)].to_vec();
    if nonzero.as_bytes().get(40).is_some_and(|c| *c >= b'5') {
        if let Some(i) = mant.iter().rposition(|c| *c != b'9') {
            mant[i] += 1;
            mant.truncate(i + 1);
        } else {
            mant = vec![b'1'];
            power = power.checked_add(1)?;
        }
    }
    let m = std::str::from_utf8(&mant).ok()?;
    D::parse(&format!("{sign}{}.{}e{power}", &m[..1], &m[1..]))
}

pub fn dec(s: &str) -> D {
    parse_decimal(s).expect("constant decimal literal")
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
/// An expression node and its published result have 23 significant decimal
/// digits. Keep guard digits inside numerical algorithms (e.g. quadrature).
/// Shift the exponent instead of multiplying by 10^k, which could overflow
/// or underflow near either end of the calculator's supported range.
pub fn significant(mut x: D) -> D {
    const DIGITS: usize = 23;
    let n = x.get_mantissa_len();
    if n <= DIGITS || x.is_zero() {
        return x;
    }
    let e = x.get_exponent();
    x.set_exponent(-(n as i8));
    let mut v = x.round(DIGITS, num_bigfloat::RoundingMode::FromZero);
    let carry = v.get_exponent() + n as i8;
    v.set_exponent(e.saturating_add(carry));
    v
}
pub fn limit(x: D) -> Result<D> {
    finite(x)?;
    static MAX_MAGNITUDE: std::sync::LazyLock<D> =
        std::sync::LazyLock::new(|| dec("9.999999999e99"));
    require(x.abs() <= *MAX_MAGNITUDE, MATH)?;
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
    add_at_precision(a, b, dec("1e-37"))
}
// Cancellation on the trailing digit of a quotient, e.g. (1/3)×3−1.
// This relative threshold leaves 1+10^-22−1 intact.
pub(crate) fn add_register(a: D, b: D) -> D {
    add_at_precision(a, b, dec("1e-23"))
}
fn add_at_precision(a: D, b: D, tolerance: D) -> D {
    let result = a + b;
    if !result.is_zero()
        && (a < ZERO) != (b < ZERO)
        && result.abs() <= max(a.abs(), b.abs()) * tolerance
    {
        ZERO
    } else {
        result
    }
}

pub fn rounded(x: D) -> D {
    // Normalize the shortened mantissa returned by floor before further arithmetic.
    let v = (x.abs() + dec("0.5")).floor() + ZERO;
    if x < ZERO { -v } else { v }
}
pub fn choose(x: D, y: D, perm: bool) -> Result<D> {
    let a = int(x, 0, 9999999999)?;
    let b = int(y, 0, a)?;
    // The calculator also limits the smaller undivided factorial ratio.
    let mut res = ONE;
    let mut numerator = ONE;
    for i in 1..=if perm { b } else { b.min(a - b) } {
        numerator = limit(numerator * d(a - i + 1))?;
        res = if perm {
            numerator
        } else {
            limit(res * d(a - i + 1) / d(i))?
        };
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
        if near(d(r) / d(s), x, dec("2e-22")) {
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
        if (q - n).is_zero() || self == Self::Radian && !n.is_zero() && near(q, n, dec("1e-22")) {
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
                1 => r.abs().cos(),
                2 => -r.sin(),
                _ => -r.abs().cos(),
            },
            "cos" => match k {
                0 => r.abs().cos(),
                1 => -r.sin(),
                2 => -r.abs().cos(),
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
        if self.i.is_zero() {
            if self.r == d(10) {
                require(y <= dec("99.99999999"), MATH)?;
            }
            // A real power below 10^-99 normally underflows to zero. When
            // y log10(|x|) itself is outside the input range it is an error.
            if y.abs() >= dec("1e98") {
                let order = y * self.r.abs().log10();
                require(order > -dec("1e100") && order < d(100), MATH)?;
            }
        }
        if !self.i.is_zero() && y.frac().is_zero() {
            require(y.abs() < d(10_000_000_000), MATH)?;
        }
        if y.frac().is_zero() && (y.abs() <= d(10_000) || !self.i.is_zero()) {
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
            if let Some((n, q)) = ratio(y, 9_999_999_999)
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
    pub(crate) fn significant(mut self) -> Self {
        match &mut self {
            Self::N(z) => {
                z.r = significant(z.r);
                z.i = significant(z.i);
            }
            Self::M(m) => {
                for cell in m.rows.iter_mut().flatten() {
                    *cell = significant(*cell);
                }
            }
        }
        self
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
