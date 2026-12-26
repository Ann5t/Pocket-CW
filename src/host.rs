//! One Slint platform per UI thread. Hosts forward touches, retain a snapshot
//! and copy RGBA pixels only when a frame is due. They never interpret maths.
use crate::Runtime;
use std::cell::RefCell;
thread_local! {static INSTANCE: RefCell<Option<Runtime>> = const{RefCell::new(None)};}
fn with<T: Default>(f: impl FnOnce(&mut Runtime) -> T) -> T {
    INSTANCE.with(|cell| cell.borrow_mut().as_mut().map(f).unwrap_or_default())
}
fn init(w: u32, h: u32, snapshot: &str, seed: u64) -> bool {
    if w == 0 || h == 0 || w as u64 * h as u64 > 16_000_000 {
        return false;
    }
    INSTANCE.with(|cell| {
        let mut current = cell.borrow_mut();
        if let Some(app) = current.as_mut() {
            app.resize(w, h);
            app.restore(snapshot, seed);
        } else {
            *current = Runtime::new(w, h, snapshot, seed).ok();
        }
        current.is_some()
    })
}
fn flags(app: &Runtime, changed: bool, pulse: bool) -> i32 {
    i32::from(changed)
        | (i32::from(app.active()) << 1)
        | (i32::from(pulse) << 2)
        | (i32::from(app.calc.ctx.prefs.dark) << 3)
}
fn event(kind: i32, x: f32, y: f32, now: u64) -> i32 {
    with(|app| {
        let revision = app.revision;
        let pulse = match kind {
            0..=3 => app.pointer(kind, x, y, now),
            4 => {
                app.tick(now);
                false
            }
            5 => {
                app.resize(x as u32, y as u32);
                false
            }
            _ => false,
        };
        flags(app, app.revision != revision, pulse)
    })
}
fn key(k: &str, now: u64) -> i32 {
    with(|app| {
        let pulse = app.key(k, now);
        flags(app, true, pulse)
    })
}
fn state(kind: i32) -> String {
    with(|app| {
        if kind == 1 {
            app.accessibility()
        } else {
            app.calc.save()
        }
    })
}
#[cfg(not(target_arch = "wasm32"))]
fn frame(dest: *mut u8, capacity: usize) -> bool {
    if dest.is_null() {
        return false;
    }
    with(|app| {
        let pixels = app.render();
        if pixels.len() != capacity {
            return false;
        }
        // The JNI direct buffer / N-API ArrayBuffer is exclusively borrowed by
        // the caller for this invocation and does not alias Slint's pixels.
        unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), dest, pixels.len()) };
        true
    })
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use jni::{
        JNIEnv,
        objects::{JByteBuffer, JClass, JString},
        sys::{jboolean, jfloat, jint, jlong, jstring},
    };
    #[unsafe(no_mangle)]
    extern "system" fn Java_io_github_ann5t_pocketcw_CalculatorActivity_nativeInit(
        mut env: JNIEnv,
        _: JClass,
        w: jint,
        h: jint,
        data: JString,
        seed: jlong,
    ) -> jboolean {
        let snapshot = env.get_string(&data).map(String::from).unwrap_or_default();
        init(w as u32, h as u32, &snapshot, seed as u64).into()
    }
    #[unsafe(no_mangle)]
    extern "system" fn Java_io_github_ann5t_pocketcw_CalculatorActivity_nativeEvent(
        _: JNIEnv,
        _: JClass,
        kind: jint,
        x: jfloat,
        y: jfloat,
        now: jlong,
    ) -> jint {
        event(kind, x, y, now as u64)
    }
    #[unsafe(no_mangle)]
    extern "system" fn Java_io_github_ann5t_pocketcw_CalculatorActivity_nativeKey(
        mut env: JNIEnv,
        _: JClass,
        k: JString,
        now: jlong,
    ) -> jint {
        let Ok(k) = env.get_string(&k) else { return 0 };
        key(&String::from(k), now as u64)
    }
    #[unsafe(no_mangle)]
    extern "system" fn Java_io_github_ann5t_pocketcw_CalculatorActivity_nativeState(
        env: JNIEnv,
        _: JClass,
        kind: jint,
    ) -> jstring {
        env.new_string(state(kind))
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }
    #[unsafe(no_mangle)]
    extern "system" fn Java_io_github_ann5t_pocketcw_CalculatorActivity_nativeDraw(
        env: JNIEnv,
        _: JClass,
        buffer: JByteBuffer,
    ) -> jboolean {
        match (
            env.get_direct_buffer_address(&buffer),
            env.get_direct_buffer_capacity(&buffer),
        ) {
            (Ok(p), Ok(n)) => frame(p, n).into(),
            _ => 0,
        }
    }
}

#[cfg(any(
    target_env = "ohos",
    all(feature = "bridge-test", not(target_arch = "wasm32"))
))]
mod harmony {
    use super::*;
    use std::ffi::{CStr, CString, c_char};
    fn string(p: *const c_char) -> String {
        if p.is_null() {
            return String::new();
        }
        // The native adapter keeps each UTF-8 input alive through the call.
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
    #[unsafe(no_mangle)]
    extern "C" fn pcw_init(w: u32, h: u32, data: *const c_char, seed: u64) -> bool {
        init(w, h, &string(data), seed)
    }
    #[unsafe(no_mangle)]
    extern "C" fn pcw_event(kind: i32, x: f32, y: f32, now: u64) -> i32 {
        event(kind, x, y, now)
    }
    #[unsafe(no_mangle)]
    extern "C" fn pcw_key(k: *const c_char, now: u64) -> i32 {
        key(&string(k), now)
    }
    #[unsafe(no_mangle)]
    extern "C" fn pcw_state(kind: i32) -> *mut c_char {
        CString::new(state(kind)).unwrap_or_default().into_raw()
    }
    #[unsafe(no_mangle)]
    extern "C" fn pcw_release(s: *mut c_char) {
        if !s.is_null() {
            // Only pointers returned by pcw_state may be passed here, once.
            unsafe { drop(CString::from_raw(s)) }
        }
    }
    #[unsafe(no_mangle)]
    extern "C" fn pcw_draw(p: *mut u8, n: usize) -> bool {
        frame(p, n)
    }
}

#[cfg(target_arch = "wasm32")]
mod offline {
    use super::*;
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    pub fn start(w: u32, h: u32, snapshot: &str, seed: f64) -> bool {
        init(w, h, snapshot, seed as u64)
    }
    #[wasm_bindgen]
    pub fn touch(kind: i32, x: f32, y: f32, now: f64) -> i32 {
        event(kind, x, y, now as u64)
    }
    #[wasm_bindgen]
    pub fn input(k: &str, now: f64) -> i32 {
        key(k, now as u64)
    }
    #[wasm_bindgen]
    pub fn snapshot(kind: i32) -> String {
        state(kind)
    }
    #[wasm_bindgen]
    pub fn render() -> Vec<u8> {
        with(|app| app.render().to_vec())
    }
}
