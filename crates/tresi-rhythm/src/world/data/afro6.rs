//! L'afrobeats classique (2014-2018), un style à part : celui de « Fall », « Ojuelegba » ou « Pana ». L'afrobeats
//! 4 suit l'afrobeats récent (« Calm Down ») ; à l'écoute des morceaux de cette époque (2026-12-27), l'utilisateur
//! a entendu une autre façon de faire, où le clap domine. Voir `docs/rythmes/AFRO.md`.
//!
//! Trois remakes lus image par image :
//! - « Fall » de Davido, par Carlos A. Denkey (`7LrIN6ucuSg`, 129 k vues, 104 BPM) : clap et caisse claire empilés
//!   sur la clave 0, 3, 6, 10, 12 ; kick 0 et 12 ; charleston rare (5, 7, 8 ; 10 et 12 dans la seconde mesure) ;
//! - « Ojuelegba » de Wizkid, par iafrobeatz (`cdmEjhB0hJ4`, 15 k, 100 BPM) : kick à chaque temps ; caisse claire
//!   3 et 10 (1 en plus dans la seconde mesure) ; bongo 6 et 14 ; charleston ouverte 0 et 4 ; trois shakers (12
//!   coups sur 16, les noires, les contretemps) ; basse jouée à la guitare, une note tenue par demi-mesure ;
//! - « Pana » de Tekno, par Emerald Pinot (`OjyidFg-nio`, 3,7 k, 100 BPM) : kick 0, 6, 10, 12 (0, 6, 12 une mesure
//!   sur deux) ; clap, « tak » et une percussion empilés sur la clave 0, 3, 6, 10, 12 ; shaker à chaque double
//!   croche ; charleston ouverte sur 6.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// La clave que le clap tient : 3, 6, 10 et 12 toujours, le 0 presque toujours.
const CLAVE: [u8; 16] = plus(at(&[3, 6, 10, 12], 100), &[0], 90);

/// Le kick : 0 et 12 (« Fall »), 6 et 10 souvent (« Pana »).
const KICK: [u8; 16] = plus(plus(at(&[0], 100), &[12], 90), &[6, 10], 50);

/// L'afrobeats classique.
pub const AFROBEATS_CLASSIC: Spec = Spec {
    tracks: &[Kick, Clap, Rim, Shaker, OpenHat, Hat, Conga, Bass808],
    parts: &[
        Part {
            vary: 55,
            ..part(Kick, KICK, LOUD, MID)
        },
        Part {
            vary: 0,
            ..part(Clap, CLAVE, LOUD, MID)
        },
        Part {
            presence: 70,
            vary: 0,
            ..part(Rim, at(&[0, 3, 6, 10, 12], 99), SOFT, GHOST)
        },
        Part {
            vary: 30,
            ..part(
                Shaker,
                plus(at(&[0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 15], 100), &[1, 5, 9, 13], 40),
                SOFT,
                GHOST,
            )
        },
        Part {
            presence: 50,
            vary: 0,
            ..cell(OpenHat, two(at(&[6], 70), plus(at(&[6], 70), &[0, 4], 25)), MID, SOFT)
        },
        Part {
            presence: 40,
            vary: 40,
            ..cell(Hat, two(at(&[5, 7, 8], 60), at(&[5, 7, 8, 10, 12], 60)), SOFT, GHOST)
        },
        Part {
            presence: 50,
            vary: 0,
            ..part(Conga, at(&[6, 14], 99), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(plus(at(&[0], 100), &[8], 60), plus(at(&[0], 100), &[8], 50)),
        len: 6,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 0, 5, 7, -2],
};

/// L'afrobeats classique (Davido, Wizkid, Tekno, 2014-2018).
pub const AFROBEATS_CLASSIC_META: Meta = Meta {
    id: "afrobeatsclassique",
    label: "afrobeats classique",
    family: "afro",
    tempo: bpm(95, 102, 112),
    feel: Feel::Normal,
    specs: &[&AFROBEATS_CLASSIC],
    missing: "écoute de l'utilisateur ; trois remakes lus (« Fall », « Ojuelegba », « Pana »), la basse d'un seul",
    doc: "docs/rythmes/AFRO.md",
    bass_name: "Bass",
    validated_on: None,
};
