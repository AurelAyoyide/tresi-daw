//! La drill française (Gazo, Freeze Corleone, 2020 et après) : le squelette de la UK drill, mais une 808 qui glisse
//! peu et suit les accords, une seconde caisse claire sur le « et » du 4, une charleston plus régulière, avec des
//! petits coups à contretemps et des roulements en doubles croches (l'influence trap), des percussions rares. Voir
//! `docs/rythmes/DRILL.md`.
//!
//! Sources, lues dans le piano roll (aucun motif recopié) : le style de Flem, producteur de Freeze et de Gazo
//! (`-0g9eRtWF0I`, 4,4 k : snare 8, 28 ; kick 0, 20, 26 ; charleston 0, 3, 6, 10, 14 ; 808 sur la fondamentale des
//! accords, glissé « assez rare ») ; Quasar, « instru drill pour Freeze Corleone » (`nlhBNQB6fZ4`, 74 k, 140 BPM :
//! clap 8, 30 ; kick 0, 24, 28 puis 0, 20, 26 ; charleston par sauts de 3, roulement de doubles croches 12-15 ; 808
//! sur les kicks, petits glissés en fin de phrase) ; Quasar, « drill mélodique » (`7Dh8i3sfT1M`, 43 k, 146 BPM :
//! charleston 3-3-2, petits coups à contretemps 2, 5, un ou deux roulements ; snare 3 puis 4 ; contre-snare) ; Ysos
//! (`ekp8bL6iDUg`, 777 k, 140 BPM : snare 8, 30 et 26 en fin de phrase). Ce que l'utilisateur entend : moins de
//! glissés, des percussions moins syncopées, l'influence trap.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Snare};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// La caisse claire : le 3 de la première mesure, le « et » du 4 de la seconde, un coup doux sur 26 parfois.
const SNARE: [u8; 32] = two(at(&[8], 100), plus(at(&[14], 100), &[10], 20));

/// Le kick : au début de la cellule, puis deux ou trois coups décalés dans la seconde mesure.
const KICK: [u8; 32] = two(
    plus(at(&[0], 100), &[10], 15),
    plus(plus(at(&[4], 50), &[10], 50), &[8, 12], 30),
);

/// La charleston : 0, 3, 6 et 14 toujours ; 8, 10, 11 souvent (3-3-2 ou 3-3-4-4) ; petits coups à contretemps 2, 5.
const HAT: [u8; 16] = [100, 0, 15, 100, 0, 15, 100, 0, 55, 0, 40, 55, 0, 0, 100, 0];

/// La drill française.
pub const DRILLFR: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 30,
            ..cell(Kick, KICK, LOUD, MID)
        },
        Part {
            vary: 30,
            ..cell(Snare, SNARE, LOUD, GHOST)
        },
        Part {
            vary: 40,
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..cell(Hat, two(HAT, HAT), MID, SOFT)
        },
        Part {
            vary: 60,
            presence: 60,
            ..cell(Perc, two(at(&[11], 25), at(&[6, 11], 35)), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(
            plus(at(&[0], 100), &[10], 25),
            plus(plus(at(&[4], 45), &[10], 45), &[8, 12], 25),
        ),
        len: 6,
        glide: 20,
    },
    swing: 50,
    degrees: &[0, 0, 8, 7, 3, 5],
};

/// La drill française.
pub const DRILLFR_META: Meta = Meta {
    id: "drillfr",
    label: "drill française",
    family: "drill",
    tempo: bpm(136, 142, 148),
    feel: Feel::HalfTime,
    specs: &[&DRILLFR],
    missing: "écoute de l'utilisateur ; quatre projets lus, deux seulement pour la 808 ; la seconde caisse claire \
              (28 ou 30) partage les sources",
    doc: "docs/rythmes/DRILL.md",
    bass_name: "808",
    validated_on: None,
};
