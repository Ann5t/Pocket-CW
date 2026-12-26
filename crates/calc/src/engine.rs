//! Evaluation is transactional. A failed clause cannot change variables or Ans,
//! and formatting a result never re-executes its expression.
use crate::{
    catalog::{RELATIONS, VARS, constant, convert},
    editor::{Row, Token},
    format::{PREFIXES, Prefs, round_result},
    math::{choose, dec, finite, max},
    parser::{Expr, parse, precedence},
    *,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
thread_local! {static STOP:std::cell::RefCell<Option<Arc<AtomicBool>>> = const{std::cell::RefCell::new(None)};}
pub fn cancellable(cancel: Arc<AtomicBool>, run: impl FnOnce()) {
    STOP.with(|s| s.replace(Some(cancel)));
    run();
    STOP.with(|s| s.replace(None));
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Context {
    pub prefs: Prefs,
    pub ans: Value,
    pub vars: BTreeMap<String, Value>,
    pub defs: [Row; 2],
    pub base: u8,
    pub complex: bool,
    pub seed: u64,
    #[serde(skip)]
    pub fit: Option<stats::Fit>,
}
impl Default for Context {
    fn default() -> Self {
        Self {
            prefs: Prefs::default(),
            ans: Value::default(),
            vars: BTreeMap::new(),
            defs: Default::default(),
            base: 0,
            complex: false,
            fit: None,
            seed: 0x90ae3a35e1fe57d,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Output {
    pub value: Value,
    pub extra: Option<(String, String, D)>,
    #[serde(default)]
    pub summands: Option<[D; 2]>,
}
pub fn base_integer(v: D) -> Result<i32> {
    Ok(int(v.int(), i32::MIN as i64, i32::MAX as i64)? as i32)
}
pub fn base_text(v: D, b: u8) -> Result<String> {
    let n = base_integer(v)?;
    let u = n as u32;
    Ok(match b {
        2 => format!("{u:032b}"),
        8 => format!("{u:011o}"),
        16 => format!("{u:08X}"),
        10 => n.to_string(),
        _ => return Err(SYNTAX),
    })
}
impl Context {
    pub fn set(&mut self, name: &str, v: impl Into<Value>) {
        self.vars.insert(name.to_owned(), v.into().significant());
    }
    pub fn get(&self, name: &str) -> Result<Value> {
        if let Some(v) = self.vars.get(name) {
            return Ok(v.clone());
        }
        if VARS.contains(&name) {
            return Ok(ZERO.into());
        }
        Err(if name.starts_with("Mat") || name.starts_with("Vct") {
            DIM
        } else {
            SYNTAX
        })
    }
    pub fn define(&mut self, idx: usize, row: Row) -> Result<()> {
        require(idx < 2, SYNTAX)?;
        let ast = parse(&row, 0)?;
        let (name, other) = if idx == 0 { ("f", "g") } else { ("g", "f") };
        require(
            !ast.has(name)
                && !(ast.has(other) && parse(&self.defs[1 - idx], 0).is_ok_and(|t| t.has(name))),
            "循环引用",
        )?;
        self.defs[idx] = row;
        Ok(())
    }
    pub fn scalar(&self, row: &[Token]) -> Result<D> {
        self.calculate(row)?.real()
    }
    pub fn calculate(&self, row: &[Token]) -> Result<Value> {
        let ast = parse(row, self.base)?;
        Ok(self.clone().evaluate(&ast)?.value)
    }
    pub fn evaluate(&mut self, ast: &Expr) -> Result<Output> {
        self.evaluate_with_guard(ast, false)
    }
    /// Iterative solvers sample the residual between two nearby values.
    /// Rounding each sample to a display register would erase the slope.
    pub(crate) fn evaluate_with_guard(&mut self, ast: &Expr, guard: bool) -> Result<Output> {
        let mut evaluator = Evaluator {
            ctx: self,
            extra: None,
            summands: None,
            x: None,
            defs: [None, None],
            active: 0,
            nested: false,
            guard,
            remaining: 8_000_000,
        };
        let mut value = evaluator.walk(ast, 0)?.limited()?;
        if evaluator.ctx.base != 0 {
            value = d(base_integer(value.real()?)? as i64).into()
        }
        if let Value::N(z) = value
            && !evaluator.ctx.complex
        {
            z.real()?;
        }
        Ok(Output {
            value,
            extra: evaluator
                .extra
                .map(|(a, b, x)| (a, b, math::significant(x))),
            summands: evaluator.summands,
        })
    }
    pub fn execute(&mut self, row: &[Token]) -> Result<Vec<Output>> {
        let mut pending = self.clone();
        let mut results = vec![];
        for part in row.split(|t| t.tag == ":") {
            let target = part
                .last()
                .and_then(|t| t.tag.strip_prefix('→'))
                .filter(|k| *k != "t");
            let ast = parse(
                &part[..part.len() - usize::from(target.is_some())],
                pending.base,
            )?;
            let output = pending.evaluate(&ast)?;
            if let Some(name) = target {
                require(VARS.contains(&name), SYNTAX)?;
                pending.set(name, output.value.z()?);
            }
            pending.ans = output.value.clone();
            results.push(output);
        }
        *self = pending;
        Ok(results)
    }
    pub fn verify(&self, row: &[Token]) -> Result<bool> {
        // A chain has one direction. Equality comparisons form a separate
        // family, and are the only comparisons defined for complex operands.
        let mut family = None;
        for t in row.iter().filter(|t| RELATIONS.contains(&t.tag.as_str())) {
            let direction = match t.tag.as_str() {
                ">" | "≥" => 1,
                "<" | "≤" => -1,
                _ => 0,
            };
            require(family.is_none_or(|previous| previous == direction), SYNTAX)?;
            family = Some(direction);
        }
        require(family.is_some(), "无运算符")?;
        let mut start = 0;
        let mut left: Option<Z> = None;
        let mut relation = "";
        let mut valid = true;
        for i in 0..=row.len() {
            if i < row.len() && !RELATIONS.contains(&row[i].tag.as_str()) {
                continue;
            }
            let x = self.calculate(&row[start..i])?.z()?;
            if family != Some(0) {
                x.real()?;
            }
            if let Some(y) = left {
                let eq =
                    (x - y).norm() <= max(max(x.norm(), y.norm()), dec("1e-99")) * dec("1e-23");
                valid &= match relation {
                    "=" => eq,
                    "≠" => !eq,
                    "<" => !eq && y.real()? < x.real()?,
                    ">" => !eq && y.real()? > x.real()?,
                    "≤" => eq || y.real()? < x.real()?,
                    "≥" => eq || y.real()? > x.real()?,
                    _ => return Err(SYNTAX),
                }
            }
            if i < row.len() {
                left = Some(x);
                relation = &row[i].tag;
                start = i + 1;
            }
        }
        require(left.is_some(), SYNTAX)?;
        Ok(valid)
    }
    fn random(&mut self, n: u64) -> D {
        // A reproducible generator for the calculator's simulation functions.
        let mut x = self.seed.max(1);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        d(((x as u128 * n as u128) >> 64) as i64)
    }
}
struct Evaluator<'a> {
    ctx: &'a mut Context,
    extra: Option<(String, String, D)>,
    summands: Option<[D; 2]>,
    x: Option<D>,
    defs: [Option<Arc<Expr>>; 2],
    active: u8,
    nested: bool,
    guard: bool,
    remaining: i32,
}
impl Evaluator<'_> {
    fn name(&mut self, name: &str) -> Result<Value> {
        let ctx = &mut self.ctx;
        match name {
            "π" => Ok(PI.into()),
            "e" => Ok(E.into()),
            "Ans" => Ok(ctx.ans.clone()),
            "i" => {
                require(ctx.complex, SYNTAX)?;
                Ok(Z::new(ZERO, ONE).into())
            }
            "Ran#" => Ok((ctx.random(1000) / d(1000)).into()),
            "x" if self.x.is_some() => Ok(self.x.unwrap().into()),
            _ if name.starts_with("const:") => Ok(constant(&name[6..])?.into()),
            _ => ctx.get(name.strip_prefix("var:").unwrap_or(name)),
        }
    }
    fn binary(&mut self, op: &str, a: Value, b: Value) -> Result<Value> {
        if matches!(a, Value::M(_)) || matches!(b, Value::M(_)) {
            return linear::binary(op, &a, &b);
        }
        let (x, y) = (a.z()?, b.z()?);
        let ctx = &self.ctx;
        if ctx.base != 0 && matches!(op, "+" | "−" | "×" | "÷" | "and" | "or" | "xor" | "xnor")
        {
            let (i, j) = (base_integer(x.real()?)?, base_integer(y.real()?)?);
            let k = match op {
                "+" => i.checked_add(j),
                "−" => i.checked_sub(j),
                "×" => i.checked_mul(j),
                "÷" => i.checked_div(j),
                "and" => Some(i & j),
                "or" => Some(i | j),
                "xor" => Some(i ^ j),
                _ => Some(!(i ^ j)),
            }
            .ok_or(MATH)?;
            return Ok(d(k as i64).into());
        }
        Ok(match op {
            "+" | "−" => {
                let v = if op == "+" { y } else { -y };
                let add = if self.guard {
                    math::add_guarded
                } else {
                    math::add_register
                };
                Z::new(add(x.r, v.r), add(x.i, v.i)).into()
            }
            "×" => (x * y).into(),
            "÷" => x.divide(y)?.into(),
            "÷R" => {
                let (x, y) = (x.real()?, y.real()?);
                require(!y.is_zero(), MATH)?;
                if x < y || y < ZERO || x >= d(10_000_000_000) || (x % y).is_zero() {
                    return Ok((x / y).into());
                }
                self.extra = Some(("".into(), "余数".into(), x % y));
                ((x / y).int() + ZERO).into()
            }
            "^" => x.pow(y.real()?, ctx.complex)?.into(),
            "∠" => {
                require(ctx.complex, SYNTAX)?;
                Z::polar(x.real()?, y.real()?, ctx.prefs.angle)?.into()
            }
            "nPr" | "nCr" => choose(x.real()?, y.real()?, op == "nPr")?.into(),
            _ => return Err(SYNTAX),
        })
    }
    fn post(&self, op: &str, x: D) -> Result<Value> {
        let p = self.ctx.prefs;
        let v = match op {
            "!" => {
                int(x, 0, 69)?;
                choose(x, x, true)?
            }
            "%" => x / d(100),
            "°D" | "ʳ" | "ᵍ" => {
                x * match op {
                    "°D" => Angle::Degree,
                    "ʳ" => Angle::Radian,
                    _ => Angle::Grad,
                }
                .unit()
                    / p.angle.unit()
            }
            _ if op.starts_with("eng:") => {
                x * math::pow10(
                    PREFIXES
                        .iter()
                        .find(|(s, _)| *s == &op[4..])
                        .ok_or(SYNTAX)?
                        .1,
                )
            }
            "→t" => (x - self.ctx.get("x̄")?.real()?) / self.ctx.get("σx")?.real()?,
            "ŷ" | "x̂" | "x̂₁" | "x̂₂" => self.ctx.fit.ok_or(SYNTAX)?.estimate(op, x)?,
            _ if op.contains('→') => convert(op, x)?,
            _ => return Err(SYNTAX),
        };
        Ok(v.into())
    }
}
impl Evaluator<'_> {
    fn call(&mut self, op: &str, args: &[Value]) -> Result<Value> {
        let ctx = &mut self.ctx;
        let angle = ctx.prefs.angle;
        let x = args.first().ok_or(SYNTAX)?;
        let y = || args.get(1).ok_or(SYNTAX)?.real();
        let z = || args.get(2).ok_or(SYNTAX)?.real();
        if matches!(op, "Det" | "Trn" | "Identity" | "Inv" | "UnitV" | "Angle")
            || matches!(op, "abs" | "Abs") && matches!(x, Value::M(_))
        {
            return linear::function(op, args, angle);
        }
        match (op, args.len()) {
            ("dms", 1..=3) => {
                return Ok((x.real()?
                    + if args.len() > 1 { y()? / d(60) } else { ZERO }
                    + if args.len() > 2 { z()? / d(3600) } else { ZERO })
                .into());
            }
            ("mixed", 3) => {
                let f = finite(y()? / z()?)?;
                let v = x.real()?;
                return Ok(if v < ZERO { v - f } else { v + f }.into());
            }
            ("frac", 2) => return Ok(x.z()?.divide(args[1].z()?)?.into()),
            ("root", 2) => return Ok(args[1].z()?.root(x.real()?, ctx.complex)?.into()),
            ("log" | "logbase", 2) => {
                let (base, v) = (x.real()?, y()?);
                require(base > ZERO && base != ONE && v > ZERO, MATH)?;
                return Ok((v.ln() / base.ln()).into());
            }
            ("Rec" | "Pol", 2) => {
                let z = if op == "Rec" {
                    require(x.real()? >= ZERO, MATH)?;
                    Z::polar(x.real()?, y()?, angle)?
                } else {
                    let t = Z::new(x.real()?, y()?);
                    Z::new(t.norm(), t.arg(angle)?)
                }
                .limited()?;
                ctx.set("x", z.r);
                ctx.set("y", z.i);
                self.extra = Some(if op == "Pol" {
                    ("r".into(), "θ".into(), z.i)
                } else {
                    ("x".into(), "y".into(), z.i)
                });
                return Ok(z.r.into());
            }
            ("RanInt#", 2) => {
                let a = int(x.real()?, -9999999999, 9999999999)?;
                let b = int(y()?, a + 1, 9999999999)?;
                require(b - a < 10_000_000_000, MATH)?;
                return Ok((d(a) + ctx.random((b - a + 1) as u64)).into());
            }
            (_, 1) => {}
            _ => return Err(SYNTAX),
        }
        match op {
            "positive" => return Ok(x.clone()),
            "negative" => {
                return match x {
                    Value::M(m) => Ok(m.map(|v, _, _| -v)),
                    Value::N(v) => Ok((-*v).into()),
                };
            }
            "sqrt" | "√" => return Ok(x.z()?.root(d(2), ctx.complex)?.into()),
            "abs" | "Abs" => return Ok(x.z()?.norm().into()),
            "Arg" => return Ok(x.z()?.arg(angle)?.into()),
            "Conjg" => return Ok(Z::new(x.z()?.r, -x.z()?.i).into()),
            "ReP" => return Ok(x.z()?.r.into()),
            "ImP" => return Ok(x.z()?.i.into()),
            _ => {}
        }
        let v = x.real()?;
        match op {
            "sinh" | "cosh" => require(v.abs() <= dec("230.2585092"), MATH)?,
            "asinh" | "acosh" => require(v.abs() <= dec("4.999999999e99"), MATH)?,
            "atanh" => require(v.abs() <= dec("0.9999999999"), MATH)?,
            _ => {}
        }
        let r = match op {
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" => angle.trig(op, v)?,
            "sinh" => v.sinh(),
            "cosh" => v.cosh(),
            "tanh" => v.tanh(),
            "asinh" => v.asinh(),
            "acosh" => v.acosh(),
            "atanh" => v.atanh(),
            "ln" => v.ln(),
            "log" => v.log10(),
            "Int" => v.int() + ZERO,
            "Intg" => v.floor() + ZERO,
            "Not" => d((!base_integer(v)?) as i64),
            "Neg" => d(-(base_integer(v)? as i64)),
            "Rnd" => round_result(v, ctx.prefs.precision),
            "P" | "Q" | "R" => {
                let (a, b) = match op {
                    "P" => (d(-100), v),
                    "Q" => (ZERO, v.abs()),
                    _ => (v, d(100)),
                };
                let q = distribution::evaluate(3, &[a, b, ZERO, ONE])?;
                if op == "Q" && v < ZERO { -q } else { q }
            }
            _ => return Err(SYNTAX),
        };
        Ok(r.into())
    }
    fn deferred(&mut self, op: &str, args: &[Expr], depth: u8) -> Result<Value> {
        let n = if op == "diff" { 2 } else { 3 };
        require(
            !self.nested
                && (args.len() == n || matches!(op, "integral" | "diff") && args.len() == n + 1),
            SYNTAX,
        )?;
        let guard = self.guard;
        self.guard = true;
        let mut params = [ZERO; 3];
        for (v, e) in params.iter_mut().zip(&args[1..]) {
            *v = self.walk(e, depth)?.real()?
        }
        let [a, b, c] = params;
        if op == "sum" && matches!(&args[0], Expr::Name(n) if n == "x") {
            let lo = int(a, -9_999_999_999, 9_999_999_999)?;
            let hi = int(b, lo, 9_999_999_999)?;
            self.guard = guard;
            return Ok((d(hi - lo + 1) * d(lo + hi) / d(2)).into());
        }
        let old = self.x;
        self.nested = true;
        let mut f = |x: D| {
            self.x = Some(x);
            self.walk(&args[0], depth)?.real()
        };
        let r = match op {
            "integral" => {
                calculus::integral(&mut f, a, b, if args.len() == 4 { c } else { dec("1e-12") })
            }
            "diff" => {
                calculus::derivative(&mut f, a, if args.len() == 3 { b } else { dec("1e-16") })
            }
            _ => calculus::series(&mut f, a, b, op == "product"),
        };
        self.x = old;
        self.nested = false;
        self.guard = guard;
        Ok(r?.into())
    }
    fn user_function(&mut self, op: &str, args: &[Expr], depth: u8) -> Result<Value> {
        require(args.len() == 1, SYNTAX)?;
        let i = usize::from(op == "g");
        require(!self.ctx.defs[i].is_empty(), "未定义函数")?;
        require(self.active & (1 << i) == 0, "循环引用")?;
        let x = self.walk(&args[0], depth)?.real()?;
        if self.defs[i].is_none() {
            self.defs[i] = Some(Arc::new(parse(&self.ctx.defs[i], 0)?))
        }
        let ast = self.defs[i].clone().ok_or("未定义函数")?;
        let old = self.x.replace(x);
        self.active |= 1 << i;
        let v = self.walk(&ast, depth);
        self.x = old;
        self.active &= !(1 << i);
        v
    }
    fn walk(&mut self, t: &Expr, depth: u8) -> Result<Value> {
        self.remaining -= 1;
        if self.remaining & 63 == 0
            && STOP.with(|s| {
                s.borrow()
                    .as_ref()
                    .is_some_and(|c| c.load(Ordering::Relaxed))
            })
        {
            return Err("已取消");
        }
        require(self.remaining >= 0, "计算超限")?;
        require(depth < 96, "堆栈错误")?;
        let depth = depth + 1;
        let v = match t {
            Expr::Literal(x) => (*x).into(),
            Expr::Name(name) => {
                let value = self.name(name)?;
                if !self.ctx.complex
                    && let Value::N(z) = &value
                {
                    z.real()?;
                }
                value
            }
            Expr::Post(op, arg) => {
                let x = self.walk(arg, depth)?.real()?;
                self.post(op, x)?
            }
            Expr::Call(op, args) => match op.as_str() {
                "integral" | "diff" | "sum" | "product" => self.deferred(op, args, depth)?,
                "f" | "g" => self.user_function(op, args, depth)?,
                _ if precedence(op).is_some() && args.len() == 2 => {
                    let x = self.walk(&args[0], depth)?;
                    let y = self.walk(&args[1], depth)?;
                    if depth == 1
                        && self.ctx.base == 0
                        && matches!(op.as_str(), "+" | "−")
                        && let (Ok(a), Ok(b)) = (x.real(), y.real())
                    {
                        self.summands = Some([a, if op == "+" { b } else { -b }]);
                    }
                    self.binary(op, x, y)?
                }
                _ => {
                    let values = args
                        .iter()
                        .map(|arg| self.walk(arg, depth))
                        .collect::<Result<Vec<_>>>()?;
                    self.call(op, &values)?
                }
            },
        };
        if self.guard {
            v.limited()
        } else {
            v.significant().limited()
        }
    }
}
