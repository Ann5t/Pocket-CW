//! The host supplies a pixel buffer and pointer events. Slint owns the UI,
//! hit testing and drawing on both platforms.
slint::include_modules!();
pub mod layout;
pub mod surface;
pub use surface::Surface;
mod formula;
mod language;
pub mod lcd;
mod runtime;
pub use runtime::Runtime;
#[cfg(any(
    feature = "bridge-test",
    target_env = "ohos",
    target_os = "android",
    target_arch = "wasm32"
))]
mod host;
