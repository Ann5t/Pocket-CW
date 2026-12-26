use crate::{Bounds, Surface, layout::accessible, lcd};
use pocket_calc::app::Calculator;
use serde_json::json;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

struct Gesture {
    start: (f32, f32),
    held: Option<String>,
    next: u64,
    repeated: bool,
    dragged: bool,
}
#[cfg(not(target_arch = "wasm32"))]
struct Work {
    rx: mpsc::Receiver<Calculator>,
    cancel: Arc<AtomicBool>,
}
#[cfg(not(target_arch = "wasm32"))]
impl Drop for Work {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed)
    }
}
#[cfg(target_arch = "wasm32")]
struct Work {
    key: String,
    after: u64,
}

pub struct Runtime {
    pub surface: Surface,
    pub calc: Calculator,
    pending: Option<Work>,
    queued: std::collections::VecDeque<String>,
    gesture: Option<Gesture>,
    flash_until: u64,
    pub revision: u32,
}
impl Runtime {
    pub fn new(w: u32, h: u32, snapshot: &str, seed: u64) -> Result<Self, String> {
        let surface = Surface::new(w, h)?;
        let mut app = Self {
            surface,
            calc: Calculator::default(),
            pending: None,
            queued: Default::default(),
            gesture: None,
            flash_until: 0,
            revision: 0,
        };
        app.restore(snapshot, seed);
        Ok(app)
    }
    pub fn restore(&mut self, snapshot: &str, seed: u64) {
        self.pending = None;
        self.queued.clear();
        self.gesture = None;
        self.flash_until = 0;
        self.calc = Calculator::restore(snapshot);
        self.calc.ctx.seed ^= seed;
        self.surface.ui.set_flash_key("".into());
        self.update()
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if self.surface.size() != (w, h) {
            self.cancel_pointer();
            self.surface.resize(w, h);
            self.update()
        }
    }
    fn update(&mut self) {
        let c = &self.calc;
        self.surface.theme(c.ctx.prefs.dark, c.ctx.prefs.contrast);
        if self.surface.ui.get_english() != c.ctx.prefs.english {
            self.surface.set_labels(c.ctx.prefs.english);
        }
        self.surface.show(
            lcd::screen(
                c,
                &self.surface.layout.shell.display,
                self.pending.is_some(),
            ),
            c.shift,
        );
        self.revision = self.revision.wrapping_add(1)
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn active(&self) -> bool {
        self.busy()
            || self.flash_until > 0
            || self.gesture.as_ref().is_some_and(|g| g.held.is_some())
    }
    pub fn key(&mut self, k: &str, now: u64) -> bool {
        if self.pending.is_some() {
            if matches!(k, "AC" | "↶" | "ON" | "⌂") {
                self.pending = None;
                self.queued.clear();
                if matches!(k, "AC" | "↶") {
                    self.update();
                    return false;
                }
            } else {
                // A completed computation can wait one frame for its UI update.
                // Keep keypad taps in order, never replay stale LCD coordinates.
                if self.queued.len() < 32 && self.surface.layout.hit(k).is_some() {
                    self.queued.push_back(k.to_owned());
                }
                return false;
            }
        }
        let haptic = self.calc.ctx.prefs.haptic && !self.calc.off;
        if self.surface.layout.hit(k).is_some() {
            self.surface.ui.set_flash_key(k.into());
            self.flash_until = now.saturating_add(68);
        }
        if self.calc.heavy(k) {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let (tx, rx) = mpsc::sync_channel(1);
                let mut job = self.calc.clone();
                let key = k.to_owned();
                let cancel = Arc::new(AtomicBool::new(false));
                let stop = cancel.clone();
                let worker = std::thread::Builder::new()
                    .name("calculation".into())
                    .stack_size(4 * 1024 * 1024)
                    .spawn(move || {
                        pocket_calc::engine::cancellable(stop, || job.press(&key));
                        let _ = tx.send(job);
                    });
                if worker.is_ok() {
                    self.pending = Some(Work { rx, cancel })
                } else {
                    self.calc.error = Some("无法开始计算")
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                self.pending = Some(Work {
                    key: k.into(),
                    after: now + 40,
                })
            }
        } else {
            self.calc.press(k)
        }
        self.update();
        haptic
    }
    fn cancel_pointer(&mut self) {
        if self.gesture.take().is_some() {
            self.surface.pointer(2, -1., -1.);
            self.surface.pointer(1, -1., -1.);
            self.surface.pointer(3, 0., 0.);
        }
    }
    pub fn pointer(&mut self, kind: i32, x: f32, y: f32, now: u64) -> bool {
        if !x.is_finite() || !y.is_finite() {
            self.cancel_pointer();
            return false;
        }
        if kind == 0 {
            self.cancel_pointer();
            let held = self
                .surface
                .layout
                .key_at(x, y)
                .filter(|&k| matches!(k, "⌫" | "◀" | "▶" | "▲" | "▼"))
                .map(str::to_owned);
            self.gesture = Some(Gesture {
                start: (x, y),
                held,
                next: now.saturating_add(450),
                repeated: false,
                dragged: false,
            });
            self.surface.pointer(kind, x, y);
            return false;
        }
        let Some(g) = self.gesture.as_mut() else {
            return false;
        };
        let (x0, y0) = g.start;
        let scale = self.surface.layout.shell.scale;
        if (x - x0).hypot(y - y0) > 28. * scale {
            g.dragged = true;
            g.held = None
        }
        if kind == 2 {
            if g.dragged {
                self.surface.pointer(kind, -1., -1.);
            } else {
                self.surface.pointer(kind, x, y);
            }
            return false;
        }
        if kind != 1 || g.dragged || g.repeated {
            let scroll =
                kind == 1 && g.dragged && self.surface.layout.shell.display.contains(x0, y0);
            self.cancel_pointer();
            if scroll {
                let (dx, dy) = (x - x0, y - y0);
                let k = if dx.abs() > dy.abs() {
                    if dx < 0. { "▶" } else { "◀" }
                } else if dy < 0. {
                    "︾"
                } else {
                    "︽"
                };
                return self.key(k, now);
            }
            return false;
        }
        self.gesture = None;
        // Slight drift should still select the original button.
        let messages = self.surface.pointer(1, x0, y0);
        self.surface.pointer(3, x0, y0);
        let mut pulse = false;
        for k in messages {
            pulse |= self.key(&k, now)
        }
        pulse
    }
    pub fn tick(&mut self, now: u64) {
        if self.flash_until > 0 && now >= self.flash_until {
            self.flash_until = 0;
            self.surface.ui.set_flash_key("".into())
        }
        if let Some(g) = self.gesture.as_mut()
            && now >= g.next
            && let Some(k) = g.held.clone()
        {
            g.repeated = true;
            g.next = now.saturating_add(105);
            self.key(&k, now);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(job) = &self.pending {
            match job.rx.try_recv() {
                Ok(calc) => {
                    self.pending = None;
                    self.calc = calc;
                    self.update()
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.calc.error = Some("计算已中断");
                    self.update()
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        if self.pending.as_ref().is_some_and(|job| now >= job.after) {
            let k = self.pending.take().unwrap().key;
            self.calc.press(&k);
            self.update()
        }
        while self.pending.is_none()
            && let Some(key) = self.queued.pop_front()
        {
            if self.calc.error.is_some() {
                self.queued.clear();
                break;
            }
            self.key(&key, now);
        }
    }
    pub fn render(&mut self) -> &[u8] {
        self.surface.render()
    }
    fn display(&self, s: &str) -> String {
        crate::language::display(s, self.calc.ctx.prefs.english)
    }
    pub fn summary(&self) -> String {
        self.display(&self.raw_summary())
    }
    fn raw_summary(&self) -> String {
        let c = &self.calc;
        if c.off {
            return "关机".to_owned();
        }
        if self.busy() {
            return "计算中".to_owned();
        }
        if let Some(e) = c.error {
            return e.into();
        }
        let mut parts = vec![c.title()];
        if let Some(m) = c.menus.last() {
            if let Some(i) = m.items.get(m.index) {
                parts.push(i.label.clone());
                parts.push(i.detail.clone())
            }
        } else if let Some(p) = &c.pages {
            parts.push(p.lines[p.index].label.clone());
            parts.push(c.output());
            if p.title == "求解方程"
                && let Some(line) = p.lines.get(1)
            {
                parts.extend([line.label.clone(), line.show(&c.ctx.prefs, true)]);
            }
        } else if let Some(g) = &c.grid
            && c.prompt.is_none()
        {
            parts.push(c.grid_hint());
            if g.editing {
                parts.push(c.ed.text())
            } else {
                let value = c.cell_text(g.r, g.c);
                if !value.is_empty() {
                    let selected = format!("{} = {value}", c.cell_name(g.r, g.c));
                    if let Some(hint) = parts.last_mut()
                        && hint.contains(&selected)
                    {
                        *hint = hint.replace(&selected, "").trim().to_owned();
                    }
                    parts.push(selected);
                }
            }
        } else {
            if c.selected_element().is_some() {
                parts.push(c.grid_hint());
            }
            parts.push(c.ed.text());
            parts.push(c.output())
        }
        parts.join(" ").trim().to_owned()
    }
    pub fn accessibility(&self) -> String {
        let l = &self.surface.layout;
        let node = |k: &str, label: &str, b: &Bounds| json!([k, label, b.x, b.y, b.w, b.h]);
        let mut keys = l
            .keys
            .iter()
            .map(|k| {
                let label = if self.calc.shift && !k.legend.is_empty() && !k.navigation {
                    k.legend.as_str()
                } else {
                    accessible(&k.key)
                };
                node(&k.key, &self.display(label), &k.area)
            })
            .collect::<Vec<_>>();
        keys.push(node(
            "skin",
            &self.display("切换黑白机身"),
            &l.theme_button(),
        ));
        keys.push(node("", &self.summary(), &l.shell.display));
        let back = self.busy()
            || self.calc.error.is_some()
            || self.calc.answer.is_some()
            || !self.calc.menus.is_empty()
            || self.calc.grid.is_some()
            || self.calc.pages.is_some()
            || self.calc.prompt.is_some()
            || !self.calc.ed.path.is_empty();
        json!({
            "keys":keys, "dark":self.calc.ctx.prefs.dark, "shift":self.calc.shift,
            "back":back, "busy":self.busy(), "title":self.display(&self.calc.title()),
            "text":self.summary(), "version":env!("CARGO_PKG_VERSION")
        })
        .to_string()
    }
}
