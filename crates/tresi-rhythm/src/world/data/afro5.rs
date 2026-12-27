//! L'afro trap, version 3 (MHD) : refaite après le refus à l'écoute de la version 2 (2026-12-27). Voir
//! `docs/rythmes/AFRO.md`.
//!
//! Quatre projets lus image par image :
//! - Edson Business, remake de « La Puissance » (`SsNoc7pBuWo`, 56 k vues, 123 BPM) : clap 3, 6, 10, 12 ;
//! - Edson Business, remake de « Ngatie Abedi » (`6gI_4-AqSFg`, 34 k, 128 BPM) : kick à chaque temps, snare et clap
//!   0, 3, 6, 10, 12 (14 en plus dans la seconde mesure), charleston en croches ;
//! - Seventh' Beats (`7RutM7bhQRY`, 36 k, 122 BPM) : kick à chaque temps, 11 et 14 en fin de phrase ; snare 3, 6, 11,
//!   14 ; bambou et wood block sur les contretemps 2, 6, 10, 14, un doublé par mesure ; boucle de shaker ; 808 longue,
//!   une note toutes les deux mesures ;
//! - Kamal (`7uEVGEtTA80`, 20 k, 122 BPM) : clave, clap et perc en couche sur 0, 3, 6, 10, 12 ; shaker 2, 3, 6, 7,
//!   10, 11, 14, 15 ; tambourin ; la basse n'entre qu'au refrain.
//!
//! La version 2 posait une 808 sous chaque kick (36 notes par boucle), roulait ses charlestons en triolets comme la
//! trap, et ses percussions afro manquaient souvent.

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Perc, Shaker};
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Le clap sur la clave : 3 et 6 toujours, 10 et 12 presque toujours, 0 souvent ; 11 et 14 rares (Seventh' Beats).
const CLAP: [u8; 16] = plus(plus(plus(at(&[3, 6], 100), &[10, 12], 85), &[0], 45), &[11, 14], 15);

/// L'afro trap, version 3.
pub const AFROTRAP3: Spec = Spec {
    tracks: &[Kick, Clap, Shaker, Perc, Hat, Bass808],
    parts: &[
        Part {
            vary: 40,
            ..cell(Kick, two(FOUR, plus(FOUR, &[11, 14], 20)), LOUD, MID)
        },
        Part {
            vary: 30,
            ..cell(Clap, two(CLAP, plus(CLAP, &[14], 25)), LOUD, MID)
        },
        Part {
            vary: 30,
            ..part(Shaker, plus(at(&[2, 6, 10, 14], 100), &[3, 7, 11, 15], 85), SOFT, GHOST)
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Perc, plus(at(&[2, 6, 10, 14], 99), &[3, 7, 11, 15], 12), SOFT, GHOST)
        },
        Part {
            presence: 60,
            vary: 40,
            ..part(Hat, plus(at(&[0, 4, 8, 12], 99), &[2, 6, 10, 14], 85), SOFT, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(plus(at(&[0], 100), &[6], 30), plus(at(&[0], 50), &[8], 25)),
        len: 16,
        glide: 10,
    },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5],
};
