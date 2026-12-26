use super::*;
use crate::{
    equations::{extrema, inequality, roots},
    linear::simultaneous,
    parser::parse,
};
fn sides(row: &Row) -> Result<(parser::Expr, Option<parser::Expr>)> {
    let mut parts = row.split(|t| t.tag == "=");
    let lhs = parse(parts.next().ok_or(SYNTAX)?, 0)?;
    let rhs = parts.next().map(|r| parse(r, 0)).transpose()?;
    require(parts.next().is_none(), SYNTAX)?;
    Ok((lhs, rhs))
}
impl Calculator {
    pub(crate) fn solve_input(&mut self) -> Result<()> {
        self.choose_target(None)
    }
    pub(crate) fn retry_solver(&mut self) -> Result<()> {
        let grid = self.grid.as_ref().ok_or(DIM)?;
        let key = grid.cols.first().ok_or(DIM)?.clone();
        let guess = grid
            .rows
            .first()
            .and_then(|r| r.first())
            .copied()
            .ok_or(DIM)?;
        self.grid_back()?;
        self.choose_target(Some((&key, guess)))
    }
    fn choose_target(&mut self, retry: Option<(&str, D)>) -> Result<()> {
        let (l, r) = sides(&self.ed.root)?;
        let names = std::iter::once("x")
            .chain(VARS.into_iter().filter(|&n| n != "x"))
            .filter(|&t| l.has(t) || r.as_ref().is_some_and(|r| r.has(t)))
            .collect::<Vec<_>>();
        require(!names.is_empty(), "请输入变量")?;
        self.data.solver = self.ed.root.clone();
        let guess = |name: &str| retry.filter(|(n, _)| *n == name).map(|(_, x)| x);
        if names.len() == 1 {
            self.solver_fields(names[0], guess(names[0]))?
        } else {
            let choice = names.iter().position(|s| guess(s).is_some()).unwrap_or(0);
            self.menu(
                "求解变量",
                names
                    .into_iter()
                    .map(|n| Item::work(n, Task::SolveFor(n.into(), guess(n))))
                    .collect(),
            );
            self.menus.last_mut().unwrap().index = choice;
        }
        Ok(())
    }
    pub(super) fn solver_fields(&mut self, key: &str, guess: Option<D>) -> Result<()> {
        // Other variables are already bound. Only expose the target as the
        // initial guess, so typing it can never overwrite a parameter.
        let initial = if let Some(x) = guess {
            x
        } else {
            self.ctx.get(key)?.real()?
        };
        self.data.solving = false;
        self.grid = Some(Grid::single(Solver, "输入初始值", &[key], vec![initial]));
        self.clear();
        Ok(())
    }
    pub(super) fn solve_now(&mut self) -> Result<()> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        let (l, r) = sides(&self.data.solver)?;
        let mut env = self.ctx.clone();
        for (key, &v) in g.cols.iter().zip(&g.rows[0]) {
            env.set(key, v)
        }
        let key = g.cols.last().ok_or(DIM)?.to_owned();
        let mut f = |x: D| {
            env.vars.insert(key.clone(), x.into());
            let left = env.evaluate_with_guard(&l, true)?.value.real()?;
            let right = if let Some(e) = &r {
                env.evaluate_with_guard(e, true)?.value.real()?
            } else {
                ZERO
            };
            Ok(left - right)
        };
        let mut guess = g.rows[0][0];
        let root = calculus::newton(&mut f, &mut guess)?;
        let Some(x) = root else {
            self.grid.as_mut().unwrap().rows[0][0] = guess;
            self.menu(
                "尚未收敛",
                vec![
                    Item::work("继续", Task::ContinueSolve),
                    Item::work("退出", Task::ExitSolve),
                ],
            );
            return Ok(());
        };
        // Re-evaluate the two sides at the actual value stored in the
        // calculator register, not at a hidden Newton iterate.
        let x = limit(math::significant(x))?;
        env.set(&key, x);
        let lhs = env.evaluate(&l)?.value.real()?;
        let rhs = match &r {
            Some(side) => env.evaluate(side)?.value.real()?,
            None => ZERO,
        };
        let delta = limit(math::significant(math::add_register(lhs, -rhs)))?;
        self.ctx.set(&key, x);
        self.report(
            "求解方程",
            vec![
                Line::number(format!("{key} ="), x),
                Line::number("L−R =", delta),
            ],
        );
        if let Some(p) = self.pages.as_mut() {
            p.decimal = true;
        }
        Ok(())
    }
    pub(in crate::app) fn check_menu(&mut self, kind: GridKind) {
        let answer = |title: &str, i| Item::work(title, Task::CheckAnswer(i));
        if kind == Linear(2) {
            self.menu(
                "线性方程组答案",
                vec![answer("输入解", 5), answer("无解", 6), answer("无数解", 7)],
            );
        } else {
            let mut counts = vec![answer("1个解", 1), answer("2个解", 2)];
            if !self.data.complex_roots {
                counts.push(answer("无实根", 0));
            }
            self.menu(
                "二次方程答案",
                vec![
                    Item::open("解", counts),
                    answer("最大值", 3),
                    answer("最小值", 4),
                ],
            )
        }
    }
    fn verdict(&mut self, yes: bool) {
        // Only a correct response unlocks the two actions. Retain the
        // selected row when the host suspends the calculator.
        let lines = if yes {
            ["返回方程", "确认解"]
                .into_iter()
                .map(|label| Line {
                    label: label.into(),
                    ..Line::text("True")
                })
                .collect()
        } else {
            vec![Line::text("False")]
        };
        self.report("运算验证", lines)
    }
    pub(super) fn answer_fields(&mut self, which: usize) -> Result<()> {
        let prev = self.grid.as_ref().ok_or(DIM)?;
        if which == 0 {
            let all = roots(&prev.rows[0])?;
            self.verdict(all.iter().all(|z| !z.i.is_zero()))
        } else if which >= 6 {
            let s = simultaneous(prev.rows.clone());
            self.verdict(s == Err(if which == 6 { "无解" } else { "无穷多解" }))
        } else {
            let names = match which {
                1 => &["x"][..],
                2 => &["x₁", "x₂"][..],
                _ => &["x", "y"][..],
            };
            self.data.previous = self.grid.take();
            self.data.verify_values = vec![ZERO.into(); names.len()];
            self.data.verify_entries.clear();
            self.grid = Some(Grid::new(Verify(which), "输入解", names, 1, true));
        }
        Ok(())
    }
    fn check_solution(&mut self, i: usize) -> Result<()> {
        let prior = self.data.previous.as_ref().ok_or(DIM)?;
        let row = &self.grid.as_ref().unwrap().rows[0];
        let a = &prior.rows[0];
        let yes = match i {
            1 | 2 => {
                let mut xs = roots(a)?;
                xs.retain(|v| self.data.complex_roots || v.i.is_zero());
                xs.dedup();
                xs.len() == i
                    && xs.iter().all(|&v| {
                        self.data
                            .verify_values
                            .iter()
                            .any(|&y| equivalent(v.r, y.r) && equivalent(v.i, y.i))
                    })
            }
            3 | 4 => extrema(a)?.iter().any(|&(max, x, y)| {
                max == (i == 3) && equivalent(x, row[0]) && equivalent(y, row[1])
            }),
            5 => simultaneous(prior.rows.clone())
                .is_ok_and(|xs| xs.iter().zip(row).all(|(&a, &b)| equivalent(a, b))),
            _ => false,
        };
        if yes {
            self.grid = self.data.previous.take()
        }
        self.verdict(yes);
        Ok(())
    }
    pub(in crate::app) fn run_problem(&mut self, review: bool) -> Result<()> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        if !review && self.verify && matches!(g.kind, Linear(2) | Poly(2)) {
            if g.kind == Poly(2) {
                roots(&g.rows[0])?;
            }
            self.check_menu(g.kind);
            return Ok(());
        }
        let a = g.rows.first().ok_or(DIM)?;
        let title = g.title.clone();
        match g.kind {
            Linear(_) => {
                let lines = match simultaneous(g.rows.clone()) {
                    Ok(values) => values
                        .into_iter()
                        .zip(["x", "y", "z", "t"])
                        .map(|(v, k)| Ok(Line::number(format!("{k} ="), limit(v)?)))
                        .collect::<Result<_>>()?,
                    Err(e @ ("无解" | "无穷多解")) => vec![Line::text(e)],
                    Err(e) => return Err(e),
                };
                self.report("线性方程组", lines)
            }
            Poly(n) => {
                let mut lines = roots(a)?
                    .into_iter()
                    .filter(|v| self.data.complex_roots || v.i.is_zero())
                    .zip(["₁", "₂", "₃", "₄"])
                    .map(|(v, c)| {
                        let mut line = Line::number(format!("x{c} ="), v);
                        if n == 2 && v.i.is_zero() {
                            let center = -a[1] / (d(2) * a[0]);
                            line.summands = Some([center, v.r - center]);
                        }
                        line
                    })
                    .collect::<Vec<_>>();
                if lines.is_empty() {
                    lines.push(Line::text("无实根"))
                }
                if n < 4 {
                    let turning = extrema(a)?;
                    if turning.is_empty() {
                        lines.push(Line::text("无极值"))
                    }
                    for (max, x, y) in turning {
                        let t = if max { "极大值" } else { "极小值" };
                        lines.push(Line::number(format!("{t} · x ="), limit(x)?));
                        lines.push(Line::number(format!("{t} · y ="), limit(y)?))
                    }
                }
                self.report("多项式方程", lines)
            }
            Ineq(_, j) => self.report(
                "不等式",
                vec![Line::text(inequality(a, SIGNS[j], &self.ctx.prefs)?)],
            ),
            Ratio(i) => {
                let (p, q) = if i == 0 { (a[0], a[1]) } else { (a[1], a[0]) };
                require(a.iter().all(|v| !v.is_zero()), MATH)?;
                self.report(title, vec![Line::number("X =", limit(p * a[2] / q)?)])
            }
            Solver => self.solve_now()?,
            Verify(i) => self.check_solution(i)?,
            _ => return Err(DIM),
        }
        Ok(())
    }
    pub(super) fn array_name(&self, i: usize) -> String {
        format!("{}{}", if self.mode == 9 { "Mat" } else { "Vct" }, VARS[i])
    }
    pub(super) fn size_menu(&mut self, i: usize, h: usize, w: usize) {
        let name = self.array_name(i);
        let vector = self.mode == 10;
        let dim = |label: &str, row: bool, choices: std::ops::RangeInclusive<usize>| {
            let sizes = choices
                .map(|n| {
                    let action = if row {
                        Task::ArraySize(i, n, w)
                    } else {
                        Task::ArraySize(i, h, n)
                    };
                    Item::work(n.to_string(), action).detail(if n == if row { h } else { w } {
                        "✓"
                    } else {
                        ""
                    })
                })
                .collect();
            Item::open(label, sizes).detail(if row { h } else { w }.to_string())
        };
        let mut items = if vector {
            vec![dim("维数", false, 2..=3)]
        } else {
            vec![dim("行数", true, 1..=4), dim("列数", false, 1..=4)]
        };
        items.push(Item::work("确认", Task::ArrayEdit(i, true, h, w)));
        let index = items.len() - 1;
        self.menu(
            format!(
                "{name} · {}",
                if vector {
                    "向量维数"
                } else {
                    "矩阵大小"
                }
            ),
            items,
        );
        self.menus.last_mut().unwrap().index = index
    }
    pub fn answer_grid(&self) -> Option<Grid> {
        let a = self.answer.as_ref()?.output.value.array().ok()?;
        let (h, w) = (a.rows.len(), a.rows.first()?.len());
        let cols = if a.vector {
            &["x", "y", "z"][..]
        } else {
            &["1", "2", "3", "4"][..]
        };
        if w == 0 || w > cols.len() || h > 4 || a.rows.iter().any(|r| r.len() != w) {
            return None;
        }
        let mut g = Grid::new(
            Array,
            if a.vector { "VctAns" } else { "MatAns" },
            &cols[..w],
            h,
            false,
        );
        g.rows = a.rows.clone();
        g.jump(self.data.selection.0, self.data.selection.1);
        Some(g)
    }
    pub fn selected_element(&self) -> Option<D> {
        let g = self.answer_grid()?;
        Some(g.rows[g.r][g.c])
    }
    pub(crate) fn array_key(&mut self, k: &str, fast: bool) -> Result<bool> {
        let Some(mut g) = self.answer_grid() else {
            return Ok(false);
        };
        if arrow(k) {
            g.move_key(k, fast);
        } else if let Some(cell) = k.strip_prefix("cell/") {
            let (r, c) = cell.split_once('/').ok_or(SYNTAX)?;
            g.jump(
                r.parse().map_err(|_| SYNTAX)?,
                c.parse().map_err(|_| SYNTAX)?,
            );
        } else if matches!(k, "OK" | "↶") {
            self.answer = None;
            self.ed.set(vec![], self.ed.root.len());
            return Ok(true);
        } else {
            return Ok(false);
        }
        self.data.selection = (g.r, g.c);
        Ok(true)
    }
    pub(super) fn array_edit(&mut self, i: usize, new: bool, h: usize, w: usize) -> Result<()> {
        let name = self.array_name(i);
        let rows = if new {
            vec![vec![ZERO; w]; h]
        } else {
            self.ctx.get(&name)?.array()?.rows.clone()
        };
        let cols = if self.mode == 9 {
            &["1", "2", "3", "4"][..rows[0].len()]
        } else {
            &["x", "y", "z"][..rows[0].len()]
        };
        let mut g = Grid::new(Array, name, cols, rows.len(), false);
        g.rows = rows;
        self.data.old_edit = Some((std::mem::take(&mut self.ed), self.answer.take()));
        self.grid = Some(g);
        Ok(())
    }
    pub(crate) fn finish_array(&mut self) -> Result<()> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        let m = linear::matrix(g.rows.clone(), self.mode == 10)?;
        self.ctx.set(&g.title, m);
        self.grid = None;
        if let Some((editor, answer)) = self.data.old_edit.take() {
            self.ed = editor;
            self.answer = answer
        }
        Ok(())
    }
}
