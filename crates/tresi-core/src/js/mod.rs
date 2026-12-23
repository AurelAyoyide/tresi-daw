//! Ce qui se comporte comme en JavaScript : l'arrondi de `Math.round`, les bornes, les espaces de `String.trim`.

mod num;
mod text;

pub use num::{clamp, or_one, round, round_i32};
pub use text::{is_ascii_digits, trim};
