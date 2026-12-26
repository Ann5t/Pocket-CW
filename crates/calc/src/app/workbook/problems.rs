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
        let (l, r) = sides(&self.ed.root)?;
        let names = std::iter::once("x")
            .chain(VARS.into_iter().filter(|&n| n != "x"))
            .filter(|&t| l.has(t) || r.as_ref().is_some_and(|r| r.has(t)))
            .collect::<Vec<_>>();
        require(!names.is_empty(), "请输入变量")?;
        self.data.solver = self.ed.root.clone();
        if names.len() == 1 {
            self.solver_fields(names[0])?
        } else {
            self.menu(
                "求解变量",
                names
                    .into_iter()
                    .map(|n| Item::work(n, Task::SolveFor(n.into())))
                    .collect(),
            )
        }
        Ok(())
    }
    pub(super) fn solver_fields(&mut self, key: &str) -> Result<()> {
        let (l, r) = sides(&self.data.solver)?;
        let mut cols = VARS
            .into_iter()
            .filter(|&k| k != key && (l.has(k) || r.as_ref().is_some_and(|r| r.has(k))))
            .collect::<Vec<_>>();
        cols.push(key);
        let values = cols
            .iter()
            .map(|name| self.ctx.get(name)?.real())
            .collect::<Result<Vec<_>>>()?;
        self.data.solving = false;
        self.grid = Some(Grid::single(
            Solver,
            format!("求解 {key} · 末列为初值"),
            &cols,
            values,
        ));
        self.clear();
        Ok(())
    }
    fn solve_now(&mut self) -> Result<()> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        let (l, r) = sides(&self.data.solver)?;
        let mut env = self.ctx.clone();
        for (key, &v) in g.cols.iter().zip(&g.rows[0]) {
            env.set(key, v)
        }
        let key = g.cols.last().ok_or(DIM)?.to_owned();
        let mut f = |x: D| {
            env.set(&key, x);
            let left = env.evaluate(&l)?.value.real()?;
            let right = if let Some(e) = &r {
                env.evaluate(e)?.value.real()?
            } else {
                ZERO
            };
            Ok(left - right)
        };
        let x = limit(calculus::solve(&mut f, *g.rows[0].last().ok_or(DIM)?)?)?;
        let delta = f(x)?;
        self.ctx.vars = env.vars;
        self.report(
            "求解方程",
            vec![
                Line::number(format!("{key} ="), x),
                Line::number("左边 − 右边", delta),
            ],
        );
        Ok(())
    }
    fn check_menu(&mut self, kind: GridKind) {
        let answer = |title: &str, i| Item::work(title, Task::CheckAnswer(i));
        if kind == Linear(2) {
            self.menu(
                "线性方程组答案",
                vec![answer("输入解", 5), answer("无解", 6), answer("无数解", 7)],
            );
        } else {
            self.menu(
                "二次方程答案",
                vec![
                    Item::open(
                        "解",
                        vec![answer("1个解", 1), answer("2个解", 2), answer("无实根", 0)],
                    ),
                    answer("最大值", 3),
                    answer("最小值", 4),
                ],
            )
        }
    }
    fn verdict(&mut self, yes: bool) {
        self.report(
            "运算验证",
            vec![Line::text(if yes { "True" } else { "False" })],
        )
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
    pub(super) fn run_problem(&mut self) -> Result<()> {
        let g = self.grid.as_ref().ok_or(DIM)?;
        if self.verify && matches!(g.kind, Linear(2) | Poly(2)) {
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
                require(!q.is_zero(), MATH)?;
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
    pub(super) fn finish_array(&mut self) -> Result<()> {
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
