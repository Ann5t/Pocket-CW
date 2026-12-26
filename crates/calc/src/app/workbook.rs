use super::*;
use crate::{
    distribution,
    linear::Rows,
    math::{dec, max},
    sheet::{self},
    stats::Fit,
};
use std::collections::BTreeMap;

mod problems;
mod tables;
mod tools;
const POLYS: [&str; 3] = ["ax²+bx+c", "ax³+bx²+cx+d", "ax⁴+bx³+cx²+dx+e"];
const SIGNS: [&str; 4] = [">", "<", "≥", "≤"];
const RATIOS: [&str; 2] = ["A:B=X:D", "A:B=C:X"];
const ABC: [&str; 5] = ["a", "b", "c", "d", "e"];
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum GridKind {
    Stats(bool, bool),
    DistList(usize),
    Dist(usize, bool),
    Sheet,
    Table,
    Range,
    Linear(usize),
    Poly(usize),
    Ineq(usize, usize),
    Ratio(usize),
    Solver,
    Array,
    Verify(usize),
}
use GridKind::*;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grid {
    pub kind: GridKind,
    pub title: String,
    pub cols: Vec<String>,
    pub max: usize,
    pub rows: Rows,
    pub r: usize,
    pub c: usize,
    pub editing: bool,
    pub ready: bool,
}
impl Grid {
    fn new(
        kind: GridKind,
        title: impl Into<String>,
        cols: &[&str],
        max: usize,
        preallocate: bool,
    ) -> Self {
        Self {
            kind,
            title: title.into(),
            cols: cols.iter().map(|t| t.to_string()).collect(),
            max,
            rows: if preallocate {
                vec![vec![ZERO; cols.len()]; max]
            } else {
                vec![]
            },
            r: 0,
            c: 0,
            editing: false,
            ready: false,
        }
    }
    fn single(kind: GridKind, title: impl Into<String>, cols: &[&str], values: Vec<D>) -> Self {
        let mut g = Self::new(kind, title, cols, 1, false);
        g.rows.push(values);
        g
    }
    pub(super) fn valid(&self) -> bool {
        self.r < self.max
            && self.c < self.cols.len()
            && self.max <= 160
            && self.cols.len() <= 9
            && self.rows.len() <= self.max
            && self.rows.iter().all(|r| r.len() == self.cols.len())
            && match self.kind {
                Stats(pair, freq) => self.cols.len() == 1 + usize::from(pair) + usize::from(freq),
                Dist(k, batch) => {
                    k < 7
                        && self.cols.len() + usize::from(batch) == distribution::PARAMS[k].len()
                        && self.rows.len() == 1
                }
                DistList(k) => k < 7 && self.cols.len() == 2,
                Table => self.cols.len() == 2 || self.cols.len() == 3,
                Sheet => self.cols.len() == 5,
                _ => self.rows.len() == self.max,
            }
    }
    pub(super) fn expensive(&self) -> bool {
        matches!(self.kind, Solver | Dist(_, true) | Range) && !self.editing
    }
    pub(super) fn can_verify(&self) -> bool {
        matches!(self.kind, Linear(2) | Poly(2) | Table)
    }
    pub fn numbered(&self) -> bool {
        self.max > 1
    }
    fn down(&self) -> bool {
        matches!(self.kind, Stats(..) | DistList(_) | Table | Sheet)
    }
    fn jump(&mut self, r: usize, c: usize) {
        self.r = r.min(self.max - 1);
        self.c = c.min(self.cols.len() - 1);
        self.editing = false;
        self.ready = false;
    }
    fn move_key(&mut self, k: &str, fast: bool) {
        let n = if fast {
            999
        } else if matches!(k, "︽" | "︾") {
            3
        } else {
            1
        };
        match k {
            "▲" | "︽" => self.r = self.r.saturating_sub(n),
            "▼" | "︾" => self.r = (self.r + n).min(self.max - 1),
            "◀" => self.c = self.c.saturating_sub(n),
            "▶" => self.c = (self.c + n).min(self.cols.len() - 1),
            _ => {}
        }
        self.ready = false;
    }
    fn blank(&self) -> Vec<D> {
        let mut row = vec![ZERO; self.cols.len()];
        if matches!(self.kind, Stats(_, true)) {
            *row.last_mut().unwrap() = ONE
        }
        row
    }
    fn advance(&mut self) {
        self.editing = false;
        if self.down() {
            self.r = (self.r + 1).min(self.max - 1)
        } else if self.c + 1 < self.cols.len() {
            self.c += 1
        } else if self.r + 1 < self.max {
            self.r += 1;
            self.c = 0
        } else {
            self.ready = true
        }
    }
}
#[derive(Debug, Clone)]
pub(super) enum Task {
    Grid(GridKind),
    SolveInput,
    SolveFor(String),
    Finish,
    Clear,
    Insert,
    Sort(usize, bool),
    StatsResults,
    Summary,
    Regression(usize),
    StatsCalc(Option<usize>),
    ReturnStats,
    SetFreq(bool),
    SetTable(usize),
    Refresh,
    ShowCell(bool),
    AutoSheet(bool),
    SheetEdit,
    SheetGrab,
    SheetClip(bool),
    Bytes,
    ArraySize(usize, usize, usize),
    ArrayEdit(usize, bool, usize, usize),
    ArrayAssign(usize),
    ComplexRoots(bool),
    CheckAnswer(usize),
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Data {
    sheet: sheet::Sheet,
    show_values: bool,
    clipboard: Option<(usize, bool)>,
    grab: Option<(usize, usize)>,
    fill: Row,
    table_kind: usize,
    xs: Vec<Option<D>>,
    bounds: Vec<D>,
    checked: BTreeMap<usize, bool>,
    params: BTreeMap<String, D>,
    results: Vec<Option<D>>,
    previous: Option<Grid>,
    locals: stats::Values,
    fit: Option<Fit>,
    pub(super) solving: bool,
    pub(super) input_title: String,
    solver: Row,
    complex_roots: bool,
    old_edit: Option<(Editor, Option<Answer>)>,
    verify_values: Vec<Z>,
}
impl Default for Data {
    fn default() -> Self {
        Self {
            sheet: Default::default(),
            show_values: false,
            clipboard: None,
            grab: None,
            fill: vec![],
            table_kind: 0,
            xs: vec![],
            bounds: vec![ONE, d(5), ONE],
            checked: BTreeMap::new(),
            params: BTreeMap::new(),
            results: vec![],
            previous: None,
            locals: vec![],
            fit: None,
            solving: false,
            input_title: String::new(),
            solver: vec![],
            complex_roots: true,
            old_edit: None,
            verify_values: vec![],
        }
    }
}
impl Data {
    pub(super) fn free_input(&self) -> bool {
        !self.input_title.is_empty()
    }
    pub(super) fn reset_table(&mut self, reset_range: bool) {
        self.xs.clear();
        self.checked.clear();
        if reset_range {
            self.bounds = vec![ONE, d(5), ONE];
        }
    }
    pub(super) fn reset_transient(&mut self) {
        self.clipboard = None;
        self.grab = None;
        self.solving = false;
        self.fit = None;
        self.locals.clear();
        self.results.clear();
        self.previous = None;
        self.checked.clear();
        self.input_title.clear();
        self.old_edit = None;
        self.verify_values.clear();
    }
}
impl Calculator {
    pub(super) fn context(&self) -> Context {
        let mut ctx = self.ctx.clone();
        for (name, v) in &self.data.locals {
            ctx.set(name, *v)
        }
        ctx.fit = self.data.fit;
        ctx
    }
    pub(super) fn launch(&mut self) {
        self.menus.clear();
        let mode = self.mode;
        let items = match mode {
            1 => vec![
                Item::work("单变量统计", Task::Grid(Stats(false, false))),
                Item::work("双变量统计", Task::Grid(Stats(true, false))),
            ],
            2 => distribution::NAMES
                .iter()
                .enumerate()
                .map(|(k, &title)| {
                    if (2..5).contains(&k) {
                        Item::work(title, Task::Grid(Dist(k, false)))
                    } else {
                        Item::open(
                            title,
                            vec![
                                Item::work("列表", Task::Grid(DistList(k))),
                                Item::work("变量", Task::Grid(Dist(k, false))),
                            ],
                        )
                    }
                })
                .collect(),
            3 => {
                self.open_grid(Sheet);
                return;
            }
            4 => {
                self.open_grid(Table);
                return;
            }
            5 => vec![
                Item::open(
                    "线性方程组",
                    (2..=4)
                        .map(|n| Item::work(format!("{n}个未知数"), Task::Grid(Linear(n))))
                        .collect(),
                ),
                Item::open(
                    "多项式方程",
                    POLYS
                        .iter()
                        .enumerate()
                        .map(|(i, &t)| Item::work(t, Task::Grid(Poly(i + 2))))
                        .collect(),
                ),
                Item::work("求解方程", Task::SolveInput),
            ],
            6 => POLYS
                .iter()
                .enumerate()
                .map(|(i, &t)| {
                    Item::open(
                        t,
                        SIGNS
                            .iter()
                            .enumerate()
                            .map(|(j, &s)| {
                                Item::work(format!("{t}{s}0"), Task::Grid(Ineq(i + 2, j)))
                            })
                            .collect(),
                    )
                })
                .collect(),
            11 => RATIOS
                .iter()
                .enumerate()
                .map(|(i, &t)| Item::work(t, Task::Grid(Ratio(i))))
                .collect(),
            _ => return,
        };
        self.menu(APPS[mode], items);
        self.menus[0].root = true;
    }
    fn open_grid(&mut self, kind: GridKind) {
        self.clear();
        self.menus.clear();
        let g = match kind {
            Stats(pair, freq) => {
                let mut cols = if pair { vec!["x", "y"] } else { vec!["x"] };
                if freq {
                    cols.push("Freq")
                }
                Grid::new(
                    kind,
                    if pair {
                        "双变量统计"
                    } else {
                        "单变量统计"
                    },
                    &cols,
                    160 / cols.len(),
                    false,
                )
            }
            DistList(k) => {
                self.data.results.clear();
                Grid::new(kind, distribution::NAMES[k], &["x", "P"], 45, false)
            }
            Dist(k, batch) => {
                let names = &distribution::PARAMS[k][usize::from(batch)..];
                let values = names
                    .iter()
                    .map(|&s| {
                        self.data
                            .params
                            .get(s)
                            .copied()
                            .unwrap_or(if matches!(s, "σ" | "λ") { ONE } else { ZERO })
                    })
                    .collect();
                Grid::single(kind, distribution::NAMES[k], names, values)
            }
            Sheet => Grid::new(kind, "数据表格", &sheet::COLS, 45, false),
            Table => {
                let (names, n) = match self.data.table_kind {
                    0 => (&["x", "f(x)", "g(x)"][..], 30),
                    1 => (&["x", "f(x)"][..], 45),
                    _ => (&["x", "g(x)"][..], 45),
                };
                Grid::new(kind, "函数表格", names, n, false)
            }
            Range => Grid::single(
                kind,
                if self.data.table_kind == 0 {
                    "表格范围 · 最多 30 行"
                } else {
                    "表格范围 · 最多 45 行"
                },
                &["开始值", "终止值", "步长"],
                self.data.bounds.clone(),
            ),
            Linear(n) => Grid::new(kind, format!("{n}元线性方程组"), &ABC[..=n], n, true),
            Poly(n) => Grid::new(kind, format!("{} = 0", POLYS[n - 2]), &ABC[..=n], 1, true),
            Ineq(n, j) => Grid::new(
                kind,
                format!("{}{}0", POLYS[n - 2], SIGNS[j]),
                &ABC[..=n],
                1,
                true,
            ),
            Ratio(i) => Grid::new(
                kind,
                RATIOS[i],
                if i == 0 {
                    &["A", "B", "D"]
                } else {
                    &["A", "B", "C"]
                },
                1,
                true,
            ),
            _ => return,
        };
        self.grid = Some(g)
    }
    pub(super) fn begin_cell(&mut self) -> Result<()> {
        if let Some(g) = self.grid.as_mut()
            && !g.editing
        {
            require(!matches!(g.kind, DistList(_)) || g.c == 0, "此列由公式计算")?;
            require(g.kind != Table || g.c == 0 || self.verify, "此列由公式计算")?;
            g.editing = true;
            g.ready = false;
            self.ed = Editor::default();
        }
        Ok(())
    }
    pub(super) fn tap_cell(&mut self, s: &str) -> Result<()> {
        let (r, c) = s.split_once('/').ok_or(SYNTAX)?;
        let (r, c) = (
            r.parse::<usize>().map_err(|_| SYNTAX)?,
            c.parse::<usize>().map_err(|_| SYNTAX)?,
        );
        let Some(g) = self.grid.as_ref() else {
            return Ok(());
        };
        if self.data.grab.is_some() {
            let g = self.grid.as_mut().unwrap();
            g.r = r.min(g.max - 1);
            g.c = c.min(g.cols.len() - 1);
            return Ok(());
        }
        if r == g.r && c == g.c {
            return Ok(());
        }
        if g.editing && !self.ed.empty() {
            self.save_cell()?
        }
        self.clear();
        self.grid.as_mut().unwrap().jump(r, c);
        Ok(())
    }
    fn save_cell(&mut self) -> Result<()> {
        require(!self.ed.empty(), "请先输入数值")?;
        let g = self.grid.as_ref().unwrap();
        let (r, c, kind) = (g.r, g.c, g.kind);
        let row = &self.ed.root;
        if kind == Sheet {
            return self
                .data
                .sheet
                .edit(sheet::key(r, c), row.clone(), &self.ctx);
        }
        if matches!(kind, Verify(1 | 2)) {
            let mut env = self.ctx.clone();
            env.complex = true;
            let v = env.calculate(row)?.z()?;
            self.data.verify_values[c] = v;
            self.grid.as_mut().unwrap().rows[0][c] = v.r;
            return Ok(());
        }
        let v = self.ctx.scalar(row)?;
        match kind {
            Stats(pair, freq) => {
                if freq && c == 1 + usize::from(pair) {
                    int(v, 0, 9999999999)?;
                }
                self.set_row_value(v)?;
            }
            DistList(_) => {
                int(v, 0, 9999999999)?;
                self.set_row_value(v)?;
                self.data.results.clear();
            }
            Dist(k, _) => {
                let label = g.cols[c].clone();
                distribution::validate(k, &label, v)?;
                self.data.params.insert(label, v);
                self.set_row_value(v)?;
            }
            Table => {
                if c == 0 {
                    self.set_x(r, v)
                } else {
                    let expected = self.cell_value(r, c)?.ok_or("无可验证结果")?;
                    self.data
                        .checked
                        .insert(sheet::key(r, c), equivalent(v, expected));
                }
            }
            _ => self.set_row_value(v)?,
        }
        Ok(())
    }
    fn set_row_value(&mut self, v: D) -> Result<()> {
        let g = self.grid.as_mut().unwrap();
        require(g.r <= g.rows.len(), "请连续输入")?;
        if g.r == g.rows.len() {
            g.rows.push(g.blank())
        }
        g.rows[g.r][g.c] = v;
        Ok(())
    }
    pub(super) fn grid_key(&mut self, k: &str, fast: bool) -> Result<bool> {
        if self.data.grab.is_some() {
            self.grab_key(k, fast)?;
            return Ok(true);
        }
        let g = self.grid.as_mut().unwrap();
        let (r, c, kind) = (g.r, g.c, g.kind);
        if g.editing {
            if matches!(k, "AC" | "↶") || k == "⌫" && self.ed.empty() {
                g.editing = false;
                self.clear();
                return Ok(true);
            }
            if submit(k) {
                self.save_cell()?;
                self.clear();
                self.grid.as_mut().unwrap().advance();
                return Ok(true);
            }
            return Ok(false);
        }
        if arrow(k) {
            g.move_key(k, fast);
            return Ok(true);
        }
        if kind == Table
            && matches!(k, "+" | "−" | "EXE")
            && r > 0
            && c == 0
            && let Some(&Some(a)) = self.data.xs.get(r - 1)
        {
            let dir = if k == "−" { -ONE } else { ONE };
            self.set_x(r, limit(a + self.data.bounds[2] * dir)?);
            self.grid.as_mut().unwrap().move_key("▼", false);
            return Ok(true);
        }
        match k {
            "AC" | "↶" if self.data.clipboard.is_some() => self.data.clipboard = None,
            "AC" if kind == Array => self.finish_array()?,
            "AC" => {
                g.jump(0, 0);
                if matches!(kind, Linear(_) | Poly(_) | Ineq(..) | Ratio(_)) {
                    for row in &mut g.rows {
                        row.fill(ZERO)
                    }
                }
            }
            "↶" => self.grid_back()?,
            "⌫" => self.remove_cell(),
            "插入" => self.insert_row()?,
            "格式" => {
                if let Some(v) = self.cell_value(r, c)? {
                    self.report("单元格", vec![Line::number(self.cell_name(r, c), v)])
                }
            }
            _ if submit(k) => self.run_grid(k)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
    fn grid_back(&mut self) -> Result<()> {
        let kind = self.grid.as_ref().unwrap().kind;
        match kind {
            Array => self.finish_array()?,
            Range => self.open_grid(Table),
            Dist(_, true) | Verify(_) => self.grid = self.data.previous.take(),
            Solver => {
                self.grid = None;
                self.data.solving = true;
                self.ed = Editor::new(self.data.solver.clone())
            }
            Sheet | Table => self.home(),
            _ => {
                self.grid = None;
                self.launch();
                let parent = match kind {
                    Ineq(n, _) => Some(n - 2),
                    Linear(_) => Some(0),
                    Poly(_) => Some(1),
                    DistList(k) => Some(k),
                    Dist(k, _) if !(2..5).contains(&k) => Some(k),
                    _ => None,
                };
                if let Some(i) = parent {
                    self.pick(i)?;
                    self.menus[0].index = 0
                }
            }
        }
        Ok(())
    }
    pub(super) fn close_free_input(&mut self) -> Result<()> {
        self.clear();
        self.data.solving = false;
        self.data.input_title.clear();
        self.data.fit = None;
        self.data.locals.clear();
        if let Some(prev) = self.data.previous.take() {
            self.grid = Some(prev)
        } else {
            self.launch()
        }
        Ok(())
    }
    pub(super) fn work(&mut self, t: Task) -> Result<()> {
        match t {
            Task::Grid(kind) => {
                if matches!(kind,Poly(n)|Linear(n) if n!=2) {
                    require(!self.verify, "运算验证不可用")?
                }
                self.open_grid(kind)
            }
            Task::Finish => self.finish_array()?,
            Task::SolveInput => {
                require(!self.verify, "运算验证不可用")?;
                self.clear();
                self.data.solving = true;
                self.data.input_title = "求解方程 · 输入等式".into()
            }
            Task::SolveFor(name) => self.solver_fields(&name)?,
            Task::ComplexRoots(b) => self.data.complex_roots = b,
            Task::CheckAnswer(i) => self.answer_fields(i)?,
            Task::ArraySize(i, h, w) => self.size_menu(i, h, w),
            Task::ArrayEdit(i, new, h, w) => self.array_edit(i, new, h, w)?,
            Task::ArrayAssign(i) => {
                let m = self
                    .answer
                    .as_ref()
                    .ok_or(DIM)?
                    .output
                    .value
                    .array()?
                    .clone();
                self.ctx.set(&self.array_name(i), m)
            }
            Task::StatsResults => self.stats_menu()?,
            Task::Summary => self.stats_report(None)?,
            Task::Regression(i) => self.stats_report(Some(i))?,
            Task::StatsCalc(kind) => self.stats_input(kind)?,
            Task::ReturnStats => self.close_free_input()?,
            _ => self.table_action(t)?,
        }
        Ok(())
    }
    fn run_grid(&mut self, key: &str) -> Result<()> {
        let g = self.grid.as_ref().unwrap();
        let kind = g.kind;
        match kind {
            Sheet => self.sheet_ok()?,
            Table if key == "OK" && self.data.xs.get(g.r).copied().flatten().is_none() => {
                self.open_grid(Range)
            }
            Table => self.begin_cell()?,
            Range => {
                let row = &g.rows[0];
                let xs = sheet::table(row[0], row[1], row[2], self.data.table_kind == 0)?;
                self.data.bounds = row.clone();
                self.data.xs = xs.into_iter().map(Some).collect();
                self.refresh();
                self.open_grid(Table)
            }
            Dist(k, batch) => self.run_distribution(k, batch)?,
            DistList(k) => {
                require(!g.rows.is_empty(), "请先输入数据")?;
                self.data.previous = self.grid.take();
                self.open_grid(Dist(k, true))
            }
            Stats(..) => self.stats_menu()?,
            Array => self.finish_array()?,
            _ => self.run_problem()?,
        }
        Ok(())
    }
}
fn equivalent(a: D, b: D) -> bool {
    (a - b).abs() <= max(max(a.abs(), b.abs()), dec("1e-99")) * dec("1e-27")
}
