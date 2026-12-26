use crate::{CalculatorWindow, Part, layout::Layout};
use slint::{
    Color, ComponentHandle, LogicalPosition, PhysicalSize, VecModel,
    platform::{
        self, Platform, PointerEventButton, WindowAdapter, WindowEvent,
        software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType},
    },
};
use std::{cell::RefCell, rc::Rc};

struct Host(Rc<MinimalSoftwareWindow>);
impl Platform for Host {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}
pub struct Surface {
    pub ui: CalculatorWindow,
    pub layout: Layout,
    window: Rc<MinimalSoftwareWindow>,
    width: u32,
    height: u32,
    pixels: Vec<PremultipliedRgbaColor>,
    queue: Rc<RefCell<Vec<String>>>,
}
impl Surface {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        platform::set_platform(Box::new(Host(window.clone()))).map_err(|e| e.to_string())?;
        let ui = CalculatorWindow::new().map_err(|e| e.to_string())?;
        let queue = Rc::new(RefCell::new(vec![]));
        let keys = queue.clone();
        ui.on_key(move |k| keys.borrow_mut().push(k.to_string()));
        ui.show().map_err(|e| e.to_string())?;
        let mut s = Self {
            ui,
            window,
            pixels: vec![],
            width: 0,
            height: 0,
            layout: Layout::new(width, height),
            queue,
        };
        s.resize(width, height);
        s.theme(false, 2);
        Ok(s)
    }
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == self.width && height == self.height {
            return;
        }
        if width == 0 || height == 0 || width as u64 * height as u64 > 16_000_000 {
            return;
        }
        self.layout = Layout::new(width, height);
        self.width = width;
        self.height = height;
        self.pixels = vec![PremultipliedRgbaColor::default(); width as usize * height as usize];
        self.window.set_size(PhysicalSize::new(width, height));
        self.ui.set_shell(self.layout.shell.clone());
        self.set_labels(self.ui.get_english());
        self.ui.window().request_redraw();
    }
    pub fn set_labels(&self, english: bool) {
        let mut keys = self.layout.keys.clone();
        if english {
            for k in &mut keys {
                let s = match k.legend.as_str() {
                    "主屏幕" => "HOME".to_owned(),
                    "带分数" => "Mixed".to_owned(),
                    "插入" => "INS".to_owned(),
                    "变量" => "VAR".to_owned(),
                    "函数" => "f/g".to_owned(),
                    _ => crate::language::display(k.legend.as_str(), true),
                };
                if s.len() > 5 {
                    k.label_size *= 0.82;
                }
                k.legend = s.into();
                if matches!(k.key.as_str(), "格式" | "变") {
                    k.face = crate::language::display(k.key.as_str(), true)
                        .to_uppercase()
                        .into();
                    k.font = k.diameter * if k.key == "格式" { 0.18 } else { 0.31 };
                }
            }
        }
        self.ui.set_english(english);
        self.ui.set_keys(Rc::new(VecModel::from(keys)).into());
    }
    pub fn theme(&self, dark: bool, contrast: u8) {
        self.ui.set_dark(dark);
        let level = contrast.min(4);
        let t = if dark { 176 } else { 209 };
        self.ui.set_glass(Color::from_rgb_u8(t, t + 12, t + 4));
        let v = 48 - level * 12;
        self.ui.set_lcd_ink(Color::from_rgb_u8(v, v + 18, v + 11));
    }
    pub fn show(&self, parts: Vec<Part>, shift: bool) {
        self.ui.set_parts(Rc::new(VecModel::from(parts)).into());
        self.ui.set_shift(shift);
    }
    pub fn pointer(&self, kind: i32, x: f32, y: f32) -> Vec<String> {
        let position = LogicalPosition::new(x, y);
        let button = PointerEventButton::Left;
        let event = match kind {
            0 => WindowEvent::PointerPressed { position, button },
            1 => WindowEvent::PointerReleased { position, button },
            2 => WindowEvent::PointerMoved { position },
            _ => WindowEvent::PointerExited,
        };
        self.ui.window().dispatch_event(event);
        self.queue.take()
    }
    pub fn render(&mut self) -> &[u8] {
        platform::update_timers_and_animations();
        let stride = self.width as usize;
        self.window.draw_if_needed(|r| {
            r.render(&mut self.pixels, stride);
        });
        bytemuck::cast_slice(&self.pixels)
    }
}
