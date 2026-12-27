//! Les secondes versions de l'afrobeats, de l'afroswing et de l'afro trap, et l'afro-pop française, relevées dans
//! des projets FL Studio sur `YouTube`, lus image par image (2026-12-26). Voir `docs/rythmes/AFRO.md`.
//!
//! L'afrobeats (Nigeria) :
//! - un short à 817 k vues (110 BPM) : rimshot 0, 3 ; rims 10, 11 et 14 ; slap 6 ; shaker ; kick à chaque temps ;
//! - ZUZLAND ON THE BEAT (444 k vues, 97 BPM) : kick à chaque temps, rim 0, 3, 6, 8, 11, 14, shaker 2, 3, 10, 11,
//!   conga 14, percs 6 et 13, snare 12 (9 et 14 plus doux) ;
//! - Vesh Beats, « Top 3 » (143 k vues) : kick à chaque temps, rims 0, 3, 6, 8, 11, 14, conga 6 et 14, shakers.
//!
//! L'afroswing (Royaume-Uni) :
//! - Jay Cactus, « Afro-Swing Beats For Artists Such as J Hus » (65 k vues, 100 BPM) : kick 0, 6, 10, deux rims sur
//!   3 et 12, charlestons « avec parcimonie » et roulements, shaker, percs rares, charleston ouverte, swing ;
//! - Seventh' Beats (24 k vues, 103 BPM) : kick 0, 6 (11, 12, 14 une mesure sur deux), charlestons rares ;
//! - Vesh Beats, motif « bounce » : kick 0, 6, rim 3, 12, clap 12, charleston ouverte sur le 10 de la seconde mesure.
//!
//! L'afro trap (France, MHD), plus rapide :
//! - Edson Business, remake de « La Puissance » (56 k vues, 123 BPM) : clap 3, 6, 10, 12, kick tous les trois pas ;
//! - Edson Business, remake de « Ngatie Abedi » (34 k vues, 128 BPM) : kick à chaque temps, snare et clap sur 0, 3, 6,
//!   10, 12 (14 en plus dans la seconde mesure), charleston en croches ;
//! - Seventh' Beats (36 k vues, 122 BPM, « un tempo plus haut que d'habitude ») : bambou et wood block sur les
//!   contretemps, shaker.
//!
//! L'afro-pop française (Aya Nakamura), moins sûre : Seventh' Beats (85 BPM, « normalement autour de 90 ») : kick à
//! chaque temps, charleston sur 0, 3, 6, 8, 11, 14, deux rimshots ; un « type beat Emma'a x Aya Nakamura » (96 BPM) :
//! charleston sur 3, 6, 9, 12 avec un roulement, clap, charleston ouverte, percs.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{EIGHTHS, FOUR, GHOST, LOUD, MID, SOFT, TRESILLO, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// L'afrobeats, version 2 : kick à chaque temps, rim sur 0, 3, 6, 8, 11, 14 (le 10 remplace parfois le 11), shaker
/// appuyé sur 2, 3, 10, 11, congas, percs, snare légère sur le 4 ; ni clap ni charleston.
pub const AFROBEATS2: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Shaker, Conga, Perc, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            vary: 50,
            ..cell(
                Rim,
                two(plus(TRESILLO, &[10], 20), plus(plus(TRESILLO, &[11], 70), &[10], 30)),
                MID,
                SOFT,
            )
        },
        Part {
            presence: 60,
            vary: 50,
            ..part(Snare, plus(at(&[12], 80), &[9, 14], 20), MID, GHOST)
        },
        part(Shaker, plus(at(&[2, 3, 10, 11], 99), &[6, 7, 14, 15], 30), SOFT, GHOST),
        Part {
            presence: 80,
            vary: 50,
            ..cell(
                Conga,
                two(plus(at(&[14], 70), &[6], 50), plus(at(&[6, 14], 70), &[13], 25)),
                MID,
                SOFT,
            )
        },
        Part {
            presence: 60,
            vary: 60,
            ..cell(Perc, two(at(&[6], 35), at(&[13], 40)), SOFT, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 54,
    degrees: &[0, 0, 7, 5, 10, 3],
};

/// L'afroswing, version 2 : kick 0, 6 (10 souvent, 11, 12, 14 dans la seconde mesure), rim sur 3 et 12, clap sur le
/// 4, charlestons rares avec un ou deux roulements, shaker doux, percs rares, charleston ouverte rare et fixe.
pub const AFROSWING2: Spec = Spec {
    tracks: &[Kick, Rim, Clap, Hat, OpenHat, Shaker, Perc, Bass808],
    parts: &[
        Part {
            vary: 50,
            ..cell(
                Kick,
                two(
                    plus(at(&[0, 6], 100), &[10], 60),
                    plus(plus(at(&[0, 6], 100), &[10], 40), &[11, 12, 14], 20),
                ),
                LOUD,
                MID,
            )
        },
        part(Rim, at(&[3, 12], 100), MID, SOFT),
        Part {
            presence: 70,
            vary: 40,
            ..part(Clap, plus(at(&[12], 90), &[10], 15), LOUD, MID)
        },
        Part {
            vary: 50,
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, plus(at(&[3, 6], 80), &[0, 11, 12, 14], 30), SOFT, GHOST)
        },
        Part {
            presence: 40,
            vary: 0,
            ..cell(OpenHat, two([0; 16], at(&[10], 60)), MID, SOFT)
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Shaker, plus(at(&[2, 10], 60), &[7, 15], 30), GHOST, GHOST)
        },
        Part {
            presence: 60,
            vary: 70,
            ..cell(Perc, two(at(&[7], 25), plus(at(&[1], 20), &[14], 25)), SOFT, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 30 },
    swing: 55,
    degrees: &[0, 0, 7, 5, -2],
};

/// L'afro trap, version 2 : plus rapide, kick à chaque temps (parfois des coups tous les trois pas), clap sur la
/// clave 3, 6, 10, 12 (0 et 14 en plus), charleston en croches avec roulements, wood block sur les contretemps.
pub const AFROTRAP2: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Perc, Shaker, Bass808],
    parts: &[
        Part {
            vary: 50,
            ..part(Kick, plus(FOUR, &[6, 15], 20), LOUD, MID)
        },
        Part {
            vary: 50,
            ..cell(
                Clap,
                two(
                    plus(at(&[3, 6, 10, 12], 100), &[0], 50),
                    plus(at(&[3, 6, 10, 12], 100), &[0, 14], 50),
                ),
                LOUD,
                MID,
            )
        },
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..part(Hat, plus(EIGHTHS, &[7, 15], 15), MID, SOFT)
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Perc, plus(at(&[2, 6, 10, 14], 60), &[3, 11], 20), SOFT, GHOST)
        },
        Part {
            presence: 50,
            ..part(Shaker, at(&[1, 2, 3, 5, 6, 7, 9, 10, 11, 13, 14, 15], 40), GHOST, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 30 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5],
};

