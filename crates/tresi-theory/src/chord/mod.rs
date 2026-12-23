//! Les accords : leurs qualités (le dictionnaire), les sortes courantes, et les accords construits sur un degré de gamme.

mod diatonic;
mod dictionary;
mod kind;
mod tensions;

pub use diatonic::{Chord, on_degree};
pub use dictionary::{Quality, dictionary, find};
pub use kind::ChordKind;
