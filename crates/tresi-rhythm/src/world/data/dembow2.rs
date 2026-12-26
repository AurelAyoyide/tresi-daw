//! Les secondes versions du dembow dominicain et du moombahton, relevées dans des projets sur `YouTube` (2026-12-26).
//!
//! Le dembow dominicain :
//! - Veguzzi, « Como Hacer DEMBOW en FL STUDIO 20 en 10 MINUTOS » (estilo El Alfa, 647 k vues, 120 BPM) : trois snares
//!   sur 0, 3, 6, 8, 11, 14 (un pas 9 en plus dans la seconde mesure), deux kicks à chaque temps, des shakers ;
//! - Las2k, « COMO HACER DEMBOW DOMINICANO EN 2024 » (56 k vues) : 118 à 130 BPM, beaucoup de palitos et de
//!   charlestons « qui bougent », une maraca, une conga ;
//! - les boucles WAV des packs « Dembow Nuevos Colores 2 » et « `MegaDembowPack` » (120 à 124 BPM, voir
//!   `docs/rythmes/DEMBOW.md`) : les mêmes pas, et les congas sur 0, 2, 3, 6, 10, 14.
//!
//! Le moombahton :
//! - Veguzzi, « Como Hacer Beat de Moombahton en FL Studio 20 » (52 k vues, 98 BPM) : kick à chaque temps, snares sur
//!   3, 6, 11, 14, rim et shaker sur 0, 3, 6, 8, 11, 14, triangle sur 0, 8, 14, métal sur 0 et 8 ;
//! - Retrohandz, « How to make FAT and GROOVY Moombahton Drum » (12 k vues) : kick à chaque temps (trois coups de plus
//!   en fin de mesure), snare sur 3, 6, 11, 14, une perc sur 0 et 8, une autre sur 2, 5, 10, 13.

use crate::note::TrackKey::{Bass808, Conga, Cowbell, Hat, Kick, Rim, Shaker, Snare};
use crate::world::data::dembow::{DEMBOW_BASS, DOMINICANO_BASS};
use crate::world::data::grid::{DEMBOW, FOUR, GHOST, LOUD, MID, SOFT, TRESILLO, at, plus};
use crate::world::spec::{Fill, Part, Spec, cell, part, two};

/// Le dembow dominicain, version 2 : kick à chaque temps, snare sur 0, 3, 6, 8, 11, 14, charleston qui bouge, maraca,
/// congas.
pub const DOMINICANO2: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Shaker, Conga, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            fill: Fill::PhraseEnd,
            vary: 50,
            ..cell(Snare, two(TRESILLO, plus(TRESILLO, &[9], 30)), LOUD, SOFT)
        },
        Part {
            vary: 50,
            ..part(
                Hat,
                plus(at(&[0, 2, 4, 6, 8, 10, 12, 14], 80), &[5, 13, 15], 25),
                MID,
                SOFT,
            )
        },
        Part {
            presence: 70,
            vary: 40,
            ..part(Shaker, plus(at(&[2, 6, 10, 14], 85), &[1, 5, 9, 13], 35), SOFT, GHOST)
        },
        Part {
            presence: 80,
            vary: 50,
            ..part(Conga, plus(at(&[2, 6, 10, 14], 60), &[3, 11, 12], 35), MID, SOFT)
        },
    ],
    bass: DOMINICANO_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// Le moombahton, version 2 : kick à chaque temps, snare du dembow, rim et shaker sur les six coups, cloche sur 0 et
/// 8, conga sur 2, 5, 10, 13.
pub const MOOMBAHTON2: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Shaker, Cowbell, Conga, Bass808],
    parts: &[
        Part {
            vary: 50,
            ..cell(Kick, two(FOUR, plus(FOUR, &[14, 15], 15)), LOUD, MID)
        },
        part(Snare, DEMBOW, LOUD, SOFT),
        Part {
            presence: 70,
            vary: 40,
            ..part(Rim, plus(at(&[0, 8], 85), &[3, 6, 11, 14], 50), MID, SOFT)
        },
        Part {
            presence: 80,
            vary: 40,
            ..part(Shaker, plus(at(&[0, 3, 6, 8, 11, 14], 85), &[2, 10], 15), SOFT, GHOST)
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Cowbell, plus(at(&[0, 8], 80), &[14], 30), MID, SOFT)
        },
        Part {
            presence: 50,
            vary: 50,
            ..part(Conga, at(&[2, 5, 10, 13], 50), MID, SOFT)
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 3],
};
