use super::*;
fn confirm(label: &str, t: Task) -> Item {
    Item::open(
        label,
        vec![Item::new("否", Command::Back), Item::work("是", t)],
    )
}
fn edit() -> Item {
    Item::open(
        "编辑",
        vec![
            Item::work("插入行", Task::Insert),
            confirm("全部删除", Task::Clear),
        ],
    )
}
fn tags(title: &str, labels: &[&str]) -> Item {
    Item::open(title, labels.iter().map(|s| Item::insert(*s, s)).collect())
}
impl Calculator {
    pub(crate) fn special_catalog(&self) -> Vec<Item> {
        if let Some(g) = &self.grid
            && g.kind == Sheet
        {
            let mut items = ["Min(", "Max(", "Mean(", "Sum(", ":", "$", "="]
                .iter()
                .map(|s| Item::insert(*s, s))
                .collect::<Vec<_>>();
            if g.editing && self.prompt.is_none() {
                items.push(Item::work("数据抓取", Task::SheetGrab))
            }
            return vec![Item::open("数据表格", items)];
        }
        if self.mode != 1 || self.data.locals.is_empty() {
            return vec![];
        }
        let names = self
            .data
            .locals
            .iter()
            .map(|(s, _)| s.as_str())
            .collect::<Vec<_>>();
        let group = |label: &str, prefixes: &[&str]| {
            tags(
                label,
                &names
                    .iter()
                    .copied()
                    .filter(|k| prefixes.iter().any(|p| k.starts_with(p)))
                    .collect::<Vec<_>>(),
            )
        };
        let mut items = vec![
            group("求和", &["Σ"]),
            group("均值/方差/标准差/…", &["x̄", "ȳ", "σ", "s", "n"]),
            group("最小值/最大值/四分位数", &["min", "max", "Q", "Med"]),
        ];
        if let Some(f) = self.data.fit {
            let mut keys = names
                .iter()
                .copied()
                .filter(|k| matches!(*k, "a" | "b" | "c" | "r"))
                .collect::<Vec<_>>();
            if f.kind == 1 {
                keys.extend(["ŷ", "x̂₁", "x̂₂"])
            } else {
                keys.extend(["ŷ", "x̂"])
            }
            items.push(tags("回归", &keys))
        } else {
            items.push(tags("正态分布", &["P(", "Q(", "R(", "→t"]))
        }
        vec![Item::open("统计", items)]
    }
    fn array_tools(&self) -> Vec<Item> {
        let mut out = vec![];
        let mut definitions = vec![];
        let mut editing = vec![];
        let mut assignment = vec![];
        let h = if self.mode == 9 { 2 } else { 1 };
        for i in 0..4 {
            let name = self.array_name(i);
            let size = Task::ArraySize(i, h, 2);
            let edit = Task::ArrayEdit(i, false, h, 2);
            let shape = if let Some(Value::M(m)) = self.ctx.vars.get(&name) {
                editing.push(Item::work(&name, edit.clone()));
                if m.vector {
                    format!("{}维", m.rows[0].len())
                } else {
                    format!("{}×{}", m.rows.len(), m.rows[0].len())
                }
            } else {
                String::new()
            };
            definitions.push(Item::work(&name, size.clone()).detail(&shape));
            assignment.push(Item::work(&name, Task::ArrayAssign(i)));
            if shape.is_empty() {
                out.push(Item::work(&name, size))
            } else {
                out.push(
                    Item::open(
                        &name,
                        vec![
                            Item::work("编辑", edit),
                            Item::work("重新定义", size),
                            Item::insert("调用", &name),
                        ],
                    )
                    .detail(shape),
                )
            }
        }
        if self
            .answer
            .as_ref()
            .is_some_and(|a| matches!(a.output.value, Value::M(_)))
        {
            out = vec![Item::open("赋值", assignment)];
        }
        out.push(Item::open(format!("定义{}", APPS[self.mode]), definitions));
        out.push(Item::open(format!("编辑{}", APPS[self.mode]), editing));
        out
    }
    pub(crate) fn app_tools(&self) -> Result<Vec<Item>> {
        if self.prompt.is_some() || self.pages.is_some() {
            return Ok(vec![]);
        }
        let Some(g) = self.grid.as_ref() else {
            return Ok(match self.mode {
                9 | 10 => self.array_tools(),
                1 if self.data.free_input() => {
                    let mut list = vec![Item::work("返回统计编辑器", Task::ReturnStats)];
                    if let Some(f) = self.data.fit {
                        list.extend([
                            Item::work("双变量结果", Task::Summary),
                            Item::work("回归计算结果", Task::Regression(f.kind)),
                            Item::open(
                                "选择回归类型",
                                stats::MODELS
                                    .iter()
                                    .enumerate()
                                    .map(|(i, &s)| {
                                        Item::work(s, Task::StatsCalc(Some(i)))
                                            .detail(if i == f.kind { "✓" } else { "" })
                                    })
                                    .collect(),
                            ),
                        ]);
                    } else {
                        list.push(Item::work("单变量结果", Task::Summary));
                    }
                    list
                }
                _ => vec![],
            });
        };
        let items = match g.kind {
            Stats(_, freq) => {
                let mut items = vec![
                    edit(),
                    Item::open(
                        "频数",
                        ["开", "关"]
                            .iter()
                            .enumerate()
                            .map(|(i, &s)| {
                                let value = i == 0;
                                let action = Task::SetFreq(value);
                                if value != freq && !g.rows.is_empty() {
                                    Item::open(
                                        s,
                                        vec![
                                            Item::new("否", Command::Back),
                                            Item::work("是，清空数据", action),
                                        ],
                                    )
                                } else {
                                    Item::work(s, action).detail(if value == freq {
                                        "✓"
                                    } else {
                                        ""
                                    })
                                }
                            })
                            .collect(),
                    ),
                ];
                for (i, s) in ["升序排序", "降序排序"].into_iter().enumerate() {
                    items.push(Item::open(
                        s,
                        g.cols
                            .iter()
                            .enumerate()
                            .map(|(j, t)| Item::work(t, Task::Sort(j, i == 1)))
                            .collect(),
                    ))
                }
                items.push(Item::work("计算结果", Task::StatsResults));
                items
            }
            DistList(_) => vec![edit()],
            Sheet => vec![
                Item::work("编辑单元格", Task::SheetEdit),
                Item::new("公式填充", Command::Ask(Request::Formula)),
                Item::new("数值填充", Command::Ask(Request::ValueRange)),
                Item::work("复制 & 粘贴", Task::SheetClip(false)),
                Item::work("剪切 & 粘贴", Task::SheetClip(true)),
                Item::work("重新计算", Task::Refresh),
                Item::open(
                    "自动计算",
                    [true, false]
                        .into_iter()
                        .map(|enabled| {
                            Item::work(if enabled { "开" } else { "关" }, Task::AutoSheet(enabled))
                                .detail(if enabled == self.data.sheet.automatic() {
                                    "✓"
                                } else {
                                    ""
                                })
                        })
                        .collect(),
                ),
                Item::open(
                    "显示单元格",
                    vec![
                        Item::work("公式", Task::ShowCell(false)),
                        Item::work("数值", Task::ShowCell(true)),
                    ],
                ),
                Item::work("剩余字节", Task::Bytes),
                confirm("全部删除", Task::Clear),
                Item::new("前往单元格", Command::Ask(Request::Jump)),
            ],
            Table => {
                vec![
                    Item::work("表格范围", Task::Grid(Range)),
                    Item::open(
                        "定义f(x)/g(x)",
                        vec![
                            Item::new("定义f(x)", Command::Ask(Request::Define(0))),
                            Item::new("定义g(x)", Command::Ask(Request::Define(1))),
                        ],
                    ),
                    Item::open(
                        "表格类型",
                        ["f(x),g(x)", "f(x)", "g(x)"]
                            .iter()
                            .enumerate()
                            .map(|(i, &t)| {
                                Item::work(t, Task::SetTable(i))
                                    .detail(if i == self.data.table_kind { "✓" } else { "" })
                            })
                            .collect(),
                    ),
                    if self.verify {
                        Item::open(
                            "编辑",
                            vec![
                                Item::work("插入行", Task::Insert),
                                confirm("全部删除", Task::Clear),
                                Item::work("删除f/g列", Task::ClearFunctions),
                            ],
                        )
                    } else {
                        edit()
                    },
                    Item::work("重新计算", Task::Refresh),
                ]
            }
            Poly(_) => vec![Item::open(
                "复数根",
                vec![
                    Item::work("开", Task::ComplexRoots(true)),
                    Item::work("关", Task::ComplexRoots(false)),
                ],
            )],
            Array => vec![
                Item::open(
                    "赋值",
                    (0..4)
                        .map(|i| Item::work(self.array_name(i), Task::ArrayAssign(i)))
                        .collect(),
                ),
                Item::work("完成编辑", Task::Finish),
                confirm("全部清零", Task::Clear),
            ],
            _ => vec![],
        };
        Ok(items)
    }
}
