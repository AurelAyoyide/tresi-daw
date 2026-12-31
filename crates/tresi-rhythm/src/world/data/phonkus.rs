//! La phonk de Memphis, version 2 (le son `$uicideboy$`) : un modèle par morceau ou projet lu. Voir
//! `docs/rythmes/MEMPHIS.md`.
//!
//! Ce que les sources disent ensemble : mi-vitesse entre 106 et 115 BPM, clap seul sur le 3, charleston en croches
//! avec des rafales, 808 sur les kicks, pas de cloche.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick};
use crate::world::data::brasil2::{kick, off, same};
use crate::world::data::grid::{EIGHTHS, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes de la phonk de Memphis, celles de la version 1.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, Cowbell, Bass808];

/// Le clap sur le 3 de chaque mesure.
const CLAP: Part = Part {
    vary: 0,
    ..cell(Clap, same(at(&[8], 100)), LOUD, MID)
};

/// La charleston de deux mesures, avec des rafales.
const fn hats(steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        fill: Fill::Rolls {
            most: 2,
            triplet: false,
        },
        ..cell(Hat, steps, MID, SOFT)
    }
}

/// Un modèle à partir de sa grosse caisse et de sa charleston.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 16, glide: 10 },
        swing: 50,
        degrees: &[0, 0, 1, 3, 7],
    }
}

/// MIDI « LULLABY » (109 BPM) du kit local.
pub const LULLABY: Spec = model(&[
    kick(two(at(&[0, 6, 12], 100), at(&[4], 100))),
    CLAP,
    hats(two(plus(EIGHTHS, &[13, 15], 90), plus(EIGHTHS, &[5, 7, 13, 15], 90))),
    off(Cowbell),
]);

/// MIDI « RUNNIN' THRU THE 7TH » (112 BPM).
const RUNNIN: Spec = model(&[
    kick(two(at(&[0, 10, 12], 100), at(&[4, 10, 12], 100))),
    CLAP,
    hats(same(EIGHTHS)),
    off(Cowbell),
]);

/// MIDI « PARI$ » (108 BPM).
const PARIS: Spec = model(&[
    kick(two(at(&[0, 2, 4, 6, 12], 100), at(&[4, 12], 100))),
    CLAP,
    hats(two(EIGHTHS, plus(EIGHTHS, &[13], 80))),
    off(Cowbell),
]);

/// « Making a `$uicideboy$` Type Beat From Scratch » (`EBiSHpqXMno`, 30 k) : piano roll du kick et rack.
const DYLAN: Spec = model(&[
    kick(two(at(&[0, 6, 12], 100), at(&[0, 10, 14], 100))),
    CLAP,
    hats(same(EIGHTHS)),
    off(Cowbell),
]);

/// « Dark Phonk for `$uicideboy$` » (`D7F1EQ1jmK8`, 75 k, 122 BPM) : grosse caisse lue dans le rack.
const DARK: Spec = model(&[
    kick(two(at(&[0, 6, 12], 100), at(&[2, 4], 100))),
    CLAP,
    hats(same(EIGHTHS)),
    off(Cowbell),
]);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const PHONK_US_MODELS: &[&Spec] = &[&LULLABY, &RUNNIN, &PARIS, &DYLAN, &DARK];

#[cfg(test)]
mod tests {
    use super::{PHONK_US_MODELS, TRACKS, hats, model};

    #[test]
    fn every_model_claps_on_three_without_cowbell() {
        let parts = Box::leak(Box::new([hats([0; 32])]));
        assert_eq!(model(parts).tracks, TRACKS);
        for spec in PHONK_US_MODELS {
            assert_eq!(spec.tracks, TRACKS);
            assert_eq!((spec.parts[1].steps[8], spec.parts[3].presence), (100, 0));
        }
    }
}
