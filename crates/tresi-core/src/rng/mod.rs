//! Hasard reproductible : même graine, même suite de nombres, sur toute machine.

mod fmix;
mod seed;
mod sfc32;

pub use seed::{SEED_MAX, Seed, mix_seed};
pub use sfc32::Rng;
