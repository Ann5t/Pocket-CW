pub mod app;
pub mod calculus;
pub mod catalog;
pub mod distribution;
pub mod editor;
pub mod engine;
pub mod equations;
pub mod format;
pub mod linear;
pub mod math;
pub mod parser;
pub mod sheet;
pub mod stats;
pub type Result<T> = std::result::Result<T, &'static str>;
pub const MATH: &str = "数学错误";
pub const SYNTAX: &str = "语法错误";
pub const DIM: &str = "维数错误";
pub use math::{Angle, Array, Value, Z, d, int, limit};
pub use num_bigfloat::{BigFloat as D, E, ONE, PI, ZERO};
pub fn require(condition: bool, msg: &'static str) -> Result<()> {
    if condition { Ok(()) } else { Err(msg) }
}
