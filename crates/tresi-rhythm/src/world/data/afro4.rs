//! L'afroswing, version 3 : le « bounce » nigérian et l'afroswing de Londres, qui partagent le même squelette
//! (2026-12-27). Voir `docs/rythmes/AFRO.md`.
//!
//! Cinq projets lus image par image s'accordent :
//! - Chopstix, producteur de « Last Last » (`CbbPNTrKyW4`, 418 k vues, 88 BPM) : kick 0, 6 ; caisse 3, 12 ; boucles
//!   de percussions et de charleston ; une seule note de 808 en quatre mesures ;
//! - Vesh Beats, motif « bounce » (`ElV3AlcgYFw`, 143 k) : kick 0, 6 ; rim 3, 12 ; clap 12 ; charleston ouverte sur
//!   le 10 de la seconde mesure ; 808 sur les kicks et une reprise au 14 ; charleston rare avec un roulement ;
//! - Jay Cactus, « Afro-Swing Beats for J Hus » (`De3kOqSfQSc`, 65 k, 100 BPM) : deux rims 3, 12 ; kick 0, 6, 10 ;
//!   charleston « avec parcimonie » (0, 1, 4, 5, 10, 14) et roulements ; shaker 10, 11 ; charleston ouverte sur le
//!   10 de la seconde mesure ; percs 7 et 14, 1, 8 ; basse : une note longue au 1, une reprise au 14 ;
//! - Seventh' Beats (`GRUGV0Q0zws`, 24 k, 103 BPM) : kick 0, 6 (11, 12, 14 une mesure sur deux) ; charleston 0, 3,
//!   6, 8, 10, 11, 14 et petits roulements ; 808 longue sur 0 et 6, qui suit les accords ;
//! - SC Tuts, motif « afroswing » (`QzuavrpQkz8`, 103 k, 100 à 108 BPM) : rims 3, 12 ; kick 0, 6, 10 ; perc 8 ;
//!   charleston en croches et roulements.
//!
//! L'afroswing 2 a été refusé : le swing du moteur retardait la croche du milieu, donc le kick du 6 qui fait le
//! rebond ; la 808 jouait sous chaque kick, toujours la même note ; le clap manquait souvent. Celle-ci est droite,
//! et sa basse a sa propre ligne.

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// La charleston : rare, sur 0, 6, 10 et 14 surtout, 3 et 8 parfois (Seventh' Beats), 1, 4, 5 et 11 rarement.
const HAT: [u8; 16] = plus(
    plus(plus(at(&[0], 80), &[6, 10, 14], 55), &[3, 8], 30),
    &[1, 4, 5, 11],
    15,
);

/// La basse : une note longue au 1, une reprise au 6 avec le kick, une au 14 qui mène à la mesure suivante.
const BASS: Bass = Bass::Own {
    steps: two(
        plus(plus(at(&[0], 100), &[6], 55), &[14], 20),
        plus(plus(at(&[0], 100), &[6], 45), &[14], 45),
    ),
    len: 8,
    glide: 10,
};

/// L'afroswing, version 3.
pub const AFROSWING3: Spec = Spec {
    tracks: &[Kick, Rim, Clap, Hat, OpenHat, Shaker, Perc, Bass808],
    parts: &[
        Part {
            vary: 40,
            ..cell(
                Kick,
                two(
                    plus(at(&[0, 6], 100), &[10], 45),
                    plus(plus(plus(at(&[0, 6], 100), &[10], 40), &[14], 30), &[11, 12], 10),
                ),
                LOUD,
                MID,
            )
        },
        Part {
            vary: 0,
            ..part(Rim, at(&[3, 12], 100), MID, SOFT)
        },
        Part {
            presence: 60,
            vary: 0,
            ..part(Clap, at(&[12], 100), MID, SOFT)
        },
        Part {
            presence: 90,
            vary: 50,
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, HAT, SOFT, GHOST)
        },
        Part {
            presence: 50,
            vary: 0,
            ..cell(OpenHat, two([0; 16], at(&[10], 60)), MID, SOFT)
        },
        Part {
            presence: 60,
            vary: 50,
            ..cell(Shaker, two(at(&[10, 11], 70), at(&[10, 11], 40)), SOFT, GHOST)
        },
        Part {
            presence: 75,
            vary: 60,
            ..part(Perc, plus(plus(at(&[8], 45), &[1], 35), &[7, 14], 20), SOFT, GHOST)
        },
    ],
    bass: BASS,
    swing: 50,
    degrees: &[0, 0, 5, 7, -2],
};
