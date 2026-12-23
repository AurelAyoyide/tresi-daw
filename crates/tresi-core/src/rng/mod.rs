//! Hasard reproductible : même graine, même suite de nombres, en Rust comme en JavaScript (`src/utils/prng.js`).

mod fmix;
mod seed;
mod sfc32;

pub use seed::{SEED_MAX, Seed, mix_seed};
pub use sfc32::Rng;