/// L'afro-pop française : kick à chaque temps, charleston sur le tresillo (3 et 6 sûrs), clap sur le 4, rimshot
/// doux, charleston ouverte rare et fixe, percs rares ; plus lente que l'afrobeats.
const AFROPOP: Spec = Spec {
    tracks: &[Kick, Hat, Clap, Rim, OpenHat, Perc, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            vary: 50,
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..cell(
                Hat,
                two(
                    plus(at(&[3, 6], 100), &[0, 8, 11, 14], 60),
                    plus(at(&[3, 6], 100), &[9, 12], 50),
                ),
                SOFT,
                GHOST,
            )
        },
        Part {
            vary: 40,
            ..part(Clap, plus(at(&[12], 100), &[4], 30), MID, SOFT)
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Rim, plus(at(&[10], 60), &[7, 15], 25), SOFT, GHOST)
        },
        Part {
            presence: 40,
            vary: 0,
            ..cell(OpenHat, two([0; 16], at(&[14], 60)), MID, SOFT)
        },
        Part {
            presence: 60,
            vary: 70,
            ..cell(Perc, two([0; 16], plus(at(&[13], 30), &[5], 20)), SOFT, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 20 },
    swing: 53,
    degrees: &[0, 0, 5, 7, 3],
};

/// L'afro-pop française (Aya Nakamura).
pub const AFROPOP_META: Meta = Meta {
    id: "afropop",
    label: "afro-pop française",
    family: "afro",
    tempo: bpm(85, 95, 105),
    feel: Feel::Normal,
    specs: &[&AFROPOP, &crate::world::data::afro7::AFROPOP2],
    missing: "écoute de l'utilisateur (version 2 : les beatmakers de « Djadja » et trois projets ; la basse supposée)",
    doc: "docs/rythmes/AFRO.md",
    bass_name: "808",
    validated_on: None,
};
