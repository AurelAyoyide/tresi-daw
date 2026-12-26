//! Trap d'Atlanta (moteurs 1 à 7). Un code `trap-1-…` à `trap-4-…` rejoue la boucle de sa version ; `trap-4-…` est la
//! version 3 avec la perc sur les croches, `trap-5-…` la version 4 avec une 808 mesurée sur des MIDI de
//! 808, `trap-6-…` la version 5 sans deux coups de snare au même instant, `trap-7-…` la 6 avec une ouverte
//! rare et fixe.
//! Voir `docs/rythmes/TRAP.md`.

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
