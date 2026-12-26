//! Calculator interaction state, shared by all hosts. No native view owns
//! a second copy of an expression, an answer or the current menu selection.
use crate::{
    catalog::{APPS, BASE_LABELS, BASES, RELATIONS, VARS},
    editor::{Editor, Row, plain},
    engine::{Context, Output, base_text},
    format::{Mode, Precision, Prefs, decimal},
    math::ratio,
    *,
};
use serde::{Deserialize, Serialize};
mod commands;
mod workbook;
use workbook::{Data, Task};
pub use workbook::{Grid, GridKind};

pub const KEYS: [&str; 9] = [
    "ON ⌂ _ ▲ _ ︽",
    "☷ ↶ ◀ OK ▶ ︾",
    "⇧ 变 f(x) ▼ ▤ •••",
    "𝑥 ▤₋ √ □ⁿ □² logₐ",
    "(−) sin cos tan ( )",
    "7 8 9 ⌫ AC",
    "4 5 6 × ÷",
    "1 2 3 + −",
    "0 . ×10ⁿ 格式 EXE",
];
fn translate(key: &str, shift: bool) -> &str {
    if shift {
        match key {
            "𝑥" => "°",
            "▤₋" => "mixed",
            "√" => "root",
            "□ⁿ" => "⁻¹",
            "□²" => "log(",
            "logₐ" => "ln(",
            "(−)" => "e",
            "sin" => "asin(",
            "cos" => "acos(",
            "tan" => "atan(",
            "(" => "=",
            ")" => ",",
            "7" => "π",
            "8" => "∠",
            "9" => "i",
            "⌫" => "插入",
            "AC" => "关机",
            "4" => "A",
            "5" => "B",
            "6" => "C",
            "×" => "integral",
            "÷" => "diff",
            "1" => "D",
            "2" => "E",
            "3" => "F",
            "+" => "nPr",
            "−" => "nCr",
            "0" => "x",
            "." => "y",
            "×10ⁿ" => "z",
            "格式" => "Ans",
            "EXE" => "≈",
            _ => key,
        }
    } else {
        match key {
            "𝑥" => "x",
            "▤₋" => "frac",
            "√" => "sqrt",
            "□ⁿ" => "pow",
            "□²" => "²",
            "logₐ" => "logbase",
            "(−)" => "(-)",
            "sin" => "sin(",
            "cos" => "cos(",
            "tan" => "tan(",
            "×10ⁿ" => "exp",
            "*" => "×",
            "/" => "÷",
            "-" => "−",
            "^" => "pow",
            _ => key,
        }
    }
}
fn linear_tag(t: &str) -> &str {
    match t {
        "frac" | "mixed" => "┘",
        "sqrt" => "√(",
        "abs" => "Abs(",
        "integral" => "integral(",
        "diff" => "diff(",
        "sum" => "sum(",
        "product" => "product(",
        "logbase" => "log(",
        "root" => "root(",
        _ => t,
    }
}
fn continues(t: &str) -> bool {
    matches!(
        t,
        "+" | "−"
            | "×"
            | "÷"
            | "pow"
            | "²"
            | "³"
            | "⁻¹"
            | "!"
            | "%"
            | "nPr"
            | "nCr"
            | "∠"
            | "•"
            | "÷R"
            | "and"
            | "or"
            | "xor"
            | "xnor"
            | "°"
            | "°D"
            | "ʳ"
            | "ᵍ"
    ) || t.starts_with("eng:")
        || t.contains('→')
}
fn arrow(t: &str) -> bool {
    matches!(t, "▲" | "▼" | "◀" | "▶" | "︽" | "︾")
}
fn submit(t: &str) -> bool {
    matches!(t, "OK" | "EXE" | "≈")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Answer {
    pub output: Output,
    pub mode: Mode,
    initial: Mode,
    text: Option<String>,
    manual: Option<String>,
}
impl Answer {
    pub fn show(&self, p: &Prefs, base: u8) -> Result<String> {
        if let Some(s) = &self.text {
            return Ok(s.clone());
        }
        if self.mode == Mode::Standard
            && let Some(s) = &self.manual
        {
            return Ok(s.clone());
        }
        if base != 0 {
            return base_text(self.output.value.real()?, base);
        }
        let value = match self
            .output
            .value
            .real()
            .ok()
            .and_then(|x| format::sum_display(x, self.output.summands, p, self.mode))
        {
            Some(s) => s,
            None => format::value(&self.output.value, p, self.mode)?,
        };
        if let Some((a, b, y)) = &self.output.extra {
            let lhs = if a.is_empty() {
                String::new()
            } else {
                format!("{a}=")
            };
            return Ok(format!(
                "{lhs}{value}   {b}={}",
                format::real(*y, p, self.mode)?
            ));
        }
        Ok(value)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct History {
    row: Row,
    answer: Answer,
    base: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Line {
    pub label: String,
    pub value: Option<Value>,
    pub text: Option<String>,
    #[serde(default)]
    summands: Option<[D; 2]>,
}
impl Line {
    fn number(label: impl Into<String>, value: impl Into<Value>) -> Self {
        Self {
            label: label.into(),
            value: Some(value.into()),
            text: None,
            summands: None,
        }
    }
    fn text(text: impl Into<String>) -> Self {
        Self {
            label: String::new(),
            value: None,
            text: Some(text.into()),
            summands: None,
        }
    }
    pub fn show(&self, p: &Prefs, decimal: bool) -> String {
        if let Some(s) = &self.text {
            return s.to_owned();
        }
        self.value
            .as_ref()
            .map(|v| {
                if !decimal
                    && let Ok(x) = v.real()
                    && let Some(s) = format::sum_display(x, self.summands, p, Mode::Standard)
                {
                    return s;
                }
                format::value(
                    v,
                    p,
                    if decimal {
                        Mode::Decimal
                    } else {
                        Mode::Standard
                    },
                )
                .unwrap_or_else(String::from)
            })
            .unwrap_or_default()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pages {
    pub title: String,
    pub lines: Vec<Line>,
    pub index: usize,
    pub decimal: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Request {
    Define(usize),
    Variable(usize),
    Formula,
    ValueRange,
    CopyRange,
    Jump,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prompt {
    pub title: String,
    pub request: Request,
    ed: Editor,
    answer: Option<Answer>,
}

#[derive(Clone, Debug)]
enum Command {
    Open(Vec<Item>),
    Insert(String),
    Change(usize),
    Ask(Request),
    Assign(usize),
    Pref(&'static str, usize),
    Reset(usize),
    Format(Mode),
    Theme,
    About,
    Undo,
    ToggleVerify,
    Manual(bool),
    History(usize),
    ClearHistory,
    Back,
    Show(Line),
    Work(Task),
}
#[derive(Clone, Debug)]
pub struct Item {
    pub label: String,
    pub detail: String,
    cmd: Command,
}
impl Item {
    fn new(label: impl Into<String>, cmd: Command) -> Self {
        Self {
            label: label.into(),
            detail: String::new(),
            cmd,
        }
    }
    fn detail(mut self, v: impl Into<String>) -> Self {
        self.detail = v.into();
        self
    }
    fn open(label: impl Into<String>, items: Vec<Self>) -> Self {
        Self::new(label, Command::Open(items))
    }
    fn insert(label: impl Into<String>, tag: &str) -> Self {
        Self::new(label, Command::Insert(tag.into()))
    }
    fn work(label: impl Into<String>, task: Task) -> Self {
        Self::new(label, Command::Work(task))
    }
    pub fn expands(&self) -> bool {
        matches!(self.cmd, Command::Open(_))
    }
}
#[derive(Clone, Debug)]
pub struct Menu {
    pub title: String,
    pub items: Vec<Item>,
    pub index: usize,
    pub home: bool,
    pub root: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Calculator {
    pub ctx: Context,
    pub mode: usize,
    pub ed: Editor,
    pub answer: Option<Answer>,
    pub grid: Option<Grid>,
    pub pages: Option<Pages>,
    pub prompt: Option<Prompt>,
    pub off: bool,
    pub verify: bool,
    pub manual: bool,
    pub shift: bool,
    #[serde(skip)]
    pub error: Option<&'static str>,
    #[serde(skip)]
    pub menus: Vec<Menu>,
    history: Vec<History>,
    history_at: Option<usize>,
    data: Data,
}
impl Calculator {
    pub fn restore(snapshot: &str) -> Self {
        if snapshot.len() <= 2_000_000
            && let Ok(mut s) = serde_json::from_str::<Self>(snapshot)
            && s.mode < APPS.len()
            && s.ed.valid()
            && s.ctx.prefs.io <= 3
            && s.ctx.prefs.font <= 1
            && s.ctx.prefs.contrast <= 4
            && (if s.mode == 8 {
                BASES.contains(&s.ctx.base)
            } else {
                s.ctx.base == 0
            })
            && s.history_at.is_none_or(|i| i < s.history.len())
            && s.prompt.as_ref().is_none_or(|p| {
                p.ed.valid()
                    && match p.request {
                        Request::Define(i) => i < 2,
                        Request::Variable(i) => i < VARS.len(),
                        _ => true,
                    }
            })
            && s.pages.as_ref().is_none_or(|p| p.index < p.lines.len())
            && s.history.len() <= 100
            && s.grid.as_ref().is_none_or(Grid::valid)
            && s.ctx.defs.iter().all(|r| editor::valid(r, 0))
        {
            s.shift = false;
            if s.grid.is_none()
                && s.prompt.is_none()
                && s.pages.is_none()
                && matches!(s.mode, 1 | 2 | 5 | 6 | 11)
                && !s.data.free_input()
            {
                s.launch();
            }
            return s;
        }
        Self::default()
    }
    pub fn save(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn output(&self) -> String {
        if let Some(e) = self.error {
            return e.into();
        }
        if let Some(p) = &self.pages {
            return p.lines[p.index].show(&self.ctx.prefs, p.decimal);
        }
        self.answer
            .as_ref()
            .map(|r| {
                r.show(&self.ctx.prefs, self.ctx.base)
                    .unwrap_or_else(String::from)
            })
            .unwrap_or_default()
    }
    pub fn title(&self) -> String {
        if let Some(m) = self.menus.last() {
            return m.title.clone();
        }
        if let Some(p) = &self.pages {
            return p.title.clone();
        }
        if let Some(p) = &self.prompt {
            return p.title.clone();
        }
        if let Some(g) = &self.grid {
            return g.title.clone();
        }
        if self.mode == 8 {
            return BASE_LABELS[BASES.iter().position(|&b| b == self.ctx.base).unwrap_or(0)].into();
        }
        if self.data.free_input() {
            return self.data.input_title.clone();
        }
        APPS[self.mode].into()
    }
    fn clear(&mut self) {
        self.ed = Editor::default();
        self.answer = None;
        self.history_at = None
    }
    fn change(&mut self, mode: usize) {
        if self.mode == 4 && mode != 4 {
            self.data.reset_table(true)
        }
        self.mode = mode;
        self.clear();
        self.pages = None;
        self.prompt = None;
        self.grid = None;
        self.error = None;
        self.menus.clear();
        self.history.clear();
        self.shift = false;
        self.verify = false;
        self.ctx.base = if mode == 8 { 10 } else { 0 };
        self.ctx.complex = mode == 7;
        self.data.reset_transient();
        self.launch();
    }
    fn home(&mut self) {
        self.menus.clear();
        self.shift = false;
        self.error = None;
        let items = APPS
            .iter()
            .enumerate()
            .map(|(i, &t)| Item::new(t, Command::Change(i)))
            .collect();
        self.menus.push(Menu {
            title: "主屏幕".into(),
            items,
            home: true,
            index: self.mode,
            root: false,
        });
    }
    fn report(&mut self, title: impl Into<String>, lines: Vec<Line>) {
        if !lines.is_empty() {
            self.menus.clear();
            self.pages = Some(Pages {
                title: title.into(),
                lines,
                index: 0,
                decimal: false,
            })
        }
    }
    fn menu(&mut self, title: impl Into<String>, items: Vec<Item>) {
        let index = items.iter().position(|it| it.detail == "✓").unwrap_or(0);
        self.menus.push(Menu {
            title: title.into(),
            items,
            home: false,
            index,
            root: false,
        });
    }
    fn history_at(&mut self, i: usize) {
        if let Some(h) = self.history.get(i) {
            self.ed = Editor::new(h.row.clone());
            self.answer = Some(h.answer.clone());
            self.history_at = Some(i);
            self.ctx.base = h.base;
        }
    }
    fn insert(&mut self, t: &str) -> Result<()> {
        if self.pages.is_some() {
            return Err("请先返回编辑界面");
        }
        if self.prompt.is_none() {
            self.begin_cell()?
        }
        if t == ")"
            && !self.ed.path.is_empty()
            && !self.ed.row()[..self.ed.pos]
                .iter()
                .fold(0_i32, |v, k| {
                    v + i32::from(k.is_open()) - i32::from(k.tag == ")")
                })
                .is_positive()
        {
            self.ed.exit(true);
            return Ok(());
        }
        if self.mode == 8
            && matches!(
                t,
                "frac" | "sqrt" | "root" | "pow" | "mixed" | "exp" | "logbase" | "²" | "⁻¹" | "."
            )
        {
            return Err("基数模式仅支持整数");
        }
        if t == "Simp" && self.answer.is_some() {
            self.answer = None
        }
        if let Some(a) = self.answer.take() {
            self.clear();
            if continues(t) {
                self.ed.insert(match a.output.value {
                    Value::M(m) => {
                        if m.vector {
                            "VctAns"
                        } else {
                            "MatAns"
                        }
                    }
                    _ => "Ans",
                })?;
            }
        }
        self.history_at = None;
        self.ed.insert(if self.ctx.prefs.io >= 2 {
            linear_tag(t)
        } else {
            t
        })
    }
    fn reduced(&self) -> Result<Option<String>> {
        let row = &self.ed.root;
        if self.mode != 0
            || !self.manual
            || row.is_empty()
            || row[0].tag != "frac"
            || row.len() > 1 && row[1].tag != "Simp"
        {
            return Ok(None);
        }
        let (a, b) = (
            self.ctx.scalar(&row[0].slots[0])?,
            self.ctx.scalar(&row[0].slots[1])?,
        );
        if !a.frac().is_zero()
            || !b.frac().is_zero()
            || b.is_zero()
            || a.abs() >= d(10000000000)
            || b.abs() >= d(10000000000)
        {
            return Ok(None);
        }
        let (a, b) = (a.to_i64().unwrap(), b.to_i64().unwrap());
        let divisor = if row.len() == 1 {
            1
        } else if row.len() > 2 {
            int(self.ctx.scalar(&row[2..])?, 2, 9999999999)?
        } else {
            let (mut n, mut m) = (a.abs(), b.abs());
            while m != 0 {
                (n, m) = (m, n % m)
            }
            require(n > 1, "无法化简")?;
            let mut q = 2;
            while q * q <= n && n % q != 0 {
                q += 1
            }
            if q * q <= n { q } else { n }
        };
        require(a % divisor == 0 && b % divisor == 0, "无法化简")?;
        Ok(Some(format!("{}/{}", a / divisor, b / divisor)))
    }
    fn evaluate(&mut self, approx: bool) -> Result<()> {
        if let Some(a) = self.answer.as_mut() {
            a.mode = if approx { Mode::Decimal } else { a.initial };
            return Ok(());
        }
        if self.prompt.is_some() {
            return self.submit_prompt();
        }
        if self.data.solving {
            return self.solve_input();
        }
        let row = &self.ed.root;
        if row.is_empty() {
            return Ok(());
        }
        let manual = self.reduced()?;
        let input = if manual.is_some() {
            &row[..1]
        } else {
            row.as_slice()
        };
        let mut local = self.context();
        let mut text = None;
        let mut results = if self.verify {
            text = Some(
                if local.verify(input)? {
                    "True"
                } else {
                    "False"
                }
                .into(),
            );
            vec![Output {
                value: local.ans.clone(),
                extra: None,
                summands: None,
            }]
        } else {
            local.execute(input)?
        };
        let output = results.last().cloned().ok_or(SYNTAX)?;
        let mode = if approx || self.ctx.prefs.io % 2 == 1 || parser::approximate(row) {
            Mode::Decimal
        } else if row.iter().any(|t| t.tag == "°")
            && output.value.real().is_ok_and(|v| v.abs() < d(10000000))
        {
            Mode::Dms
        } else {
            Mode::Standard
        };
        let answer = Answer {
            output,
            mode,
            initial: mode,
            text,
            manual,
        };
        answer.show(&local.prefs, local.base)?;
        if !self.verify {
            if let Value::M(ref m) = answer.output.value {
                self.ctx
                    .set(if m.vector { "VctAns" } else { "MatAns" }, m.clone());
            } else {
                self.ctx.ans = answer.output.value.clone()
            }
            for name in VARS {
                if let Some(v) = local.vars.get(name) {
                    self.ctx.set(name, v.clone())
                }
            }
            self.ctx.seed = local.seed;
        }
        self.history.push(History {
            answer: answer.clone(),
            base: self.ctx.base,
            row: row.clone(),
        });
        if self.history.len() > 100 {
            self.history.remove(0);
        }
        self.history_at = Some(self.history.len() - 1);
        self.answer = Some(answer);
        if results.len() > 1 {
            self.report(
                "多语句",
                results
                    .drain(..)
                    .enumerate()
                    .map(|(i, r)| Line::number((i + 1).to_string(), r.value))
                    .collect(),
            )
        }
        Ok(())
    }
}
impl Calculator {
    fn menu_key(&mut self, key: &str) -> Result<()> {
        let menu = self.menus.last_mut().unwrap();
        let n = menu.items.len();
        if submit(key) {
            let i = menu.index;
            return self.pick(i);
        }
        if key == "AC" || key == "↶" {
            let root = self.menus.first().is_some_and(|m| m.root);
            if key == "AC" {
                self.menus.clear()
            } else {
                self.menus.pop();
            }
            if self.menus.is_empty() && root {
                self.home()
            }
            return Ok(());
        }
        if menu.title == "变量" && ("0123456789.".contains(key) && key.len() == 1) {
            let i = menu.index;
            self.ask(Request::Variable(i))?;
            return self.handle(key);
        }
        if key == "☷" && menu.home {
            self.menus.clear();
            self.preferences();
            return Ok(());
        }
        if n > 0 && arrow(key) {
            let delta = match key {
                "▲" => {
                    if menu.home {
                        -3
                    } else {
                        -1
                    }
                }
                "▼" => {
                    if menu.home {
                        3
                    } else {
                        1
                    }
                }
                "◀" => -1,
                "▶" => 1,
                "︽" => {
                    if menu.home {
                        -6
                    } else {
                        -4
                    }
                }
                _ => {
                    if menu.home {
                        6
                    } else {
                        4
                    }
                }
            };
            menu.index = (menu.index as i32 + delta).rem_euclid(n as i32) as usize;
        }
        Ok(())
    }
    fn page_key(&mut self, key: &str) {
        let p = self.pages.as_mut().unwrap();
        match key {
            "↶" if p.index > 0 => p.index -= 1,
            "↶" | "AC" => self.pages = None,
            "▲" | "◀" | "︽" => p.index = p.index.saturating_sub(1),
            "OK" | "EXE" | "▼" | "▶" | "︾" | "≈" => {
                if p.index + 1 < p.lines.len() {
                    p.index += 1
                } else if submit(key) {
                    self.pages = None
                }
            }
            "格式" => p.decimal = !p.decimal,
            _ => {}
        }
    }
    fn handle(&mut self, key: &str) -> Result<()> {
        if key == "skin" {
            self.ctx.prefs.dark = !self.ctx.prefs.dark;
            return Ok(());
        }
        if key == "ON" || (key == "AC" && self.shift && self.menus.is_empty()) {
            let prefs = self.ctx.prefs;
            let seed = self.ctx.seed;
            *self = Self::default();
            self.ctx.prefs = prefs;
            self.ctx.seed = seed;
            self.off = key != "ON";
            return Ok(());
        }
        if self.off {
            return Ok(());
        }
        if key == "⌂" {
            self.home();
            return Ok(());
        }
        if self.error.take().is_some() && !matches!(key, "AC" | "◀" | "▶" | "⌫") {
            return Ok(());
        }
        if let Some(i) = key.strip_prefix("pick/")
            && let Ok(i) = i.parse::<usize>()
        {
            return self.pick(i);
        }
        if !self.menus.is_empty() {
            return self.menu_key(key);
        }
        if key == "⇧" {
            self.shift = !self.shift;
            return Ok(());
        }
        let fast = std::mem::take(&mut self.shift);
        let k = translate(key, fast);
        if k == "☷" {
            self.preferences();
            return Ok(());
        }
        if k == "•••" {
            return self.tools();
        }
        if self.pages.is_some() && k != "变" {
            self.page_key(k);
            return Ok(());
        }
        if let Some(cell) = k.strip_prefix("cell/") {
            return self.tap_cell(cell);
        }
        if let Some(caret) = k.strip_prefix("cursor/") {
            return self.tap_cursor(caret);
        }
        if self.prompt.is_none() && self.grid.is_some() && self.grid_key(k, fast)? {
            return Ok(());
        }
        match k {
            "f(x)" => self.functions(false),
            "变" => self.variables(),
            "▤" => self.catalog(),
            "格式" => self.format_menu()?,
            "AC" => self.clear(),
            "↶" => {
                if self.answer.take().is_some() {
                    self.ed.set(vec![], self.ed.root.len())
                } else if self.prompt.is_some() {
                    self.cancel_prompt()
                } else if self.data.free_input() {
                    self.close_free_input()?
                } else if self.ed.wrap {
                    self.ed.wrap = false
                } else {
                    self.ed.exit(true)
                }
            }
            "插入" => {
                if self.ctx.prefs.io >= 2 {
                    self.ed.overwrite = !self.ed.overwrite
                } else {
                    self.ed.wrap = !self.ed.wrap
                }
            }
            "⌫" => {
                if self.answer.take().is_some() {
                    self.ed.set(vec![], self.ed.root.len())
                }
                self.ed.delete()
            }
            _ if submit(k) => self.evaluate(k == "≈")?,
            "◀" | "▶" => {
                let left = k == "◀";
                if let Some(Answer {
                    mode: Mode::Eng(n), ..
                }) = self.answer.as_mut()
                {
                    *n = (*n + if left { 1 } else { -1 }).clamp(-4, 4);
                } else if self.answer.take().is_some() {
                    self.ed
                        .set(vec![], if left { self.ed.root.len() } else { 0 })
                } else if fast {
                    self.ed.exit(!left)
                } else {
                    self.ed.horizontal(!left)
                }
            }
            "▲" | "▼" | "︽" | "︾" => {
                let up = matches!(k, "▲" | "︽");
                if self.answer.is_none() && !self.ed.empty() {
                    if matches!(k, "︽" | "︾") {
                        self.ed.set(vec![], if up { 0 } else { self.ed.root.len() })
                    } else {
                        self.ed.vertical(up);
                    }
                } else if self.prompt.is_none() && self.grid.is_none() {
                    let n = self.history.len();
                    let i = self.history_at.unwrap_or(n);
                    if !up && i + 1 == n {
                        self.clear()
                    } else if up && i > 0 {
                        self.history_at(i - 1)
                    } else if !up {
                        self.history_at(i + 1)
                    }
                }
            }
            _ if !k.is_empty() => self.insert(k)?,
            _ => {}
        }
        Ok(())
    }
    fn tap_cursor(&mut self, s: &str) -> Result<()> {
        let mut v = s
            .split('/')
            .map(|t| t.parse::<usize>().map_err(|_| SYNTAX))
            .collect::<Result<Vec<_>>>()?;
        let pos = v.pop().ok_or(SYNTAX)?;
        require(v.len() % 2 == 0, SYNTAX)?;
        let path = v.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])).collect();
        self.ed.set(path, pos);
        self.answer = None;
        Ok(())
    }
    pub fn press(&mut self, key: &str) {
        if let Err(e) = self.handle(key) {
            self.error = Some(e);
            self.shift = false
        }
    }
    pub fn sequence(&mut self, keys: &str) {
        for k in keys.split_whitespace() {
            self.press(k)
        }
    }
    pub fn heavy(&self, key: &str) -> bool {
        if !submit(key)
            || !self.menus.is_empty()
            || self.pages.is_some()
            || self.error.is_some()
            || self.answer.is_some()
        {
            return false;
        }
        fn slow(row: &Row) -> bool {
            row.iter().any(|t| {
                matches!(
                    t.tag.trim_end_matches('('),
                    "integral" | "diff" | "sum" | "product"
                ) || t.slots.iter().any(slow)
            })
        }
        slow(&self.ed.root)
            || self.ctx.defs.iter().any(slow)
            || self.grid.as_ref().is_some_and(|g| g.expensive())
    }
}
