//! Les accords : leurs qualités (le dictionnaire), et les accords construits sur un degré de gamme.

mod diatonic;
mod dictionary;
mod tensions;

pub use diatonic::{Chord, on_degree};
pub use dictionary::{Quality, dictionary, find};
