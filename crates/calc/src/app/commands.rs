use super::*;

fn commands(label: &str, tags: &[&str]) -> Item {
    Item::open(
        label,
        tags.iter()
            .map(|t| Item::insert(catalog::label(t), t))
            .collect(),
    )
}
fn options(title: &str, setting: &'static str, choices: &[&str], active: usize) -> Item {
    Item::open(
        title,
        choices
            .iter()
            .enumerate()
            .map(|(i, t)| {
                Item::new(*t, Command::Pref(setting, i)).detail(if i == active {
                    "✓"
                } else {
                    ""
                })
            })
            .collect(),
    )
}
fn toggle(title: &str, key: &'static str, value: bool) -> Item {
    options(title, key, &["开", "关"], usize::from(!value))
}
fn digits(
    label: &str,
    key: &'static str,
    range: std::ops::RangeInclusive<usize>,
    current: Option<usize>,
) -> Item {
    Item::open(
        label,
        range
            .map(|i| {
                Item::new(format!("{label} {i}"), Command::Pref(key, i))
                    .detail(if Some(i) == current { "✓" } else { "" })
            })
            .collect(),
    )
}
fn confirm(title: &str, action: Command) -> Item {
    Item::open(
        title,
        vec![Item::new("否", Command::Back), Item::new("是", action)],
    )
}
impl Calculator {
    pub(super) fn preferences(&mut self) {
        let p = self.ctx.prefs;
        let precision = match p.precision {
            Precision::Norm1 => (None, None, Some(1)),
            Precision::Norm2 => (None, None, Some(2)),
            Precision::Fix(n) => (Some(n as usize), None, None),
            Precision::Sci(n) => (None, Some(n as usize), None),
        };
        let calc = vec![
            options(
                "输入/输出",
                "io",
                &[
                    "数学输入/数学输出",
                    "数学输入/小数输出",
                    "线性输入/线性输出",
                    "线性输入/小数输出",
                ],
                p.io as usize,
            ),
            options(
                "角度单位",
                "angle",
                &["度(D)", "弧度(R)", "百分度(G)"],
                p.angle as usize,
            ),
            Item::open(
                "显示格式",
                vec![
                    digits("位数(Fix)", "fix", 0..=9, precision.0),
                    digits("科学(Sci)", "sci", 1..=10, precision.1),
                    digits("常规(Norm)", "norm", 1..=2, precision.2),
                ],
            ),
            toggle("工程符号", "eng", p.eng),
            options(
                "分数结果",
                "mixed",
                &["带分数", "假分数"],
                usize::from(!p.mixed),
            ),
            options("复数结果", "polar", &["a+bi", "r∠θ"], usize::from(p.polar)),
            options(
                "小数点显示",
                "comma",
                &["句点", "逗号"],
                usize::from(p.comma),
            ),
            toggle("数字分隔符", "groups", p.groups),
        ];
        let system = vec![
            options(
                "对比度",
                "contrast",
                &["1", "2", "3", "4", "5"],
                p.contrast as usize,
            ),
            options(
                "语言",
                "language",
                &["English", "中文"],
                usize::from(!p.english),
            ),
            options("多行字体", "font", &["普通字体", "小字体"], p.font as usize),
            toggle("按键振动", "haptic", p.haptic),
            Item::new("黑白机身", Command::Theme).detail(if p.dark { "黑款" } else { "白款" }),
            Item::new("关于随身科学计算器", Command::About),
        ];
        let reset = ["设置 & 数据", "变量存储器", "全部初始化"]
            .iter()
            .enumerate()
            .map(|(i, s)| confirm(s, Command::Reset(i)))
            .collect();
        self.menu(
            "设置",
            vec![
                Item::open("计算设置", calc),
                Item::open("系统设置", system),
                Item::open("复位", reset),
            ],
        )
    }
    fn set_pref(&mut self, key: &str, i: usize) {
        let p = &mut self.ctx.prefs;
        match key {
            "io" => {
                if (p.io < 2) != (i < 2) {
                    self.ctx.defs = Default::default()
                }
                if p.io != i as u8 {
                    self.data.reset_table(false)
                }
                p.io = i as u8;
                self.history.clear();
                self.history_at = None;
            }
            "angle" => p.angle = [Angle::Degree, Angle::Radian, Angle::Grad][i],
            "fix" => p.precision = Precision::Fix(i as u8),
            "sci" => p.precision = Precision::Sci(i as u8),
            "norm" => {
                p.precision = if i == 1 {
                    Precision::Norm1
                } else {
                    Precision::Norm2
                }
            }
            "eng" => p.eng = i == 0,
            "mixed" => p.mixed = i == 0,
            "polar" => p.polar = i == 1,
            "comma" => p.comma = i == 1,
            "groups" => p.groups = i == 0,
            "contrast" => p.contrast = i as u8,
            "font" => p.font = i as u8,
            "language" => p.english = i == 0,
            "haptic" => p.haptic = i == 0,
            _ => {}
        }
        let levels = if matches!(key, "fix" | "sci" | "norm") {
            2
        } else {
            1
        };
        // Rebuild checked options so revisiting a child menu reflects the change.
        let indices: Vec<usize> = self
            .menus
            .iter()
            .take(self.menus.len().saturating_sub(levels))
            .map(|m| m.index)
            .collect();
        self.menus.clear();
        self.preferences();
        for (j, i) in indices.iter().copied().enumerate() {
            if let Some(m) = self.menus.last_mut() {
                m.index = i
            }
            if j + 1 < indices.len() {
                let _ = self.pick(i);
            }
        }
    }
    fn reset(&mut self, i: usize) {
        let prefs = self.ctx.prefs;
        if i != 0 {
            self.ctx.ans = Value::default();
            self.ctx.vars.retain(|k, _| !VARS.contains(&k.as_str()));
        }
        if i == 1 {
            self.menus.clear();
            return;
        }
        self.ctx.vars.retain(|k, _| VARS.contains(&k.as_str()));
        self.ctx.defs = Default::default();
        self.ctx.prefs = Prefs {
            dark: prefs.dark,
            contrast: prefs.contrast,
            english: prefs.english,
            ..Prefs::default()
        };
        self.grid = None;
        self.data = Data::default();
        self.manual = false;
        self.verify = false;
        self.change(0);
        self.home()
    }
    pub(super) fn catalog(&mut self) {
        let mut items = self.special_catalog();
        if self.verify {
            items.push(commands("运算验证", &RELATIONS))
        }
        if self.mode == 8 {
            items.extend([
                commands("十六进制数码", &["A", "B", "C", "D", "E", "F"]),
                commands("位运算", &["Neg(", "Not(", "and", "or", "xor", "xnor"]),
                Item::open(
                    "进制前缀",
                    ["d", "h", "b", "o"]
                        .iter()
                        .map(|s| Item::insert(*s, &format!("{s}:")))
                        .collect(),
                ),
                commands("其他", &["Ans", "(-)"]),
            ]);
            self.menu("目录", items);
            return;
        }
        if self.mode == 7 {
            items.push(commands(
                "复数",
                &["i", "∠", "Conjg(", "Arg(", "ReP(", "ImP("],
            ))
        }
        if matches!(self.mode, 9 | 10) {
            let mat = self.mode == 9;
            let label = APPS[self.mode];
            let prefix = if mat { "Mat" } else { "Vct" };
            let ops = if mat {
                vec![
                    ("行列式", "Det("),
                    ("转置矩阵", "Trn("),
                    ("单位矩阵", "Identity("),
                    ("矩阵的平方", "²"),
                    ("矩阵的立方", "³"),
                    ("逆矩阵", "⁻¹"),
                ]
            } else {
                vec![
                    ("数量积", "•"),
                    ("向量积", "×"),
                    ("两个向量的夹角", "Angle("),
                    ("单位向量", "UnitV("),
                ]
            };
            let mut sub = ["A", "B", "C", "D", "Ans"]
                .iter()
                .map(|k| {
                    let t = format!("{prefix}{k}");
                    Item::insert(t.clone(), &t)
                })
                .collect::<Vec<_>>();
            sub.push(Item::open(
                format!("{label}计算"),
                ops.iter().map(|(k, t)| Item::insert(*k, t)).collect(),
            ));
            items.push(Item::open(label, sub));
        }
        if self.data.solving {
            items.push(commands("方程", &["="]));
        }
        let supported = |label: &str, tags: &[&str]| {
            commands(
                label,
                &tags
                    .iter()
                    .copied()
                    .filter(|t| self.available(t))
                    .collect::<Vec<_>>(),
            )
        };
        let mut analysis = vec!["diff", "integral", "sum", "÷R"];
        if self.manual && self.mode == 0 {
            analysis.push("Simp")
        }
        analysis.extend(["log(", "logbase", "ln(", "product"]);
        let mut store = vec![Item::insert(":", ":")];
        store.extend(VARS.iter().map(|k| {
            let t = format!("→{k}");
            Item::insert(t.clone(), &t)
        }));
        items.extend([
            supported("函数与分析", &analysis),
            supported("概率", &["%", "!", "nPr", "nCr", "Ran#", "RanInt#("]),
            commands("数值计算", &["abs", "Rnd(", "Int(", "Intg("]),
            supported(
                "角度/坐标转换/六十进制",
                &["°D", "ʳ", "ᵍ", "Pol(", "Rec(", "°"],
            ),
            commands(
                "双曲函数/三角函数",
                &[
                    "sinh(", "cosh(", "tanh(", "asinh(", "acosh(", "atanh(", "sin(", "cos(",
                    "tan(", "asin(", "acos(", "atan(",
                ],
            ),
            Item::open(
                "工程符号",
                format::PREFIXES
                    .iter()
                    .map(|(s, n)| {
                        Item::insert(
                            format!("{s}   10{}", format::superscript(*n as i64)),
                            &format!("eng:{s}"),
                        )
                    })
                    .collect(),
            ),
            Item::open(
                "科学常数",
                catalog::CONSTANTS
                    .iter()
                    .map(|(group, list)| {
                        Item::open(
                            *group,
                            list.iter()
                                .map(|(s, _)| Item::insert(*s, &format!("const:{s}")))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            Item::open(
                "单位换算",
                catalog::UNITS
                    .iter()
                    .map(|(group, list)| {
                        Item::open(
                            *group,
                            list.iter()
                                .flat_map(|(a, b, _, _)| [format!("{a}→{b}"), format!("{b}→{a}")])
                                .map(|s| Item::insert(s.clone(), &s))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            Item::open("多语句/赋值", store),
            commands(
                "其他",
                &[
                    "Ans", "π", "e", "sqrt", "root", "⁻¹", "²", "pow", "(-)", ",", "(", ")",
                ],
            ),
        ]);
        self.menu("目录", items)
    }
    pub(super) fn functions(&mut self, only: bool) {
        let mut items = vec![];
        for i in 0..=1 {
            if self
                .prompt
                .as_ref()
                .is_some_and(|p| matches!(p.request,Request::Define(j) if j==i))
            {
                continue;
            }
            if !only {
                items.push(Item::insert(
                    if i == 0 { "f(x)" } else { "g(x)" },
                    if i == 0 { "f(" } else { "g(" },
                ))
            }
        }
        if self.prompt.is_none()
            && (matches!(self.mode, 0 | 1 | 3 | 4 | 7 | 9 | 10) || self.data.solving)
        {
            for i in 0..=1 {
                items.push(Item::new(
                    if i == 0 { "定义f(x)" } else { "定义g(x)" },
                    Command::Ask(Request::Define(i)),
                ))
            }
        }
        if self.mode != 8 && !items.is_empty() {
            self.menu(if only { "定义f(x)/g(x)" } else { "函数" }, items);
        }
    }
    pub(super) fn variables(&mut self) {
        let entries = VARS
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let val = self.ctx.get(v).unwrap_or_default();
                let tag = if self.mode == 8 {
                    format!("var:{v}")
                } else {
                    v.to_string()
                };
                Item::open(
                    format!("{v} ="),
                    vec![
                        Item::new("赋值", Command::Assign(i)),
                        Item::insert("调用", &tag),
                        Item::new("编辑", Command::Ask(Request::Variable(i))),
                    ],
                )
                .detail(
                    format::value(
                        &val,
                        &Prefs {
                            precision: Precision::Norm1,
                            eng: false,
                            ..self.ctx.prefs
                        },
                        Mode::Decimal,
                    )
                    .unwrap_or_else(String::from),
                )
            })
            .collect();
        self.menu("变量", entries)
    }
    pub(super) fn ask(&mut self, request: Request) -> Result<()> {
        require(self.prompt.is_none(), "请先完成输入")?;
        let (title, initial) = match request {
            Request::Define(i) => (
                format!("定义{}(x) =", if i == 0 { "f" } else { "g" }),
                self.ctx.defs[i].clone(),
            ),
            Request::Variable(i) => (format!("{} =", VARS[i]), vec![]),
            Request::Formula => ("填充公式".into(), editor::tokens("=")),
            Request::ValueRange => ("填充值".into(), vec![]),
            Request::CopyRange | Request::EditRange | Request::ApplyRange => {
                let g = self.grid.as_ref().ok_or(DIM)?;
                let name = self.cell_name(g.r, g.c);
                (
                    "范围".into(),
                    crate::sheet::chars(&format!("{name}:{name}")),
                )
            }
            Request::Jump => ("前往单元格".into(), vec![]),
        };
        self.menus.clear();
        self.prompt = Some(Prompt {
            title,
            request,
            ed: std::mem::replace(&mut self.ed, Editor::new(initial)),
            answer: self.answer.take(),
        });
        Ok(())
    }
    pub(super) fn cancel_prompt(&mut self) {
        if let Some(p) = self.prompt.take() {
            self.ed = p.ed;
            self.answer = p.answer;
        }
    }
    pub(super) fn submit_prompt(&mut self) -> Result<()> {
        let req = self.prompt.as_ref().unwrap().request.clone();
        let row = self.ed.root.clone();
        match req {
            Request::Define(i) => {
                self.ctx.define(i, row)?;
                self.update_column(i);
            }
            Request::Variable(i) => {
                let v = self.context().calculate(&row)?.z()?;
                self.ctx.set(VARS[i], v);
                self.cancel_prompt();
                self.variables();
                self.menus.last_mut().unwrap().index = i;
            }
            _ => return self.sheet_prompt(req, row),
        }
        self.cancel_prompt();
        Ok(())
    }
    pub(super) fn format_menu(&mut self) -> Result<()> {
        if self.mode == 8 {
            let index = BASES
                .iter()
                .position(|&b| b == self.ctx.base)
                .ok_or(SYNTAX)?;
            self.ctx.base = BASES[(index + 1) % 4];
            return Ok(());
        }
        let Some(a) = &self.answer else { return Ok(()) };
        if a.text.is_some() {
            return Ok(());
        }
        let mut items = vec![];
        let mut add = |s: &str, m| items.push(Item::new(s, Command::Format(m)));
        add("标准", Mode::Standard);
        add("小数", Mode::Decimal);
        let v = a.output.value.real().ok();
        if v.is_some_and(|x| int(x, 2, 9999999999).is_ok()) {
            add("质因数分解", Mode::Factor)
        }
        if self.mode == 7 {
            add("代数形式(a+bi)", Mode::Cart);
            if !v.is_some_and(|x| x.is_zero()) {
                add("极坐标形式(r∠θ)", Mode::Polar)
            }
        }
        if let Some(x) = v {
            if !x.frac().is_zero() && ratio(x, 99999999).is_some() {
                add("假分数", Mode::Improper);
                add("带分数", Mode::Mixed)
            }
            add(
                "工程记数法",
                Mode::Eng(if self.ctx.prefs.eng { -1 } else { 0 }),
            );
            if x.abs() < d(10000000) {
                add("六十进制", Mode::Dms)
            }
        }
        self.menu("格式", items);
        Ok(())
    }
}
impl Calculator {
    pub(super) fn tools(&mut self) -> Result<()> {
        let mut items = self.app_tools()?;
        if self.pages.is_none() && self.grid.is_none() {
            items.push(Item::new("撤消", Command::Undo))
        }
        if self.mode == 0 && self.prompt.is_none() {
            items.push(Item::open(
                "化简",
                vec![
                    Item::new("自动", Command::Manual(false)),
                    Item::new("手动", Command::Manual(true)),
                ],
            ))
        }
        if matches!(self.mode, 0 | 7) || self.grid.as_ref().is_some_and(Grid::can_verify) {
            items.push(Item::new(
                if self.verify {
                    "运算验证关闭"
                } else {
                    "运算验证开启"
                },
                Command::ToggleVerify,
            ))
        }
        if self.pages.is_none() && self.grid.is_some() {
            items.push(Item::new("撤消", Command::Undo))
        }
        if matches!(self.mode, 0 | 7 | 8) && self.grid.is_none() && self.prompt.is_none() {
            let history = self
                .history
                .iter()
                .enumerate()
                .rev()
                .map(|(i, h)| {
                    Item::new(plain(&h.row), Command::History(i))
                        .detail(h.answer.show(&self.ctx.prefs, h.base).unwrap_or_default())
                })
                .collect();
            items.push(Item::open("计算历史", history));
            items.push(confirm("清空历史", Command::ClearHistory))
        }
        items.push(Item::new("重新进入应用", Command::Change(self.mode)));
        self.menu("工具", items);
        Ok(())
    }
    pub(super) fn pick(&mut self, i: usize) -> Result<()> {
        let Some(m) = self.menus.last_mut() else {
            return Ok(());
        };
        let Some(item) = m.items.get(i).cloned() else {
            return Ok(());
        };
        m.index = i;
        let title = m.title.clone();
        match item.cmd {
            Command::Open(entries) => {
                require(!entries.is_empty(), "暂无数据")?;
                self.menu(item.label, entries);
                return Ok(());
            }
            Command::Back => {
                self.menus.pop();
                return Ok(());
            }
            Command::Change(mode) => {
                self.change(mode);
                return Ok(());
            }
            Command::Insert(tag) => self.insert(&tag)?,
            Command::Ask(req) => return self.ask(req),
            Command::Assign(j) => {
                let value = if let Some(p) = &self.pages {
                    p.lines[p.index].value.as_ref().ok_or(MATH)?.z()?
                } else if self.grid.is_some() {
                    Z::from(self.current_cell().ok_or("无可用数据")?)
                } else if let Some(v) = self.selected_element() {
                    Z::from(v)
                } else if let Some(r) = &self.answer {
                    r.output.value.z()?
                } else if !self.ed.empty() {
                    self.context().calculate(&self.ed.root)?.z()?
                } else {
                    self.ctx.ans.z()?
                };
                self.ctx.set(VARS[j], value);
            }
            Command::Pref(key, value) => {
                self.set_pref(key, value);
                return Ok(());
            }
            Command::Reset(which) => {
                self.reset(which);
                return Ok(());
            }
            Command::Format(mode) => {
                if let Some(p) = self.pages.as_mut() {
                    let line = &mut p.lines[p.index];
                    line.text = Some(format::value(
                        line.value.as_ref().ok_or(MATH)?,
                        &self.ctx.prefs,
                        mode,
                    )?);
                } else if let Some(a) = &mut self.answer {
                    format::value(&a.output.value, &self.ctx.prefs, mode)?;
                    a.mode = mode;
                }
            }
            Command::Theme => self.ctx.prefs.dark = !self.ctx.prefs.dark,
            Command::About => self.report(
                "随身科学计算器",
                vec![
                    Line::text(concat!("Pocket CW · ", env!("CARGO_PKG_VERSION"))),
                    Line::text("独立离线计算器 · Rust + Slint"),
                    Line::text("未完成逐项实机对照"),
                    Line::text("github.com/Ann5t/Pocket-CW"),
                ],
            ),
            Command::Undo => {
                self.ed.undo();
                self.answer = None
            }
            Command::ToggleVerify => {
                self.verify = !self.verify;
                if self.mode == 4 {
                    self.refresh();
                }
                self.history.clear();
                self.clear()
            }
            Command::Manual(b) => self.manual = b,
            Command::History(i) => self.history_at(i),
            Command::ClearHistory => {
                self.history.clear();
                self.history_at = None
            }
            Command::Show(line) => self.report(title, vec![line]),
            Command::Work(action) => {
                self.menus.clear();
                return self.work(action);
            }
        }
        self.menus.clear();
        Ok(())
    }
}
