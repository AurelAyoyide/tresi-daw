//! Ce que partagent les moteurs : la grille de cellules, les vélocités tirées, le flux de hasard d'une piste.

use tresi_core::convert::{count, narrow, tick};
use tresi_core::num::round_half_up_i32 as round_i32;
use tresi_core::rng::{Rng, mix_seed};
use tresi_core::time::{PPQ, STEP_TICKS};

use crate::note::{Extras, Note, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::ticks::LOOP_STEPS;

/// Pas d'une cellule de deux mesures.
pub const CELL: i32 = 32;
/// Cellules d'une boucle de 8 mesures.
pub const CELLS: i32 = 4;
/// Ordre des cellules : A, B, A, B' (B' porte le remplissage de fin de boucle).
pub const CELL_ORDER: [usize; 4] = [0, 1, 0, 2];
/// Mesures d'une boucle.
pub const BARS: i32 = 8;
/// Pas du clap (le 3 de la mesure).
pub const CLAP: i32 = 8;

/// Le flux de hasard d'une piste : la graine de la boucle dérivée par le sel de la piste.
pub fn stream(settings: &Settings, salt: u32) -> Rng {
    Rng::new(mix_seed(settings.seed, salt))
}

/// Une vélocité tirée entre `lo` et `hi` (`vel(rng, lo, hi)`).
pub fn vel(rng: &mut Rng, lo: i32, hi: i32) -> i32 {
    round_i32(f64::from(lo) + rng.next_f64() * f64::from(hi - lo))
}

/// Un indice tiré dans une liste de `len` éléments (partie entière de `tirage × len`).
pub fn index(rng: &mut Rng, len: usize) -> usize {
    count((rng.next_f64() * f64::from(narrow::<u32, _>(len))).floor())
}

/// `rng() < p`.
pub fn chance(rng: &mut Rng, p: f64) -> bool {
    rng.next_f64() < p
}

/// Une liste triée en ordre croissant (`[...set].sort((a, b) => a - b)`).
pub fn sorted(values: &[i32]) -> Vec<i32> {
    let mut out = values.to_vec();
    out.sort_unstable();
    out
}

/// La boucle finale d'un style.
pub fn rhythm(style: Style, settings: &Settings, extras: Extras, tracks: Vec<(TrackKey, Vec<Note>)>) -> Rhythm {
    Rhythm {
        style,
        engine_version: settings.version,
        seed: settings.seed.get(),
        tempo: settings.tempo,
        energy: settings.energy,
        key: settings.key,
        bars: narrow(BARS),
        ppq: PPQ,
        loop_ticks: tick(LOOP_STEPS) * STEP_TICKS,
        extras,
        tracks,
    }
}
