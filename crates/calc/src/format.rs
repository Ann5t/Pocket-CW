use crate::{
    Angle, D, MATH, ONE, PI, Result, Value, Z, ZERO, d, int,
    math::{dec, finite, pow10, ratio, rounded},
    require,
};
use serde::{Deserialize, Serialize};

pub const PREFIXES: [(&str, i32); 11] = [
    ("f", -15),
    ("p", -12),
    ("n", -9),
    ("μ", -6),
    ("m", -3),
    ("k", 3),
    ("M", 6),
    ("G", 9),
    ("T", 12),
    ("P", 15),
    ("E", 18),
];
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub enum Precision {
    #[default]
    Norm1,
    Norm2,
    Fix(u8),
    Sci(u8),
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Prefs {
    pub io: u8,
    pub angle: Angle,
    pub precision: Precision,
    pub eng: bool,
    pub mixed: bool,
    pub polar: bool,
    pub comma: bool,
    pub groups: bool,
    pub contrast: u8,
    pub font: u8,
    pub english: bool,
    pub haptic: bool,
    pub dark: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            io: 0,
            angle: Angle::default(),
            precision: Precision::default(),
            eng: false,
            mixed: false,
            polar: false,
            comma: false,
            groups: false,
            contrast: 2,
            font: 0,
            english: false,
            haptic: true,
            dark: false,
        }
    }
}
#[derive(Serialize, Deserialize, Copy, Clone, Debug, Default, PartialEq)]
pub enum Mode {
    #[default]
    Standard,
    Decimal,
    Mixed,
    Improper,
    Eng(i8),
    EngFixed(i8),
    Dms,
    Factor,
    Polar,
    Cart,
}
pub fn superscript(x: i64) -> String {
    x.to_string()
        .bytes()
        .map(|b| {
            if b == b'-' {
                '⁻'
            } else {
                ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][(b - b'0') as usize]
            }
        })
        .collect()
}
fn exponent(x: D) -> i32 {
    x.to_string()
        .split_once('e')
        .and_then(|(_, s)| s.parse().ok())
        .unwrap_or(0)
}
pub fn round_result(x: D, precision: Precision) -> D {
    if x.is_zero() {
        return ZERO;
    }
    let n = match precision {
        Precision::Fix(n) => -(n.min(9) as i32),
        Precision::Sci(n) => exponent(x) + 1 - i32::from(n.clamp(1, 10)),
        _ => exponent(x) - 9,
    };
    let factor = pow10(n);
    rounded(x / factor) * factor
}
fn as_string(x: D, exp: i32, places: Option<usize>, p: &Prefs) -> String {
    let s = x.abs().to_string();
    let mut digits = s.split('e').next().unwrap().replace('.', "");
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    let mut a = if exp < 0 {
        "0".into()
    } else {
        let n = 1 + exp as usize;
        format!("{:0<width$}", &digits[..n.min(digits.len())], width = n)
    };
    let mut b = if exp < 0 {
        format!("{}{}", "0".repeat((-exp - 1) as usize), digits)
    } else {
        digits.get(1 + exp as usize..).unwrap_or("").into()
    };
    if let Some(places) = places {
        b.truncate(places);
        b.push_str(&"0".repeat(places - b.len()))
    }
    if p.groups {
        let mut k = a.len();
        while k > 3 {
            k -= 3;
            a.insert(k, ' ')
        }
    }
    if x < ZERO {
        a.insert(0, '-')
    }
    if !b.is_empty() {
        a.push(if p.comma { ',' } else { '.' });
        a.push_str(&b)
    }
    a
}
pub fn raw(x: D) -> String {
    if x.is_zero() {
        return "0".into();
    }
    let exp = exponent(x);
    if !(-12..=22).contains(&exp) {
        format!("{}e{exp}", as_string(x, 0, None, &Prefs::default()))
    } else {
        as_string(x, exp, None, &Prefs::default())
    }
}
pub fn decimal(x: D, p: &Prefs, eng: Option<i8>) -> String {
    use Precision::*;
    let sci = matches!(p.precision, Sci(_));
    let fix = matches!(p.precision, Fix(_));
    let v = if fix && x.abs() >= d(10_000_000_000) {
        round_result(x, Norm1)
    } else if fix {
        round_result(round_result(x, p.precision), Norm1)
    } else {
        round_result(x, p.precision)
    };
    let e = exponent(v);
    let ee = e.div_euclid(3) * 3;
    if let Some(offset) = eng {
        let exponent = ee + (offset as i32) * 3;
        if p.eng {
            let mantissa = as_string(v, e - exponent, None, p);
            if exponent == 0 {
                return mantissa;
            }
            if let Some((prefix, _)) = PREFIXES.iter().find(|(_, n)| *n == exponent) {
                return format!("{mantissa}{prefix}");
            }
        }
        return format!(
            "{}×10{}",
            as_string(v, e - exponent, None, p),
            superscript(exponent as i64)
        );
    }
    if p.eng
        && let Some((prefix, _)) = PREFIXES.iter().find(|(_, n)| *n == ee)
    {
        return format!("{}{prefix}", as_string(v, e - ee, None, p));
    }
    if sci || e >= 10 || (!fix && e < if p.precision == Norm2 { -9 } else { -2 }) {
        let places = if let Sci(n) = p.precision {
            Some(n.clamp(1, 10) as usize - 1)
        } else {
            None
        };
        return format!("{}×10{}", as_string(v, 0, places, p), superscript(e as i64));
    }
    let places = if let Fix(n) = p.precision {
        Some(n.min(9) as usize)
    } else {
        None
    };
    as_string(v, e, places, p)
}
fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b)
    }
    a
}
fn coeff(n: i64) -> String {
    match n {
        1 => "".into(),
        -1 => "-".into(),
        _ => n.to_string(),
    }
}
fn den(n: i64) -> String {
    if n == 1 {
        String::new()
    } else {
        format!("/{n}")
    }
}
fn exact(x: D, p: &Prefs, mode: Mode) -> Option<String> {
    if let Some((a, b)) = ratio(x, 99999999) {
        if b == 1 {
            return None;
        }
        let mixed = mode == Mode::Mixed || mode == Mode::Standard && p.mixed;
        let s = if mixed && a.abs() > b {
            format!("{} {}/{b}", a / b, a.abs() % b)
        } else {
            format!("{a}/{b}")
        };
        // The ten-character limit is measured with the mixed representation
        // even when the selected output is an improper fraction.
        let display_len = if a.abs() > b {
            format!("{} {}/{b}", a.abs() / b, a.abs() % b).len()
        } else {
            s.trim_start_matches('-').len()
        };
        if display_len <= 10 {
            return Some(s);
        }
    }
    if mode != Mode::Standard || p.io >= 2 || x.abs() >= d(1_000_000) {
        return None;
    }
    if let Some((a, b)) = ratio(x / PI, 9999)
        && a != 0
        && a.abs() <= 99999
    {
        return Some(format!("{}π{}", coeff(a), den(b)));
    }
    let term = radical(x)?;
    Some(format!("{}{}", term.numerator(1), den(term.den)))
}

