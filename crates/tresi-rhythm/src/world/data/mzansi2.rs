//! L'amapiano, version 2 : la version 1 venait de guides écrits ; celle-ci de deux projets lus et d'un producteur du
//! genre. Voir `docs/rythmes/AFRIQUE-DU-SUD.md`.
//!
//! Sources :
//! - Kooldrink (producteur de Tyla), « How to make amapiano » (`eRuv90hkBow`, 382 k vues) : 110 à 115 BPM, « jamais
//!   au-dessus de 115 » ; le kick ne doit pas cogner, « le log drum mène toujours » ; une charleston ouverte pour
//!   compter, poussée un peu en retard ; un roulement une mesure avant chaque partie ;
//! - SC Tuts, « 6 Afrobeat drum patterns », motif 4 (`QzuavrpQkz8`, 103 k, 112 BPM) : kick à chaque temps, trois rims
//!   espacés de trois doubles croches (4, 7, 10), percussions 2 et 14, 5 ;
//! - « How to make amapiano drums like a pro » (`zuTJInzBygI`, 35 k, 112 BPM), lu dans le rack (quatre mesures) : kick
//!   à chaque temps, percussion grave sur 12 à chaque mesure, percussions sur 6, roulement 12, 13, 14, 15 une mesure sur
//!   deux, rim 3 une mesure sur deux, charleston 0 en mesure 2.

use crate::note::TrackKey::{Bass808, Clap, Conga, Kick, OpenHat, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{FOUR, GHOST, MID, SHAKER, SOFT, at, plus};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// L'amapiano, version 2.
pub const AMAPIANO2: Spec = Spec {
    tracks: &[Kick, Clap, Rim, Perc, Conga, Snare, Shaker, OpenHat, Bass808],
    parts: &[
        Part {
            vary: 0,
            ..part(Kick, FOUR, MID, SOFT)
        },
        Part {
            vary: 20,
            ..part(Clap, plus(at(&[12], 100), &[4], 20), MID, SOFT)
        },
        Part {
            vary: 40,
            ..cell(
                Rim,
                two(plus(at(&[4, 7, 10], 90), &[3], 40), at(&[4, 7, 10], 90)),
                MID,
                SOFT,
            )
        },
        Part {
            vary: 40,
            ..part(Perc, plus(plus(at(&[6], 100), &[2, 14], 40), &[5], 25), MID, SOFT)
        },
        Part {
            vary: 50,
            presence: 60,
            ..part(Conga, at(&[6, 10, 13], 45), SOFT, GHOST)
        },
        Part {
            vary: 30,
            presence: 70,
            fill: Fill::PhraseEnd,
            ..cell(Snare, two(at(&[12, 13, 14, 15], 55), [0; 16]), SOFT, GHOST)
        },
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            presence: 80,
            ..part(OpenHat, at(&[2, 6, 10, 14], 80), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(
            [80, 0, 0, 65, 0, 0, 0, 60, 0, 0, 65, 0, 0, 55, 0, 0],
            [70, 0, 0, 60, 0, 40, 0, 55, 0, 0, 60, 0, 0, 50, 0, 35],
        ),
        len: 2,
        glide: 20,
    },
    swing: 54,
    degrees: &[0, 0, 7, 3, 5, 12],
};
