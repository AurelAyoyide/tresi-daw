//! Les fiches du moteur unique, une par style et par version.

pub mod memphis5;
pub mod trap9;

use crate::maker::sheet::Chances;

/// Les chances écrites par couples (pas, %), 0 ailleurs.
pub const fn steps(listed: &[(usize, u8)]) -> Chances {
    let mut out = [0; 32];
    let mut i = 0;
    while i < listed.len() {
        out[listed[i].0] = listed[i].1;
        i += 1;
    }
    out
}

/// Toutes les doubles croches à `odd` %, toutes les croches à 100 %.
pub const fn eighths(odd: u8) -> Chances {
    let mut out = [100; 32];
    let mut i = 1;
    while i < 32 {
        out[i] = odd;
        i += 2;
    }
    out
}
