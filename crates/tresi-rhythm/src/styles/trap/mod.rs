//! Trap d'Atlanta (moteurs 1 à 4). Un code `trap-1-…`, `trap-2-…` ou `trap-3-…` rejoue la boucle de sa version ;
//! `trap-4-…` est la version 3 avec la perc sur les croches. Voir `docs/RYTHMIQUE-TRAP.md` et
//! `src/rhythm/trap-rhythm.js`.

mod rolls;
mod shared;
mod split;
mod v1;
mod v2;
mod v3;
mod weights;

use crate::note::Rhythm;
use crate::settings::Settings;

/// Une boucle de trap de 8 mesures, répartie en sept pistes.
pub fn generate(settings: &Settings) -> Rhythm {
    let five = match settings.version {
        1 => v1::generate(settings),
        2 => v2::generate(settings),
        _ => v3::generate(settings),
    };
    split::seven_tracks(five)
}