// Keep a second summand only when it comes directly from evaluation or
// the quadratic formula. Never guess a symbolic decomposition from digits.
struct Term {
    coeff: i64,
    root: i64,
    den: i64,
}
impl Term {
    fn numerator(&self, scale: i64) -> String {
        let k = self.coeff * scale;
        if self.root == 1 {
            k.to_string()
        } else {
            format!("{}√{}", coeff(k), self.root)
        }
    }
    fn from_value(x: D) -> Option<Self> {
        if let Some((a, b)) = ratio(x, 9999) {
            return (a != 0 && a.abs() <= 99999).then_some(Self {
                coeff: a,
                root: 1,
                den: b,
            });
        }
        radical(x)
    }
}
fn radical(x: D) -> Option<Term> {
    let (a, b) = ratio(x * x, 10000)?;
    if a == 0 || a >= 10_000_000 {
        return None;
    }
    let mut n = a * b;
    let mut k = 1;
    let mut i = 2;
    while i * i <= n {
        while n % (i * i) == 0 {
            k *= i;
            n /= i * i
        }
        i += 1;
    }
    let g = gcd(k, b);
    if n > 1 && n < 1000 && k / g < 100 && b / g < 100 {
        return Some(Term {
            coeff: k / g * if x < ZERO { -1 } else { 1 },
            root: n,
            den: b / g,
        });
    }
    None
}
pub fn sum_display(x: D, parts: Option<[D; 2]>, p: &Prefs, mode: Mode) -> Option<String> {
    let [left, right] = parts?;
    if mode != Mode::Standard
        || p.io >= 2
        || x.is_zero()
        || !crate::math::near(left + right, x, dec("1e-22"))
    {
        return None;
    }
    let a = Term::from_value(left)?;
    let b = Term::from_value(right)?;
    if a.root == b.root {
        return None;
    }
    let common = a.den / gcd(a.den, b.den) * b.den;
    if common >= 100
        || a.coeff.abs() * (common / a.den) >= 100
        || b.coeff.abs() * (common / b.den) >= 100
    {
        return None;
    }
    let first = a.numerator(common / a.den);
    let last = b.numerator(common / b.den);
    let op = if b.coeff < 0 { "" } else { "+" };
    let top = format!("{first}{op}{last}");
    if top.len() > 27 {
        return None;
    }
    Some(if common == 1 {
        top
    } else {
        format!("({top})/{common}")
    })
}

