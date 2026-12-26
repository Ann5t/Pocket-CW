//! A Pratt parser with separate binding power for juxtaposition. For example
//! 6 ÷ 2(1 + 2) means 6 ÷ (2 × (1 + 2)). Templates supply their own subtrees.
use crate::{
    D, MATH, Result, SYNTAX,
    catalog::RELATIONS,
    d,
    editor::{Row, Token},
    limit, require,
};
#[derive(Clone, Debug)]
pub enum Expr {
    Literal(D),
    Name(String),
    Call(String, Vec<Self>),
    Post(String, Box<Self>),
}
impl Expr {
    fn call(op: &str, values: Vec<Self>) -> Self {
        Self::Call(op.to_owned(), values)
    }
    fn power(self, exp: Self) -> Self {
        Self::call("^", vec![self, exp])
    }
    pub fn has(&self, name: &str) -> bool {
        match self {
            Self::Name(n) => n == name,
            Self::Call(n, v) => n == name || v.iter().any(|t| t.has(name)),
            Self::Post(_, v) => v.has(name),
            _ => false,
        }
    }
}
pub fn precedence(op: &str) -> Option<u8> {
    Some(match op {
        "or" | "xor" | "xnor" => 1,
        "and" => 2,
        "+" | "−" => 3,
        "×" | "÷" | "÷R" => 4,
        "•" => 5,
        "nPr" | "nCr" | "∠" => 6,
        "┘" => 10,
        "^" => 11,
        _ => return None,
    })
}
fn digit(t: &Token, b: u8) -> bool {
    t.is_digit() || b == 16 && matches!(t.tag.as_str(), "A" | "B" | "C" | "D" | "E" | "F")
}
fn post(t: &str) -> bool {
    matches!(
        t,
        "²" | "³" | "⁻¹" | "!" | "%" | "°" | "°D" | "ʳ" | "ᵍ" | "→t" | "ŷ" | "x̂" | "x̂₁" | "x̂₂"
    ) || t.starts_with("eng:")
        || !t.starts_with('→') && t.contains('→')
}
fn end(t: &str) -> bool {
    matches!(t, "," | ")" | ":") || RELATIONS.contains(&t) || t.starts_with('→') && t != "→t"
}
fn read_number(s: &str, b: u8) -> Result<D> {
    if b == 0 {
        require(s != "." && s.matches('.').count() <= 1, SYNTAX)?;
        let input = if s.starts_with('.') {
            format!("0{s}")
        } else {
            s.into()
        };
        return limit(D::parse(input.trim_end_matches('.')).ok_or(SYNTAX)?);
    }
    require(s.chars().all(|c| c.is_digit(b as u32)), SYNTAX)?;
    let v = u32::from_str_radix(s, b as u32).map_err(|_| MATH)?;
    if b == 10 {
        require(v <= 2_147_483_648, MATH)?;
        Ok(d(v as i64))
    } else {
        Ok(d(v as i32 as i64))
    }
}
struct Parser<'a> {
    row: &'a [Token],
    i: usize,
    base: u8,
}
impl Parser<'_> {
    fn number(&mut self, b: u8) -> Result<Expr> {
        let mut s = String::new();
        while let Some(t) = self.row.get(self.i)
            && digit(t, b)
        {
            s.push_str(&t.tag);
            self.i += 1
        }
        require(!s.is_empty(), SYNTAX)?;
        Ok(Expr::Literal(read_number(&s, b)?))
    }
    fn prefix(&mut self, depth: u8) -> Result<Expr> {
        let t = self.row.get(self.i).ok_or(SYNTAX)?;
        let tag = t.tag.as_str();
        if digit(t, self.base) {
            return self.number(self.base);
        }
        self.i += 1;
        if matches!(tag, "d:" | "h:" | "b:" | "o:") && self.base != 0 {
            return self.number(match tag {
                "d:" => 10,
                "h:" => 16,
                "b:" => 2,
                _ => 8,
            });
        }
        if matches!(tag, "(-)" | "−" | "+") {
            return Ok(Expr::call(
                if tag == "+" { "positive" } else { "negative" },
                vec![self.expr(9, depth + 1)?],
            ));
        }
        if let Some(name) = tag.strip_suffix('(') {
            let mut args = vec![self.expr(0, depth + 1)?];
            while self.row.get(self.i).is_some_and(|t| t.tag == ",") {
                self.i += 1;
                args.push(self.expr(0, depth + 1)?);
            }
            if let Some(close) = self.row.get(self.i) {
                require(close.tag == ")", SYNTAX)?;
                self.i += 1;
            }
            if name.is_empty() {
                require(args.len() == 1, SYNTAX)?;
                return Ok(args.remove(0));
            }
            return Ok(Expr::call(name, args));
        }
        if !t.slots.is_empty() {
            require(tag != "pow", SYNTAX)?;
            let mut slots = t
                .slots
                .iter()
                .map(|s| parse_inner(s, self.base, depth + 1))
                .collect::<Result<Vec<_>>>()?;
            if tag == "exp" {
                return Ok(Expr::Literal(d(10)).power(slots.remove(0)));
            }
            return Ok(Expr::call(tag, slots));
        }
        require(!post(tag) && !end(tag) && precedence(tag).is_none(), SYNTAX)?;
        Ok(Expr::Name(tag.into()))
    }
    fn expr(&mut self, min: u8, depth: u8) -> Result<Expr> {
        require(depth <= 45, "堆栈错误")?;
        let mut value = self.prefix(depth)?;
        while let Some(t) = self.row.get(self.i) {
            let tag = t.tag.as_str();
            if end(tag) {
                break;
            }
            if matches!(tag, "pow" | "exp") {
                if min > 11 {
                    break;
                }
                let exp = parse_inner(t.slots.first().ok_or(SYNTAX)?, self.base, depth + 1)?;
                value = if tag == "pow" {
                    value.power(exp)
                } else {
                    Expr::call("×", vec![value, Expr::Literal(d(10)).power(exp)])
                };
                self.i += 1;
                continue;
            }
            if post(tag) {
                if min
                    > if tag.contains('→') && tag != "→t" {
                        8
                    } else {
                        11
                    }
                {
                    break;
                }
                self.i += 1;
                value = match tag {
                    "²" | "³" | "⁻¹" => value.power(Expr::Literal(d(if tag == "²" {
                        2
                    } else if tag == "³" {
                        3
                    } else {
                        -1
                    }))),
                    "°" => {
                        let mut parts = vec![value];
                        while parts.len() < 3 && self.row.get(self.i).is_some_and(Token::is_digit) {
                            parts.push(self.number(0)?);
                            require(self.row.get(self.i).is_some_and(|t| t.tag == "°"), SYNTAX)?;
                            self.i += 1;
                        }
                        Expr::call("dms", parts)
                    }
                    _ => Expr::Post(tag.into(), Box::new(value)),
                };
                continue;
            }
            let bp = precedence(tag);
            let power = bp.unwrap_or(7);
            if power < min {
                break;
            }
            if bp.is_some() {
                self.i += 1
            }
            let rhs = self.expr(power + 1, depth + 1)?;
            value = if tag == "┘" {
                match value {
                    Expr::Call(ref n, ref mut args) if n == "frac" => {
                        args.push(rhs);
                        Expr::call("mixed", std::mem::take(args))
                    }
                    _ => Expr::call("frac", vec![value, rhs]),
                }
            } else {
                Expr::call(if bp.is_none() { "×" } else { tag }, vec![value, rhs])
            };
        }
        Ok(value)
    }
}
fn parse_inner(row: &[Token], base: u8, depth: u8) -> Result<Expr> {
    let mut reader = Parser { row, i: 0, base };
    let expr = reader.expr(0, depth)?;
    require(reader.i == row.len(), SYNTAX)?;
    Ok(expr)
}
pub fn parse(row: &[Token], base: u8) -> Result<Expr> {
    require(matches!(base, 0 | 2 | 8 | 10 | 16), SYNTAX)?;
    require(row.len() <= 200, "堆栈错误")?;
    parse_inner(row, base, 0)
}
pub fn approximate(row: &Row) -> bool {
    row.iter().any(|t| {
        matches!(
            t.tag.as_str(),
            "." | "diff" | "diff(" | "integral" | "integral("
        ) || t.slots.iter().any(approximate)
    })
}
