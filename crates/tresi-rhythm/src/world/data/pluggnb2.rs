//! Le pluggnb, version 2 : un modèle par projet de tuto lu dans les pixels. La version 1 (`trapvar.rs`) venait de
//! guides écrits, sans aucune grille. Voir `docs/rythmes/PLUGGNB.md`.
//!
//! Ce que les quatre sources disent ensemble : un clap (ou snap) sur le 3 de chaque mesure ; pas de kick à part, la
//! 808 fait le rythme du grave ; une caisse claire ou des percussions en petites figures de fin et de début de
//! mesure ; une charleston en croches trouées, parfois en doubles.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Perc, Snare};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{EIGHTHS, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes de la version 2.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Perc, Bass808];

/// Le clap sur le 3 de chaque mesure.
const CLAP: Part = Part {
    vary: 0,
    ..cell(Clap, same(at(&[8], 100)), LOUD, MID)
};

/// La charleston de deux mesures d'une source.
const fn hats(steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        ..cell(Hat, steps, MID, SOFT)
    }
}

/// Un modèle : la 808 longue sur les kicks, droit.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 16, glide: 25 },
        swing: 50,
        degrees: &[0, 0, 4, 7, 9, 11],
    }
}

/// Tuto `TchdStkuQ-U` (yngkane, 140 BPM) : charleston trouée avec roulements, percussion rare.
pub const YNGKANE: Spec = model(&[
    kick(two(at(&[0, 6], 100), plus(at(&[4], 100), &[14], 40))),
    CLAP,
    light(Snare, two(at(&[14, 15], 80), at(&[0, 2], 80)), 75),
    Part {
        fill: Fill::Rolls {
            most: 2,
            triplet: false,
        },
        ..hats(two(at(&[0, 2, 6, 8, 12, 14], 100), at(&[2, 6, 8, 12, 14], 100)))
    },
    light(Perc, two(at(&[10], 90), at(&[14], 90)), 65),
]);

/// Tuto `dg4pX7DXriA` (127 BPM) : charleston en rafales de doubles, percussions serrées.
const EZZIE: Spec = model(&[
    kick(two(plus(at(&[0, 12], 100), &[6], 70), at(&[6, 10], 100))),
    CLAP,
    light(Snare, two(at(&[10], 90), at(&[0, 2, 10, 12, 14], 70)), 65),
    hats(two(
        at(&[0, 1, 2, 3, 4, 5, 14, 15], 100),
        at(&[0, 1, 2, 3, 13, 14, 15], 100),
    )),
    light(Perc, two(at(&[2, 3, 4, 6], 80), at(&[14, 15], 80)), 70),
]);

/// Tuto `P9WebwabzEY` (style silo et vvsmalibu, 145 BPM), mesures 1 et 2.
const SILO: Spec = model(&[
    kick(two(plus(at(&[0], 100), &[12], 35), at(&[4, 10], 100))),
    CLAP,
    light(Snare, two(at(&[10, 12], 90), at(&[2, 6, 10, 12], 80)), 85),
    hats(two(at(&[0, 4, 6, 10, 12, 14], 100), at(&[2, 4, 6, 10, 12, 14], 100))),
    off(Perc),
]);

/// Le même projet, mesures 3 et 4.
const SILO_B: Spec = model(&[
    kick(two(plus(at(&[0], 100), &[12], 70), plus(at(&[10], 100), &[6], 60))),
    CLAP,
    light(Snare, two(at(&[10, 12], 90), at(&[2, 6], 90)), 85),
    hats(two(at(&[0, 2, 4, 6, 10, 12], 100), at(&[2, 4, 6, 10, 14], 100))),
    off(Perc),
]);

/// Tuto `adXk-7UdVOs` (140 BPM) : charleston en croches, rim sur 2 et 10.
const ADXK: Spec = model(&[
    kick(two(plus(at(&[0, 12], 100), &[10], 60), at(&[4, 14], 100))),
    CLAP,
    off(Snare),
    hats(same(EIGHTHS)),
    light(Perc, two(at(&[2, 10], 100), at(&[14], 100)), 90),
]);

/// Le même projet, mesures 3 et 4.
const ADXK_B: Spec = model(&[
    kick(two(at(&[0, 8], 100), plus(at(&[4, 10], 100), &[14], 55))),
    CLAP,
    off(Snare),
    hats(same(EIGHTHS)),
    light(Perc, two(at(&[2, 10], 100), at(&[6], 100)), 90),
]);

/// Les modèles du pluggnb, version 2 ; le premier est la fiche de la version.
pub const PLUGGNB_MODELS: &[&Spec] = &[&YNGKANE, &EZZIE, &SILO, &SILO_B, &ADXK, &ADXK_B];

#[cfg(test)]
mod tests {
    use super::{PLUGGNB_MODELS, TRACKS};

    #[test]
    fn every_model_claps_on_three_and_has_a_bass() {
        for spec in PLUGGNB_MODELS {
            assert_eq!(spec.tracks, TRACKS);
            assert_eq!((spec.parts[1].steps[8], spec.parts[1].steps[24]), (100, 100));
            assert_eq!(spec.parts[0].steps[0], 100);
        }
    }
}