fn factors(x: D) -> Result<String> {
    let mut n = int(x, 2, 9999999999)?;
    let mut k = 2;
    let mut parts = vec![];
    while k <= 999 && k * k <= n {
        let mut m = 0;
        while n % k == 0 {
            m += 1;
            n /= k
        }
        if m > 0 {
            parts.push(format!(
                "{k}{}",
                if m > 1 { superscript(m) } else { String::new() }
            ))
        }
        k += if k == 2 { 1 } else { 2 };
    }
    if n > 1 {
        parts.push(if n >= 1_018_081 {
            format!("({n})")
        } else {
            n.to_string()
        })
    }
    Ok(parts.join("×"))
}
pub fn sexagesimal(x: D) -> Result<String> {
    require(x.abs() < d(10000000), MATH)?;
    let s = rounded(x.abs() * d(360000)).to_i64().ok_or(MATH)?;
    Ok(format!(
        "{}{}°{}′{}″",
        if x < ZERO { "-" } else { "" },
        s / 360000,
        (s / 6000) % 60,
        raw(d(s % 6000) / d(100))
    ))
}
pub fn real(x: D, p: &Prefs, mode: Mode) -> Result<String> {
    finite(x)?;
    match mode {
        Mode::Factor => return factors(x),
        Mode::Dms => return sexagesimal(x),
        Mode::Eng(i) | Mode::EngFixed(i) => return Ok(decimal(x, p, Some(i))),
        Mode::Standard | Mode::Improper | Mode::Mixed => {
            if let Some(s) = exact(x, p, mode) {
                return Ok(s);
            }
        }
        _ => {}
    };
    Ok(decimal(x, p, None))
}
pub fn complex(z: Z, p: &Prefs, mode: Mode) -> Result<String> {
    if z.i.is_zero() && mode != Mode::Polar {
        return real(z.r, p, mode);
    }
    let f = |v| {
        real(
            v,
            p,
            if mode == Mode::Decimal {
                Mode::Decimal
            } else {
                Mode::Standard
            },
        )
    };
    if mode == Mode::Polar || p.polar && mode != Mode::Cart {
        return Ok(format!("{}∠{}", f(z.norm())?, f(z.arg(p.angle)?)?));
    }
    let a = if z.r.is_zero() {
        String::new()
    } else {
        f(z.r)?
    };
    let sign = if z.i < ZERO {
        "-"
    } else if z.r.is_zero() {
        ""
    } else {
        "+"
    };
    let b = if z.i.abs() == ONE {
        String::new()
    } else {
        f(z.i.abs())?
    };
    Ok(format!("{a}{sign}{b}i"))
}
pub fn value(v: &Value, p: &Prefs, mode: Mode) -> Result<String> {
    match v {
        Value::N(z) => complex(*z, p, mode),
        Value::M(m) => m
            .rows
            .iter()
            .map(|r| {
                Ok(format!(
                    "[{}]",
                    r.iter()
                        .map(|x| real(*x, p, mode))
                        .collect::<Result<Vec<_>>>()?
                        .join("  ")
                ))
            })
            .collect::<Result<Vec<_>>>()
            .map(|rows| rows.join("\n")),
    }
}
pub fn float(x: f64) -> Result<D> {
    require(x.is_finite(), MATH)?;
    Ok(dec(&x.to_string()))
}
