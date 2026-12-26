//! Les secondes versions du reggaeton old school et du moderne (2026-12-26), après l'écoute de l'utilisateur qui
//! demandait des instruments propres à chaque style :
//! - old school : Crivas place un tom (« el tonsito ») sur 0, 2, 6, 7, 8, 10, à côté de la snare 0, 3, 6, 8, 11, 14
//!   et de la charleston jusqu'à la dernière snare (« Los 3 mejores DEMBOWS de REGGAETON », 5:39) ;
//! - moderne : aucune source (Tainy, Servida Music, Crivas) n'a de charleston ; elle part, le shaker et la perc
//!   restent.

use crate::note::TrackKey::{Bass808, Conga, Hat, Kick, Perc, Shaker, Snare, Tom};
use crate::world::data::dembow::DEMBOW_BASS;
use crate::world::data::grid::{DEMBOW, FOUR, GHOST, LOUD, MID, SOFT, TRESILLO, at, plus};
use crate::world::spec::{Part, Spec, cell, part, two};

/// Le plus ancien dembow avec son tom : snare 0, 3, 6, 8, 11, 14, charleston en doubles croches, tom sur 0, 2, 6, 7,
/// 8, 10 (un coup sur deux en moyenne), conga plus rare.
pub const OLD2: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Tom, Conga, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            vary: 50,
            ..cell(Snare, two(TRESILLO, plus(TRESILLO, &[15], 25)), LOUD, SOFT)
        },
        Part {
            vary: 50,
            ..part(
                Hat,
                plus(
                    plus(at(&[0, 2, 4, 8, 10, 12], 99), &[1, 3, 5, 9, 11, 13], 70),
                    &[6, 14],
                    20,
                ),
                SOFT,
                GHOST,
            )
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Tom, plus(plus(at(&[0, 8], 70), &[2, 10], 60), &[6, 7], 40), MID, SOFT)
        },
        Part {
            presence: 40,
            vary: 50,
            ..part(Conga, plus(at(&[2, 10], 70), &[7, 15], 45), MID, SOFT)
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// Le reggaeton moderne sans charleston : un seul kick à chaque temps (il avance parfois au pas 11), la snare du
/// dembow, un shaker léger, une perc rare.
pub const MODERN2: Spec = Spec {
    tracks: &[Kick, Snare, Shaker, Perc, Bass808],
    parts: &[
        Part {
            vary: 50,
            ..cell(Kick, two(FOUR, plus(plus(FOUR, &[12], 75), &[11], 25)), LOUD, MID)
        },
        part(Snare, DEMBOW, LOUD, SOFT),
        Part {
            presence: 85,
            vary: 50,
            ..part(
                Shaker,
                plus(at(&[2, 6, 10, 14], 85), &[0, 4, 8, 12, 3, 11], 30),
                SOFT,
                GHOST,
            )
        },
        Part {
            presence: 60,
            vary: 60,
            ..cell(Perc, two([0; 16], at(&[7, 15], 22)), MID, SOFT)
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5, 3, -2],
};
