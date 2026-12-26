//! A1:E45. Cells without '=' store a value. Formula cells retain a token
//! tree and are evaluated in dependency order with a per-pass cache.
use crate::{
    D, Result, ZERO, d,
    editor::{Row, Token, count},
    engine::Context,
    format::{Precision, round_result},
    limit,
    math::{max, min},
    require,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const WIDTH: usize = 5;
pub const HEIGHT: usize = 45;
const OUTSIDE: &str = "单元格超出范围";
const AREA: &str = "请使用 A1:A3 格式";
pub const COLS: [&str; WIDTH] = ["A", "B", "C", "D", "E"];
pub fn key(r: usize, c: usize) -> usize {
    r * WIDTH + c
}
pub fn name(k: usize) -> String {
    format!("{}{}", COLS[k % WIDTH], k / WIDTH + 1)
}
pub fn chars(s: &str) -> Row {
    s.chars().map(|c| Token::new(&c.to_string())).collect()
}
struct Reference {
    k: usize,
    end: usize,
    abs_col: bool,
    abs_row: bool,
}
fn reference(row: &[Token], mut i: usize) -> Result<Option<Reference>> {
    let dollar = |i| row.get(i).is_some_and(|t: &Token| t.tag == "$");
    let abs_col = dollar(i);
    i += usize::from(abs_col);
    let Some(t) = row.get(i) else { return Ok(None) };
    let Some(c) = COLS.iter().position(|&col| col == t.tag) else {
        return Ok(None);
    };
    i += 1;
    let abs_row = dollar(i);
    i += usize::from(abs_row);
    let start = i;
    let mut r = 0;
    while let Some(t) = row.get(i)
        && t.is_digit()
        && t.tag != "."
    {
        r = r * 10 + (t.tag.as_bytes()[0] - b'0') as usize;
        i += 1;
        require(r <= HEIGHT, OUTSIDE)?;
    }
    if i == start {
        return Ok(None);
    }
    require(r > 0, OUTSIDE)?;
    Ok(Some(Reference {
        k: key(r - 1, c),
        end: i,
        abs_row,
        abs_col,
    }))
}
pub fn address(row: &[Token]) -> Result<usize> {
    let v = reference(row, 0)?.ok_or(OUTSIDE)?;
    require(v.end == row.len(), OUTSIDE)?;
    Ok(v.k)
}
fn range(row: &[Token]) -> Result<(usize, usize)> {
    let a = reference(row, 0)?.ok_or(AREA)?;
    require(row.get(a.end).is_some_and(|v| v.tag == ":"), AREA)?;
    let b = reference(row, a.end + 1)?.ok_or(AREA)?;
    require(b.end == row.len(), AREA)?;
    Ok((a.k, b.k))
}
pub fn validate_area(row: &[Token]) -> Result<()> {
    range(row).map(|_| ())
}
fn rectangle(a: usize, b: usize) -> impl Iterator<Item = usize> {
    let (r, s, c, t) = (a / WIDTH, b / WIDTH, a % WIDTH, b % WIDTH);
    (r.min(s)..=r.max(s)).flat_map(move |i| (c.min(t)..=c.max(t)).map(move |j| key(i, j)))
}
pub fn offset(row: &[Token], dy: i32, dx: i32) -> Result<Row> {
    let mut out = vec![];
    let mut i = 0;
    while i < row.len() {
        if let Some(v) = reference(row, i)? {
            let r = (v.k / WIDTH) as i32 + if v.abs_row { 0 } else { dy };
            let c = (v.k % WIDTH) as i32 + if v.abs_col { 0 } else { dx };
            if v.abs_col {
                out.push(Token::new("$"))
            }
            out.push(Token::new(COLS.get(c as usize).copied().unwrap_or("?")));
            if v.abs_row {
                out.push(Token::new("$"))
            }
            if (0..HEIGHT as i32).contains(&r) {
                out.extend(chars(&(r + 1).to_string()));
            } else {
                out.push(Token::new("?"));
            }
            i = v.end;
        } else {
            let mut t = row[i].clone();
            for s in &mut t.slots {
                *s = offset(s, dy, dx)?
            }
            out.push(t);
            i += 1
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cell {
    pub row: Row,
    pub value: Option<D>,
}
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Sheet {
    pub cells: BTreeMap<usize, Cell>,
    // None means automatic recalculation. In manual mode this records the
    // last shown formula values, including failures, across app restarts.
    #[serde(default)]
    frozen: Option<BTreeMap<usize, Option<D>>>,
    // Automatic recalculation is triggered by a cell edit, not by painting
    // the sheet or changing an external angle/variable/function.
    #[serde(default)]
    computed: BTreeMap<usize, Option<D>>,
}
pub struct Pass<'a> {
    sheet: &'a Sheet,
    env: &'a Context,
    cache: BTreeMap<usize, Result<D>>,
}
impl Pass<'_> {
    fn expand(
        &self,
        row: &[Token],
        env: &mut Context,
        mut deps: Option<&mut BTreeSet<usize>>,
    ) -> Result<Row> {
        let mut out = vec![];
        let mut i = 0;
        while i < row.len() {
            let t = &row[i];
            if matches!(t.tag.as_str(), "Min(" | "Max(" | "Sum(" | "Mean(") {
                let end = row[i + 1..]
                    .iter()
                    .position(|s| s.tag == ")")
                    .map_or(row.len(), |j| i + 1 + j);
                let (a, b) = range(&row[i + 1..end])?;
                let keys = rectangle(a, b).filter(|k| self.sheet.cells.contains_key(k));
                if let Some(d) = deps.as_deref_mut() {
                    d.extend(keys)
                } else {
                    let values = keys.map(|k| self.lookup(k)).collect::<Result<Vec<_>>>()?;
                    require(!values.is_empty() || t.tag == "Sum(", "范围内没有数据")?;
                    let sum = values.iter().fold(ZERO, |s, &v| s + v);
                    let value = match t.tag.as_str() {
                        "Min(" => values.iter().copied().fold(values[0], min),
                        "Max(" => values.iter().copied().fold(values[0], max),
                        "Mean(" => sum / d(values.len() as i64),
                        _ => sum,
                    };
                    let label = format!("@group{}", env.vars.len());
                    env.set(&label, value);
                    out.push(Token::new(&label))
                }
                i = end + 1;
            } else if let Some(v) = reference(row, i)? {
                if let Some(d) = deps.as_deref_mut() {
                    d.insert(v.k);
                } else {
                    let label = format!("@{}", v.k);
                    env.set(&label, self.lookup(v.k)?);
                    out.push(Token::new(&label));
                }
                i = v.end;
            } else {
                let mut t = t.clone();
                for s in &mut t.slots {
                    *s = self.expand(s, env, deps.as_deref_mut())?
                }
                out.push(t);
                i += 1
            }
        }
        Ok(out)
    }
    fn lookup(&self, k: usize) -> Result<D> {
        match self.sheet.cells.get(&k) {
            None => Ok(ZERO),
            Some(Cell { value: Some(x), .. }) => Ok(*x),
            _ => self.cache.get(&k).copied().unwrap_or(Err("循环引用")),
        }
    }
    fn depends(&self, row: &[Token]) -> Result<BTreeSet<usize>> {
        let mut set = BTreeSet::new();
        self.expand(row, &mut Context::default(), Some(&mut set))?;
        Ok(set)
    }
    fn compute(&self, row: &[Token]) -> Result<D> {
        let mut env = self.env.clone();
        let expanded = self.expand(row, &mut env, None)?;
        env.scalar(&expanded)
    }
    pub fn read(&mut self, k: usize) -> Result<D> {
        require(k < WIDTH * HEIGHT, OUTSIDE)?;
        let mut visiting = BTreeSet::new();
        let mut stack = vec![(k, false)];
        while let Some((idx, done)) = stack.pop() {
            if self.cache.contains_key(&idx) {
                continue;
            }
            let Some(cell) = self.sheet.cells.get(&idx) else {
                continue;
            };
            if cell.value.is_some() {
                continue;
            }
            let expr = cell.row.get(1..).ok_or(crate::SYNTAX)?;
            if done {
                visiting.remove(&idx);
                let v = self.compute(expr);
                self.cache.insert(idx, v);
                continue;
            }
            require(visiting.insert(idx), "循环引用")?;
            stack.push((idx, true));
            for dep in self.depends(expr)? {
                stack.push((dep, false))
            }
        }
        self.lookup(k)
    }
}
impl Sheet {
    pub fn automatic(&self) -> bool {
        self.frozen.is_none()
    }

    pub fn set_automatic(&mut self, enabled: bool, env: &Context) {
        if enabled && !self.automatic() {
            self.frozen = None;
            self.recalculate(env);
        } else if !enabled && self.automatic() {
            self.frozen = Some(std::mem::take(&mut self.computed));
        }
    }

    pub fn recalculate(&mut self, env: &Context) {
        let mut pass = self.pass(env);
        let values = self
            .cells
            .iter()
            .filter(|(_, cell)| cell.value.is_none())
            .map(|(&k, _)| (k, pass.read(k).ok()))
            .collect();
        *self.frozen.as_mut().unwrap_or(&mut self.computed) = values;
    }

    pub fn display(&self, k: usize, env: &Context) -> Result<D> {
        if let Some(value) = self.frozen.as_ref().unwrap_or(&self.computed).get(&k) {
            return value.ok_or(crate::MATH);
        }
        self.pass(env).read(k)
    }

    pub fn clear(&mut self) {
        self.cells.clear();
        self.computed.clear();
        if let Some(values) = &mut self.frozen {
            values.clear()
        }
    }

    pub fn remove(&mut self, k: usize) {
        self.cells.remove(&k);
        self.computed.clear();
        if let Some(values) = &mut self.frozen {
            values.remove(&k);
        }
    }

    pub fn used(&self) -> usize {
        self.cells
            .values()
            .map(|c| {
                if c.value.is_some() {
                    14
                } else {
                    count(&c.row) + 15
                }
            })
            .sum()
    }
    pub fn pass<'a>(&'a self, env: &'a Context) -> Pass<'a> {
        Pass {
            sheet: self,
            env,
            cache: BTreeMap::new(),
        }
    }
    pub fn edit(&mut self, k: usize, row: Row, env: &Context) -> Result<()> {
        require(k < WIDTH * HEIGHT, OUTSIDE)?;
        require(count(&row) <= 49, "单元格超过 49 字节")?;
        if row.is_empty() {
            self.remove(k);
            if self.automatic() {
                self.recalculate(env);
            }
            return Ok(());
        }
        let value = if row[0].tag == "=" {
            None
        } else {
            let mut pass = self.pass(env);
            for dep in pass.depends(&row)? {
                pass.read(dep)?;
            }
            Some(limit(round_result(pass.compute(&row)?, Precision::Norm1))?)
        };
        let before = self.cells.insert(k, Cell { row, value });
        match require(self.used() <= 1700, "存储器已满").and_then(|_| self.pass(env).read(k)) {
            Err(e) => {
                self.cells.remove(&k);
                if let Some(cell) = before {
                    self.cells.insert(k, cell);
                }
                return Err(e);
            }
            Ok(v) => {
                if let Some(cache) = &mut self.frozen {
                    if value.is_none() {
                        cache.insert(k, Some(v));
                    } else {
                        cache.remove(&k);
                    }
                } else {
                    self.recalculate(env);
                }
            }
        }
        Ok(())
    }
    pub fn fill(&mut self, row: &[Token], area: &[Token], env: &Context) -> Result<()> {
        let (a, b) = range(area)?;
        let mut next = self.clone();
        for k in rectangle(a, b) {
            next.edit(
                k,
                offset(
                    row,
                    (k / WIDTH) as i32 - (a / WIDTH) as i32,
                    (k % WIDTH) as i32 - (a % WIDTH) as i32,
                )?,
                env,
            )?
        }
        *self = next;
        Ok(())
    }
    pub fn paste(&mut self, src: usize, dest: usize, cut: bool, env: &Context) -> Result<()> {
        require(src < WIDTH * HEIGHT && dest < WIDTH * HEIGHT, OUTSIDE)?;
        if src == dest {
            return Ok(());
        }
        let mut next = self.clone();
        let cell = next.cells.get(&src).cloned().ok_or("单元格为空")?;
        if cut {
            next.remove(src);
        }
        if cell.value.is_some() {
            next.remove(dest);
            next.cells.insert(dest, cell);
            require(next.used() <= 1700, "存储器已满")?
        } else {
            let row = if cut {
                cell.row
            } else {
                offset(
                    &cell.row,
                    (dest / WIDTH) as i32 - (src / WIDTH) as i32,
                    (dest % WIDTH) as i32 - (src % WIDTH) as i32,
                )?
            };
            if crate::editor::plain(&row).contains('?') {
                require(count(&row) <= 49, "单元格超过 49 字节")?;
                next.cells.insert(dest, Cell { row, value: None });
                require(next.used() <= 1700, "存储器已满")?;
                if let Some(values) = next.frozen.as_mut() {
                    values.insert(dest, None);
                }
            } else {
                next.edit(dest, row, env)?;
            }
        }
        if next.automatic() {
            next.recalculate(env);
        }
        *self = next;
        Ok(())
    }
}
pub fn table(start: D, end: D, step: D, dual: bool) -> Result<Vec<D>> {
    require(!step.is_zero() && (end - start) * step >= ZERO, "步长错误")?;
    let n = ((end - start) / step).floor() + d(1);
    require(
        n <= d(if dual { 30 } else { 45 }),
        if dual {
            "表格范围超出 30 行"
        } else {
            "表格范围超出 45 行"
        },
    )?;
    (0..n.to_i64().ok_or("步长错误")?)
        .map(|i| limit(start + d(i) * step))
        .collect()
}
