//! The cursor is a gap between tokens. A path names the nested template and
//! field containing that gap, so exiting an exponent cannot add digits to it.
use crate::Result;
use serde::{Deserialize, Serialize};

pub type Row = Vec<Token>;
pub type Path = Vec<(usize, usize)>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub tag: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slots: Vec<Row>,
}

impl Token {
    pub fn new(tag: &str) -> Self {
        let n = match tag {
            "sqrt" | "abs" | "pow" | "exp" => 1,
            "frac" | "root" | "logbase" | "diff" => 2,
            "mixed" | "integral" | "sum" | "product" => 3,
            _ => 0,
        };
        Self {
            tag: tag.into(),
            slots: vec![vec![]; n],
        }
    }
    pub fn is_digit(&self) -> bool {
        self.tag == "." || (self.tag.len() == 1 && self.tag.as_bytes()[0].is_ascii_digit())
    }
    pub fn is_open(&self) -> bool {
        self.tag.ends_with('(')
    }
}

pub fn tokens(s: &str) -> Row {
    s.split_whitespace().map(Token::new).collect()
}
pub fn number(s: &str) -> Row {
    let mut row = vec![];
    let (a, b) = s
        .split_once(['e', 'E'])
        .map_or((s, None), |(a, b)| (a, Some(b)));
    for c in a.chars() {
        if c == '-' {
            row.push(Token::new("(-)"))
        } else {
            row.push(Token::new(&c.to_string()))
        }
    }
    if let Some(e) = b {
        let mut exp = Token::new("exp");
        exp.slots[0] = number(e.trim_start_matches('+'));
        row.push(exp);
    }
    row
}
pub fn count(row: &[Token]) -> usize {
    row.iter()
        .map(|t| 1 + t.slots.iter().map(|s| count(s)).sum::<usize>())
        .sum()
}
pub fn valid(row: &[Token], level: usize) -> bool {
    level <= 12
        && row.len() <= 200
        && row.iter().all(|t| {
            t.tag.len() <= 96
                && t.slots.len() == Token::new(&t.tag).slots.len()
                && t.slots.iter().all(|s| valid(s, level + 1))
        })
}
pub fn at<'a>(row: &'a Row, path: &[(usize, usize)]) -> Option<&'a Row> {
    path.iter()
        .try_fold(row, |r, &(k, s)| r.get(k)?.slots.get(s))
}
fn at_mut<'a>(row: &'a mut Row, path: &[(usize, usize)]) -> &'a mut Row {
    path.iter().fold(row, |r, &(k, s)| &mut r[k].slots[s])
}
pub fn face(tag: &str) -> &str {
    if let Some((_, s)) = tag.split_once(':')
        && ["var:", "const:", "eng:"]
            .iter()
            .any(|prefix| tag.starts_with(prefix))
    {
        return s;
    }
    match tag {
        "(-)" => "−",
        "asin(" => "sin⁻¹(",
        "acos(" => "cos⁻¹(",
        "atan(" => "tan⁻¹(",
        "asinh(" => "sinh⁻¹(",
        "acosh(" => "cosh⁻¹(",
        "atanh(" => "tanh⁻¹(",
        "integral(" => "∫(",
        "diff(" => "d/dx(",
        "sum(" => "Σ(",
        "product(" => "Π(",
        "°D" => "°",
        "d:" => "d",
        "o:" => "o",
        "b:" => "b",
        "h:" => "h",
        t => t,
    }
}
pub fn plain(row: &[Token]) -> String {
    row.iter()
        .map(|t| {
            let v = t.slots.iter().map(|s| plain(s)).collect::<Vec<_>>();
            match (t.tag.as_str(), v.as_slice()) {
                ("frac", [x, y]) => format!("({x})/({y})"),
                ("mixed", [x, y, z]) => format!("{x} {y}/{z}"),
                ("sqrt", [x]) => format!("√({x})"),
                ("root", [x, y]) => format!("{x}√({y})"),
                ("pow", [x]) => format!("^({x})"),
                ("exp", [x]) => format!("×10^({x})"),
                ("logbase", [x, y]) => format!("log({x},{y})"),
                ("abs", [x]) => format!("|{x}|"),
                ("integral", [x, y, z]) => format!("∫({x},{y},{z})"),
                ("diff", [x, y]) => format!("d/dx({x},{y})"),
                ("sum", [x, y, z]) => format!("Σ({x},{y},{z})"),
                ("product", [x, y, z]) => format!("Π({x},{y},{z})"),
                _ => face(&t.tag).to_owned(),
            }
        })
        .collect()
}
fn previous(row: &Row, mut i: usize) -> usize {
    while i > 0
        && matches!(
            row[i - 1].tag.as_str(),
            "²" | "³" | "⁻¹" | "!" | "%" | "pow" | "exp"
        )
    {
        i -= 1;
    }
    if i == 0 {
        return i;
    }
    let t = &row[i - 1];
    if t.is_digit() {
        while i > 0 && row[i - 1].is_digit() {
            i -= 1
        }
    } else if t.tag == ")" {
        let mut n = 1;
        i -= 1;
        while i > 0 && n > 0 {
            i -= 1;
            if row[i].tag == ")" {
                n += 1
            } else if row[i].is_open() {
                n -= 1
            }
        }
    } else if !t.is_open()
        && !matches!(
            t.tag.as_str(),
            "+" | "−" | "×" | "÷" | "(-)" | "," | "=" | ":"
        )
    {
        i -= 1
    }
    i
}
fn next(row: &Row, i: usize) -> usize {
    let mut end = i + 1;
    if row[i].is_digit() {
        while end < row.len() && row[end].is_digit() {
            end += 1
        }
    }
    if row[i].is_open() {
        let mut depth = 1;
        while end < row.len() && depth > 0 {
            if row[end].is_open() {
                depth += 1
            } else if row[end].tag == ")" {
                depth -= 1
            }
            end += 1
        }
    }
    while end < row.len()
        && matches!(
            row[end].tag.as_str(),
            "²" | "³" | "⁻¹" | "!" | "%" | "pow" | "exp"
        )
    {
        end += 1;
    }
    end
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Editor {
    pub root: Row,
    pub path: Path,
    pub pos: usize,
    pub wrap: bool,
    pub overwrite: bool,
    #[serde(skip)]
    undo: Option<(Row, Path, usize)>,
}
impl Editor {
    pub fn new(root: Row) -> Self {
        Self {
            pos: root.len(),
            root,
            ..Self::default()
        }
    }
    pub fn text(&self) -> String {
        plain(&self.root)
    }
    pub fn empty(&self) -> bool {
        self.root.is_empty()
    }
    pub fn valid(&self) -> bool {
        valid(&self.root, 0)
            && count(&self.root) <= 200
            && at(&self.root, &self.path).is_some_and(|r| self.pos <= r.len())
    }
    pub fn row(&self) -> &Row {
        at(&self.root, &self.path).expect("valid cursor")
    }
    fn row_mut(&mut self) -> &mut Row {
        at_mut(&mut self.root, &self.path)
    }
    fn take(&mut self) {
        self.undo = Some((self.root.clone(), self.path.clone(), self.pos))
    }
    pub fn undo(&mut self) {
        if let Some((root, path, pos)) = self.undo.take() {
            self.take();
            self.root = root;
            self.path = path;
            self.pos = pos;
            self.wrap = false
        }
    }
    pub fn set(&mut self, path: Path, pos: usize) {
        if let Some(r) = at(&self.root, &path) {
            self.pos = pos.min(r.len());
            self.path = path;
            self.wrap = false
        }
    }
    pub fn exit(&mut self, right: bool) {
        self.wrap = false;
        self.pos = if let Some((k, _)) = self.path.pop() {
            k + usize::from(right)
        } else if right {
            self.root.len()
        } else {
            0
        };
    }
    pub fn horizontal(&mut self, right: bool) {
        self.wrap = false;
        let idx = if right {
            Some(self.pos)
        } else {
            self.pos.checked_sub(1)
        };
        if let Some(k) = idx
            && let Some(t) = self.row().get(k)
        {
            if !t.slots.is_empty() {
                let s = if right { 0 } else { t.slots.len() - 1 };
                self.path.push((k, s));
                self.pos = if right { 0 } else { self.row().len() };
            } else {
                self.pos = k + usize::from(right)
            }
        } else if let Some((k, s)) = self.path.last().copied() {
            let n = self.path.len() - 1;
            let len = at(&self.root, &self.path[..n]).unwrap()[k].slots.len();
            // In a stacked fraction, horizontal arrows leave the template
            // at the outside edges. Up/down move between its two rows.
            let stacked = at(&self.root, &self.path[..n]).unwrap()[k].tag == "frac";
            if !stacked && (right && s + 1 < len || !right && s > 0) {
                self.path[n].1 = if right { s + 1 } else { s - 1 };
                self.pos = if right { 0 } else { self.row().len() };
            } else {
                self.exit(right)
            }
        }
    }
    pub fn vertical(&mut self, up: bool) -> bool {
        for n in (0..self.path.len()).rev() {
            let (k, s) = self.path[n];
            let token = &at(&self.root, &self.path[..n]).unwrap()[k];
            let next = match token.tag.as_str() {
                "frac" | "mixed" => token.slots.len() - if up { 2 } else { 1 },
                "integral" | "sum" | "product" => {
                    if up {
                        2
                    } else {
                        1
                    }
                }
                "diff" | "root" | "logbase" => usize::from(!up),
                _ => continue,
            };
            if s != next {
                self.path.truncate(n + 1);
                self.path[n].1 = next;
                self.pos = self.row().len();
                self.wrap = false;
                return true;
            }
        }
        false
    }
    pub fn insert(&mut self, tag: &str) -> Result<()> {
        let mut t = Token::new(tag);
        if count(&self.root) >= 200 || (!t.slots.is_empty() && self.path.len() >= 12) {
            return Err("堆栈错误");
        }
        self.take();
        let p = self.pos;
        let wrap = self.wrap && p < self.row().len();
        self.wrap = false;
        if t.slots.is_empty() {
            if wrap && t.is_open() {
                let end = next(self.row(), p);
                self.row_mut().insert(end, Token::new(")"));
            }
            if self.overwrite && !wrap && p < self.row().len() {
                self.row_mut().remove(p);
            }
            self.row_mut().insert(p, t);
            self.pos += 1;
        } else {
            let mut start = p;
            let mut slot = 0;
            if wrap {
                let end = next(self.row(), p);
                t.slots[usize::from(tag == "root")] = self.row_mut().drain(p..end).collect();
            } else if matches!(tag, "frac" | "mixed" | "root") && p > 0 {
                start = previous(self.row(), p);
                if start < p {
                    t.slots[0] = self.row_mut().drain(start..p).collect();
                    slot = 1
                }
            }
            self.row_mut().insert(start, t);
            self.path.push((start, slot));
            self.pos = 0;
        }
        if !self.valid() {
            self.undo();
            self.undo = None;
            return Err("堆栈错误");
        }
        Ok(())
    }
    /// Locate the offending field without evaluating the expression again
    /// (it may contain random values or an expensive integral).
    pub fn locate_error(&mut self, kind: &str) {
        fn locate(row: &Row, kind: &str, path: &mut Path) -> Option<usize> {
            let mut depth = 0i32;
            for (i, t) in row.iter().enumerate() {
                for (j, slot) in t.slots.iter().enumerate() {
                    path.push((i, j));
                    if slot.is_empty() || t.tag == "frac" && j == 1 && plain(slot) == "0" {
                        return Some(slot.len());
                    }
                    if let Some(pos) = locate(slot, kind, path) {
                        return Some(pos);
                    }
                    path.pop();
                }
                if t.is_open() {
                    depth += 1;
                }
                if t.tag == ")" {
                    depth -= 1;
                    if depth < 0 {
                        return Some(i + 1);
                    }
                }
                if kind == crate::SYNTAX {
                    if matches!(t.tag.as_str(), "×" | "÷" | "÷R" | "²" | "pow")
                        && (i == 0
                            || matches!(row[i - 1].tag.as_str(), "+" | "−" | "÷" | "×" | "("))
                    {
                        return Some(i + 1);
                    }
                    if t.tag == "."
                        && row[..i]
                            .iter()
                            .rev()
                            .take_while(|k| k.is_digit())
                            .any(|k| k.tag == ".")
                    {
                        return Some(i + 1);
                    }
                }
                if matches!(t.tag.as_str(), "÷" | "÷R") && kind == crate::MATH {
                    let start = i + 1;
                    let end = start + row[start..].iter().take_while(|t| t.is_digit()).count();
                    if start < end
                        && row[start..end]
                            .iter()
                            .all(|t| matches!(t.tag.as_str(), "0" | "."))
                    {
                        return Some(end);
                    }
                }
            }
            None
        }
        let mut path = vec![];
        if let Some(pos) = locate(&self.root, kind, &mut path) {
            self.set(path, pos);
        }
    }
    pub fn delete(&mut self) {
        self.wrap = false;
        if self.pos > 0 {
            let p = self.pos - 1;
            if self.row()[p].slots.iter().any(|s| !s.is_empty()) {
                self.horizontal(false);
                return;
            }
            self.take();
            self.row_mut().remove(p);
            self.pos = p;
        } else if let Some((k, s)) = self.path.last().copied() {
            let parent = &at(&self.root, &self.path[..self.path.len() - 1]).unwrap()[k];
            let mut parts = parent.slots.iter().filter(|r| !r.is_empty());
            let first = parts.next();
            if s > 0 && first.is_some() {
                self.horizontal(false);
                return;
            }
            if parts.next().is_some() {
                self.exit(false);
                return;
            }
            let replacement = first.cloned().unwrap_or_default();
            self.take();
            self.exit(false);
            self.row_mut().splice(k..=k, replacement);
        }
    }
}
