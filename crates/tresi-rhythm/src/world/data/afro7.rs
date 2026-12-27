//! L'afro-pop française (Aya Nakamura), version 2 : la version 1 avait les deux défauts qui ont fait refuser l'afro
//! trap 2 (une 808 sous chaque kick, un swing qui retarde les croches du milieu). Voir `docs/rythmes/AFRO.md`.
//!
//! Sources :
//! - les beatmakers de « Djadja » (Le Side) dans « Into the Track » (`fsqcRGUnFDM`, 187 k vues, 95 BPM) : « un
//!   mouvement droit, comme dans la techno » au kick, un clap « plutôt afro », un deuxième clap, une ligne de
//!   percussions, une charleston ouverte (pistes « Kick6 », « Snoopy Clap », « Swipe Clap », « Work (Perc) »,
//!   « Open 02 ») ;
//! - « Comment faire facilement une instru pour Aya Nakamura » (`ELAK30ob7Bw`, 26 k) : kick « à tous les temps » ;
//!   caisse claire 3, 6, 11, 14 (pas toutes à chaque mesure) ; seconde caisse claire sur 10 à chaque mesure ; trois
//!   boucles de shaker ; une vraie 808 ;
//! - les deux projets de la version 1 : Seventh' Beats, « Aya Nakamura Type Beat » (9,9 k, 85 BPM) : kick à chaque
//!   temps, charleston 0, 3, 6, 8, 11, 14 ; « type beat Emma'a x Aya Nakamura » (4,3 k, 96 BPM) : charleston 3, 6,
//!   9, (12), ouverte sur 14.

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Shaker, Snare};
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// L'afro-pop française, version 2.
pub const AFROPOP2: Spec = Spec {
    tracks: &[Kick, Clap, Snare, Shaker, Hat, OpenHat, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            vary: 40,
            ..cell(
                Clap,
                two(
                    plus(at(&[3, 6], 100), &[11, 14], 55),
                    plus(at(&[3, 6, 14], 100), &[11], 80),
                ),
                LOUD,
                MID,
            )
        },
        Part {
            vary: 0,
            ..part(Snare, at(&[10], 99), SOFT, GHOST)
        },
        Part {
            vary: 40,
            ..part(
                Shaker,
                plus(at(&[2, 3, 6, 7, 10, 11, 14, 15], 100), &[0, 4, 8, 12], 45),
                SOFT,
                GHOST,
            )
        },
        Part {
            presence: 50,
            vary: 50,
            ..part(Hat, plus(at(&[3, 6], 80), &[0, 8, 11, 14], 45), SOFT, GHOST)
        },
        Part {
            presence: 40,
            vary: 0,
            ..cell(OpenHat, two([0; 16], at(&[14], 70)), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(plus(at(&[0], 100), &[8], 40), plus(at(&[0], 100), &[10], 40)),
        len: 8,
        glide: 10,
    },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5],
};
