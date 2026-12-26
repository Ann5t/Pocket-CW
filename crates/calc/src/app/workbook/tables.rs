use super::*;
use crate::editor::{Token, count};
impl Calculator {
    pub(crate) fn refresh(&mut self) {
        if self.mode != 4 {
            return;
        }
        self.data.checked.clear();
        self.update_column(0);
        self.update_column(1);
    }
    fn function_value(&self, r: usize, i: usize) -> Option<D> {
        let x = self.data.xs.get(r).copied().flatten()?;
        if self.ctx.defs[i].is_empty() {
            return None;
        }
        let mut env = self.ctx.clone();
        env.set("x", x);
        env.scalar(&self.ctx.defs[i]).ok()
    }
    pub(crate) fn update_column(&mut self, i: usize) {
        if self.mode != 4 {
            return;
        }
        self.data.ys[i] = (0..self.data.xs.len())
            .map(|r| self.function_value(r, i))
            .collect();
        let col = if self.data.table_kind == 0 { i + 1 } else { 1 };
        if self.data.table_kind == 0 || self.data.table_kind == i + 1 {
            self.data.checked.retain(|k, _| k % sheet::WIDTH != col);
        }
    }
    pub(crate) fn restore_table(&mut self) {
        if self.mode == 4 && self.data.ys.iter().any(|v| v.len() != self.data.xs.len()) {
            self.refresh();
        }
    }
    pub(super) fn set_x(&mut self, i: usize, v: D) {
        if self.data.xs.len() <= i {
            self.data.xs.resize(i + 1, None)
        }
        self.data.xs[i] = Some(v);
        self.ctx.set("x", v);
        for j in 0..2 {
            self.data.ys[j].resize(self.data.xs.len(), None);
            self.data.ys[j][i] = self.function_value(i, j);
        }
        self.data.checked.retain(|k, _| k / sheet::WIDTH != i);
    }
    pub(super) fn table_value(&self, r: usize, c: usize) -> Result<Option<D>> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        let Some(&Some(x)) = self.data.xs.get(r) else {
            return Ok(None);
        };
        if c == 0 {
            return Ok(Some(x));
        }
        let i = usize::from(g.cols.get(c).ok_or(DIM)? == "g(x)");
        if self.ctx.defs[i].is_empty() {
            return Ok(None);
        }
        self.data.ys[i]
            .get(r)
            .copied()
            .flatten()
            .map(Some)
            .ok_or(MATH)
    }
    pub fn cell_name(&self, r: usize, c: usize) -> String {
        let Some(g) = &self.grid else {
            return String::new();
        };
        if r >= g.max || c >= g.cols.len() {
            return String::new();
        }
        if g.kind == Sheet {
            sheet::name(sheet::key(r, c))
        } else if g.numbered() {
            format!("{}{}", g.cols[c], r + 1)
        } else {
            g.cols[c].clone()
        }
    }
    pub fn cell_value(&self, r: usize, c: usize) -> Result<Option<D>> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        require(r < g.max && c < g.cols.len(), DIM)?;
        match g.kind {
            Sheet => {
                let k = sheet::key(r, c);
                if !self.data.sheet.cells.contains_key(&k) {
                    return Ok(None);
                }
                self.data.sheet.display(k, &self.ctx).map(Some)
            }
            Table
                if self.verify
                    && c > 0
                    && self.data.checked.get(&sheet::key(r, c)) != Some(&true) =>
            {
                Ok(None)
            }
            Table => self.table_value(r, c),
            DistList(_) if c == 1 => match self.data.results.get(r) {
                None => Ok(None),
                Some(v) => v.ok_or(MATH).map(Some),
            },
            _ => Ok(g.rows.get(r).and_then(|v| v.get(c)).copied()),
        }
    }
    pub(crate) fn current_cell(&self) -> Option<D> {
        let g = self.grid.as_ref()?;
        self.cell_value(g.r, g.c).ok().flatten()
    }
    pub fn cell_text(&self, r: usize, c: usize) -> String {
        let Some(g) = &self.grid else {
            return self
                .answer_grid()
                .and_then(|g| g.rows.get(r)?.get(c).copied())
                .map(|v| decimal(v, &self.ctx.prefs, None))
                .unwrap_or_default();
        };
        if matches!(g.kind, Verify(_))
            && let Some(s) = self.data.verify_entries.get(c)
            && !s.is_empty()
        {
            return s.clone();
        }
        if matches!(g.kind, Verify(1 | 2))
            && let Some(&z) = self.data.verify_values.get(c)
        {
            return format::complex(z, &self.ctx.prefs, Mode::Standard).unwrap_or_default();
        }
        match self.cell_value(r, c) {
            Ok(Some(v)) => decimal(v, &self.ctx.prefs, None),
            Ok(None) => String::new(),
            Err(_) => "错误".into(),
        }
    }
    pub fn grid_title(&self) -> String {
        let Some(g) = &self.grid else {
            return self.title();
        };
        match g.kind {
            Sheet => {
                let key = self.cell_name(g.r, g.c);
                if self.data.grab.is_some() {
                    format!("抓取 {key}")
                } else if self.data.clipboard.is_some() {
                    format!("{key} · OK 粘贴")
                } else {
                    format!("{key}   数据表格")
                }
            }
            Table if self.verify => "函数验证".to_owned(),
            _ => g.title.clone(),
        }
    }
    pub fn grid_hint(&self) -> String {
        let Some(g) = &self.grid else {
            if let Some(g) = self.answer_grid() {
                let field = if g.title == "VctAns" {
                    g.cols[g.c].clone()
                } else {
                    format!("{},{}", g.r + 1, g.c + 1)
                };
                return format!("{}[{}] = {}", g.title, field, self.cell_text(g.r, g.c));
            }
            return String::new();
        };
        let value = self.cell_text(g.r, g.c);
        let field = self.cell_name(g.r, g.c);
        let value = if value.is_empty() { "□" } else { &value };
        if self.data.grab.is_some() {
            return "方向键选择 · OK 抓取".into();
        }
        if g.editing {
            return format!("{field} =");
        }
        if g.ready {
            return match g.kind {
                Array => "OK 返回 · 方向键修改",
                Linear(_) | Poly(_) | Ineq(..) | Ratio(_) => "EXE 求解 · 方向键修改",
                _ => "EXE 执行 · 方向键修改",
            }
            .into();
        }
        match g.kind {
            Sheet => {
                if let Some(cell) = self.data.sheet.cells.get(&sheet::key(g.r, g.c)) {
                    if !self.data.show_values && cell.value.is_none() {
                        plain(&cell.row)
                    } else {
                        format!("{field} = {value}")
                    }
                } else {
                    "SHIFT ( 输入 =    工具 编辑与填充".into()
                }
            }
            Table
                if self.data.xs.is_empty()
                    && g.cols
                        .iter()
                        .skip(1)
                        .any(|s| self.ctx.defs[usize::from(s == "g(x)")].is_empty()) =>
            {
                "未注册定义方程式 · f(x) 定义".into()
            }
            Table if self.data.xs.is_empty() => "工具 · 设置表格范围".into(),
            Stats(..) => format!("{field} = {value}   EXE 录入 · OK 结果"),
            DistList(_) => if self.data.results.is_empty() {
                "EXE 录入 · OK 设置参数"
            } else {
                "修改数据后重新计算"
            }
            .into(),
            Array => format!("{}  {field} = {value}   OK 返回", g.title),
            _ => format!("{field} = {value}   EXE 确认"),
        }
    }
    pub fn grabbing(&self) -> bool {
        self.data.grab.is_some()
    }
    pub(super) fn grab_key(&mut self, k: &str, fast: bool) -> Result<()> {
        let g = self.grid.as_mut().ok_or(DIM)?;
        if matches!(k, "↶" | "AC" | "OK" | "EXE") {
            let name = sheet::name(sheet::key(g.r, g.c));
            (g.r, g.c) = self.data.grab.take().unwrap();
            if submit(k) {
                for ch in name.chars() {
                    self.ed.insert(&ch.to_string())?
                }
            }
        } else {
            g.move_key(k, fast)
        }
        Ok(())
    }
    pub(super) fn sheet_ok(&mut self) -> Result<()> {
        let g = self.grid.as_ref().unwrap();
        if let Some((src, cut)) = self.data.clipboard {
            self.data
                .sheet
                .paste(src, sheet::key(g.r, g.c), cut, &self.ctx)?;
            if cut {
                self.data.clipboard = None
            }
        } else {
            self.edit_current()?
        }
        Ok(())
    }
    fn edit_current(&mut self) -> Result<()> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        let row = self
            .data
            .sheet
            .cells
            .get(&sheet::key(g.r, g.c))
            .map(|t| t.row.clone())
            .unwrap_or_default();
        self.begin_cell()?;
        self.ed = Editor::new(row);
        Ok(())
    }
    pub(crate) fn sheet_prompt(&mut self, req: Request, mut row: Row) -> Result<()> {
        match req {
            Request::Formula | Request::ValueRange => {
                require(!row.is_empty(), "请先输入数值")?;
                if matches!(req, Request::Formula) && row[0].tag != "=" {
                    row.insert(0, Token::new("="))
                }
                require(count(&row) <= 49, "单元格超过 49 字节")?;
                self.data.fill = row;
                self.cancel_prompt();
                return self.ask(Request::CopyRange);
            }
            Request::CopyRange | Request::EditRange => {
                sheet::validate_area(&row)?;
                let p = self.prompt.as_mut().ok_or(DIM)?;
                p.request = Request::ApplyRange;
                p.title = "执行填充 · OK".into();
                return Ok(());
            }
            Request::ApplyRange => self.data.sheet.fill(&self.data.fill, &row, &self.ctx)?,
            Request::Jump => {
                let k = sheet::address(&row)?;
                self.grid.as_mut().ok_or(DIM)?.jump(k / 5, k % 5)
            }
            _ => return Err(SYNTAX),
        }
        self.cancel_prompt();
        self.refresh();
        Ok(())
    }
    pub(super) fn remove_cell(&mut self) {
        let g = self.grid.as_mut().unwrap();
        let (r, c) = (g.r, g.c);
        match g.kind {
            Sheet => {
                self.data.sheet.remove(sheet::key(r, c));
                if self.data.sheet.automatic() {
                    self.data.sheet.recalculate(&self.ctx);
                }
            }
            Stats(..) | DistList(_) => {
                if r < g.rows.len() {
                    g.rows.remove(r);
                    self.data.results.clear()
                }
            }
            Table => {
                if r < self.data.xs.len() {
                    self.data.xs.remove(r);
                    self.refresh()
                }
            }
            _ => {
                g.rows[r][c] = ZERO;
                if matches!(g.kind, Verify(_)) {
                    if let Some(s) = self.data.verify_entries.get_mut(c) {
                        s.clear();
                    }
                    if let Some(v) = self.data.verify_values.get_mut(c) {
                        *v = ZERO.into();
                    }
                }
            }
        }
    }
    pub(super) fn insert_row(&mut self) -> Result<()> {
        let g = self.grid.as_mut().ok_or(DIM)?;
        let n = if g.kind == Table {
            self.data.xs.len()
        } else {
            g.rows.len()
        };
        require(n < g.max, "已达最大行数")?;
        require(g.r <= n, "请连续输入")?;
        match g.kind {
            Stats(..) | DistList(_) => {
                g.rows.insert(g.r, g.blank());
                self.data.results.clear()
            }
            Table => {
                self.data.xs.insert(g.r, None);
                self.refresh()
            }
            _ => return Err("无法插入"),
        }
        Ok(())
    }
    pub(super) fn table_action(&mut self, t: Task) -> Result<()> {
        let g = self.grid.as_mut().ok_or(DIM)?;
        let (r, c) = (g.r, g.c);
        match t {
            Task::Clear => {
                g.jump(0, 0);
                match g.kind {
                    Sheet => self.data.sheet.clear(),
                    Table => self.data.xs.clear(),
                    Array => {
                        for row in &mut g.rows {
                            row.fill(ZERO)
                        }
                    }
                    _ => {
                        g.rows.clear();
                        self.data.results.clear()
                    }
                }
                self.clear();
                self.refresh()
            }
            Task::Insert => self.insert_row()?,
            Task::Sort(j, descending) => g.rows.sort_by(|a, b| {
                let x = a[j].partial_cmp(&b[j]).unwrap_or(std::cmp::Ordering::Equal);
                if descending { x.reverse() } else { x }
            }),
            Task::SetFreq(b) => {
                if let Stats(pair, old) = g.kind
                    && b != old
                {
                    self.open_grid(Stats(pair, b))
                }
            }
            Task::SetTable(i) => {
                if i != self.data.table_kind {
                    self.data.reset_table(false)
                }
                self.data.table_kind = i;
                self.refresh();
                self.open_grid(Table)
            }
            Task::ClearFunctions => self.data.checked.clear(),
            Task::Refresh if g.kind == Sheet => self.data.sheet.recalculate(&self.ctx),
            Task::Refresh => self.refresh(),
            Task::AutoSheet(on) => self.data.sheet.set_automatic(on, &self.ctx),
            Task::SheetEdit => self.edit_current()?,
            Task::SheetClip(cut) => {
                let k = sheet::key(r, c);
                require(self.data.sheet.cells.contains_key(&k), "单元格为空")?;
                self.data.clipboard = Some((k, cut));
            }
            Task::SheetGrab => self.data.grab = Some((r, c)),
            Task::ShowCell(b) => self.data.show_values = b,
            Task::Bytes => self.report(
                "剩余字节",
                vec![Line::text(format!(
                    "{} / 1700",
                    1700 - self.data.sheet.used()
                ))],
            ),
            _ => return Err(SYNTAX),
        }
        Ok(())
    }
    pub(super) fn run_distribution(&mut self, k: usize, batch: bool) -> Result<()> {
        let args = &self.grid.as_ref().unwrap().rows[0];
        if batch {
            let prev = self.data.previous.as_ref().ok_or(DIM)?;
            self.data.results = prev
                .rows
                .iter()
                .map(|r| {
                    let mut v = vec![r[0]];
                    v.extend_from_slice(args);
                    distribution::evaluate(k, &v).ok()
                })
                .collect();
            self.grid = self.data.previous.take();
            self.grid.as_mut().unwrap().jump(0, 0)
        } else {
            let v = distribution::evaluate(k, args)?;
            self.ctx.ans = v.into();
            self.report(
                distribution::NAMES[k],
                vec![Line::number(if k == 4 { "x =" } else { "P =" }, v)],
            );
            self.pages.as_mut().unwrap().decimal = true;
        }
        Ok(())
    }
    fn summary(&self) -> Result<stats::Values> {
        let g = self
            .grid
            .as_ref()
            .or(self.data.previous.as_ref())
            .ok_or(DIM)?;
        if let Stats(pair, freq) = g.kind {
            stats::summarize(&g.rows, pair, freq)
        } else {
            Err(DIM)
        }
    }
    fn fit(&self, kind: usize) -> Result<Fit> {
        let g = self
            .grid
            .as_ref()
            .or(self.data.previous.as_ref())
            .ok_or(DIM)?;
        if let Stats(true, freq) = g.kind {
            stats::regression(&g.rows, kind, freq)
        } else {
            Err(DIM)
        }
    }
    pub(super) fn stats_menu(&mut self) -> Result<()> {
        self.summary()?;
        let g = self.grid.as_ref().unwrap();
        let pair = matches!(g.kind, Stats(true, _));
        let list = |calc: bool| {
            stats::MODELS
                .iter()
                .enumerate()
                .map(|(i, &s)| {
                    Item::work(
                        s,
                        if calc {
                            Task::StatsCalc(Some(i))
                        } else {
                            Task::Regression(i)
                        },
                    )
                })
                .collect()
        };
        let mut options = vec![Item::work(
            if pair {
                "双变量结果"
            } else {
                "单变量结果"
            },
            Task::Summary,
        )];
        if pair {
            options.extend([
                Item::open("回归计算结果", list(false)),
                Item::open("统计计算", list(true)),
            ])
        } else {
            options.push(Item::work("统计计算", Task::StatsCalc(None)))
        }
        self.menu("统计", options);
        Ok(())
    }
    pub(super) fn stats_report(&mut self, kind: Option<usize>) -> Result<()> {
        let values = if let Some(i) = kind {
            self.fit(i)?.values()
        } else {
            self.summary()?
        };
        let items = values
            .into_iter()
            .map(|(name, v)| {
                Ok(Item::new(
                    name.clone(),
                    Command::Show(Line::number(format!("{name} ="), limit(v)?)),
                )
                .detail(decimal(v, &self.ctx.prefs, None)))
            })
            .collect::<Result<Vec<_>>>()?;
        self.menu(kind.map_or("统计结果", |i| stats::MODELS[i]), items);
        Ok(())
    }
    pub(super) fn stats_input(&mut self, kind: Option<usize>) -> Result<()> {
        let mut locals = self.summary()?;
        self.data.fit = kind.map(|i| self.fit(i)).transpose()?;
        if let Some(f) = self.data.fit {
            locals.extend(f.values())
        }
        self.data.locals = locals;
        self.data.input_title = "统计计算".into();
        if self.grid.is_some() {
            self.data.previous = self.grid.take();
        }
        self.clear();
        Ok(())
    }
}
