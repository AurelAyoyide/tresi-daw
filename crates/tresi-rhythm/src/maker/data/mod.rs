//! Les fiches du moteur unique, une par style et par version.

pub mod memphis5;
pub mod trap9;
mod trap9_drums;

use crate::maker::sheet::{Band, Chances, Family, Forces, Proof, Sound};
use crate::note::TrackKey;

/// Les chances écrites par couples (pas, %), 0 ailleurs.
#[must_use]
pub const fn steps(listed: &[(usize, u8)]) -> Chances {
    let mut out = [0; 32];
    let mut i = 0;
    while i < listed.len() {
        out[listed[i].0] = listed[i].1;
        i += 1;
    }
    out
}

/// Une grille lue : toutes ses places sont sûres.
const fn sure(places: &[usize]) -> Chances {
    let mut out: Chances = [0; 32];
    let mut i = 0;
    while i < places.len() {
        out[places[i]] = 100;
        i += 1;
    }
    out
}

/// Toutes les doubles croches à `odd` %, toutes les croches à 100 %.
#[must_use]
pub const fn eighths(odd: u8) -> Chances {
    let mut out = [100; 32];
    let mut i = 1;
    while i < 32 {
        out[i] = odd;
        i += 2;
    }
    out
}

/// Une grosse caisse de même poids que les autres, avec la première ligne de basse.
const fn family(kick: Chances) -> Family {
    Family {
        weight: 1.0,
        kick,
        line: 0,
    }
}

/// Un son et sa preuve.
const fn sound(key: TrackKey, proof: Proof) -> Sound {
    Sound { key, proof }
}

/// La densité d'une piste, en coups par mesure.
const fn band(key: TrackKey, least: f64, most: f64) -> Band {
    Band {
        key,
        hits: (least, most),
    }
}

/// Les forces d'une piste : sur les appuis, les croches, les doubles croches.
const fn forces(key: TrackKey, levels: [(i32, i32); 3]) -> Forces {
    Forces { key, levels }
}
