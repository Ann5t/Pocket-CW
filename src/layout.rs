use crate::{Bounds, KeyCap, Shell};

use pocket_calc::app::KEYS as ROWS;
const LEGENDS: [&str; 9] = [
    "开机 主屏幕 _ _ _ _",
    "设置 返回 _ _ _ _",
    "SHIFT 变量 函数 _ 目录 工具",
    "°′″ 带分数 ⁿ√ x⁻¹ log ln",
    "e sin⁻¹ cos⁻¹ tan⁻¹ = ,",
    "π ∠ i 插入 关机",
    "A B C ∫ d/dx",
    "D E F nPr nCr",
    "x y z Ans ≈",
];
fn icon(key: &str) -> &'static str {
    match key {
        "◀" => "M15 5L8 12L15 19",
        "▶" => "M9 5L16 12L9 19",
        "▲" => "M5 15L12 8L19 15",
        "▼" => "M5 9L12 16L19 9",
        "︽" => "M5 12L12 5L19 12M5 19L12 12L19 19",
        "︾" => "M5 5L12 12L19 5M5 12L12 19L19 12",
        "⌂" => "M3 11L12 4L21 11M6 9V20H18V9",
        "↶" => "M9 5L3 11L9 17M4 11H14Q20 11 20 17V19",
        "⌫" => "M2 12L8 5H22V19H8ZM11 9L17 15M11 15L17 9",
        "▤" => "M3 5L12 8L21 5V18L12 21L3 18ZM12 8V21",
        "☷" => "M3 6H6M10 6H21M3 12H14M18 12H21M3 18H7M11 18H21M8 4V8M16 10V14M9 16V20",
        "⇧" => "M4 12L12 3L20 12H15V21H9V12Z",
        "▤₋" => "M8 2H16V8H8ZM4 12H20M8 16H16V22H8Z",
        "√" => "M2 14H5L9 21L13 3H22",
        "•••" => "M5 12h.1M12 12h.1M19 12h.1",
        _ => "",
    }
}
fn face(key: &str) -> &str {
    match key {
        "f(x)" => "𝑓(𝑥)",
        "□ⁿ" => "□ⁿ",
        _ => key,
    }
}
pub fn accessible(key: &str) -> &str {
    match key {
        "⌂" => "主屏幕",
        "☷" => "设置",
        "↶" => "返回",
        "▤" => "目录",
        "•••" => "工具",
        "⇧" => "SHIFT",
        "变" => "变量",
        "f(x)" => "函数",
        "◀" => "左",
        "▶" => "右",
        "▲" => "上",
        "▼" => "下",
        "︽" => "向上翻页",
        "︾" => "向下翻页",
        "⌫" => "删除",
        "▤₋" => "分数",
        "√" => "平方根",
        "□ⁿ" => "乘方",
        "□²" => "平方",
        "×10ⁿ" => "科学记数",
        "𝑥" => "x",
        "logₐ" => "对数",
        "(−)" => "负号",
        "AC" => "清除",
        "EXE" => "执行",
        "ON" => "开机",
        "skin" => "黑白机身",
        _ => key,
    }
}
impl Bounds {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }
}
pub struct Layout {
    pub shell: Shell,
    pub keys: Vec<KeyCap>,
}
impl Layout {
    pub fn new(width: u32, height: u32) -> Self {
        let (w, h) = (width as f32, height as f32);
        let wide = w >= h * 1.14;
        let scale = if wide {
            (w / 785.).min(h / 390.)
        } else {
            (w / 390.).min(h / 718.)
        };
        let pad = scale * 13.;
        let total = if wide {
            w.min(h * 2.45)
        } else {
            w.min(h * 0.72)
        };
        let x = (w - total) / 2.;
        let left = if wide { total * 0.46 } else { total };
        let head_h = if wide {
            (h * 0.118).min(58. * scale)
        } else {
            (h * 0.075).min(63. * scale)
        };
        let trim = if !wide && h >= w * 1.77 {
            14. * scale
        } else {
            0.
        };
        let header = Bounds::new(
            x + 2.1 * pad,
            scale * 2.,
            left - pad * 4.2,
            head_h - scale * 4.,
        );
        let bezel_h = if wide {
            h * 0.44
        } else {
            (h * 0.257).max(h - 622. * scale).min(h * 0.36)
        };
        let display = Bounds::new(
            x + pad * 1.65,
            head_h + scale * 7.,
            left - pad * 3.3,
            bezel_h - 14. * scale - trim,
        );
        let nav_top = head_h + bezel_h + 5. * scale;
        let footer = scale * 11.;
        let nav_h = if wide {
            h - nav_top - footer
        } else {
            (h - nav_top - footer) * 0.305
        };
        let nav = Bounds::new(x + pad, nav_top, left - 2. * pad, nav_h);
        let bottom = if wide {
            Bounds::new(
                x + left + scale * 4.,
                footer,
                total - left - pad - 4. * scale,
                h - footer * 2.,
            )
        } else {
            Bounds::new(nav.x, nav.y + nav.h, nav.w, h - nav.y - nav.h - footer)
        };
        let nw = nav.w / 6.;
        let nh = nav.h / 3.;
        let rocker_size = (nh * 0.855).min(nw * 0.88);
        let cross = Bounds::new(
            nav.x + nw * 2.5 - rocker_size / 2.,
            nav.y + nh / 2. - rocker_size / 2.,
            nw * 2. + rocker_size,
            nh * 2. + rocker_size,
        );
        let mut keys = Vec::with_capacity(48);
        let sy = bottom.h / 6.76;
        for (i, (row, legend)) in ROWS.iter().zip(LEGENDS).enumerate() {
            let (start, top, cw, ch) = match i {
                0..=2 => (nav.x, nav.y + i as f32 * nh, nw, nh),
                3..=4 => (bottom.x, bottom.y + (i - 3) as f32 * sy, bottom.w / 6., sy),
                _ => (
                    bottom.x,
                    bottom.y + (2. + (i - 5) as f32 * 1.19) * sy,
                    bottom.w / 5.,
                    sy * 1.19,
                ),
            };
            for (col, (key, caption)) in row.split(' ').zip(legend.split(' ')).enumerate() {
                if key == "_" {
                    continue;
                }
                let area = Bounds::new(start + cw * col as f32, top, cw, ch);
                let rocker = matches!(key, "OK" | "▲" | "▼" | "◀" | "▶");
                let label_size = if caption == "_" {
                    0.
                } else {
                    (ch * 0.262).min(14.3 * scale).min(cw * 0.238)
                };
                let diameter = if rocker {
                    rocker_size
                } else if caption == "_" {
                    rocker_size * 0.86
                } else {
                    (ch - label_size - 3.8 * scale).min(cw * if i < 3 { 0.70 } else { 0.79 })
                };
                let ratio = match key {
                    "格式" | "EXE" | "AC" => 0.386,
                    "×10ⁿ" => 0.355,
                    "logₐ" => 0.387,
                    "𝑥" => 0.644,
                    "OK" => 0.418,
                    "f(x)" => 0.427,
                    "□ⁿ" | "□²" => 0.49,
                    "(" | ")" => 0.53,
                    "(−)" => 0.437,
                    _ if i >= 5 => 0.584,
                    _ => 0.433,
                };
                keys.push(KeyCap {
                    area,
                    key: key.into(),
                    face: face(key).into(),
                    legend: if caption == "_" { "" } else { caption }.into(),
                    diameter,
                    font: diameter * ratio,
                    label_size,
                    icon: icon(key).into(),
                    navigation: i < 3,
                    raised: i >= 5,
                });
            }
        }
        let shell = Shell {
            header,
            display,
            cross,
            rocker_size,
            scale,
            trim,
        };
        Self { shell, keys }
    }
    pub fn theme_button(&self) -> Bounds {
        let h = &self.shell.header;
        Bounds::new(h.x + h.w / 2., h.y, h.w / 2., h.h)
    }
    pub fn key_at(&self, x: f32, y: f32) -> Option<&str> {
        if self.theme_button().contains(x, y) {
            return Some("skin");
        }
        self.keys
            .iter()
            .find(|k| k.area.contains(x, y))
            .map(|k| k.key.as_str())
    }
    pub fn hit(&self, key: &str) -> Option<Bounds> {
        if key == "skin" {
            return Some(self.theme_button());
        }
        self.keys
            .iter()
            .find(|k| k.key.as_str() == key)
            .map(|k| k.area.clone())
    }
}
