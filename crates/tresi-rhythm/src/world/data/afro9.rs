//! Le zouglou (Côte d'Ivoire, années 90 : Magic System, Espoir 2000 ; « un rythme moins rapide » que le coupé-décalé
//! qui l'a remplacé, selon SKT KOSMO) : kick à chaque temps, rim et caisse claire sur la clave doublée sans le premier
//! temps, percussion sur la clave, congas et tam-tam rares. Voir `docs/rythmes/AFRO.md`.
//!
//! Source, maigre (un seul producteur) : Mister Janoh on the Beat, « Comment faire un beat zouglou » (`blMl0xqX54c`,
//! 610 vues, 109 BPM), lu dans le rack : kick à chaque temps ; rim et caisse claire 3, 6, (7), 10 puis 0, 3, 6, (7),
//! 10 ; percussion 0, 3, 6, 10, 12 à chaque mesure ; tam-tam 2, 5, 10, puis 14, puis 1, 3 ; congas 6, puis 11.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Conga, Kick, Perc, Rim, Snare, Tom};
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// La caisse claire et le rim : la clave doublée, le premier temps une mesure sur deux.
const SNARE: [u8; 32] = two(
    plus(plus(at(&[3, 6, 10], 100), &[7], 60), &[12], 15),
    plus(plus(at(&[0, 3, 6, 10], 100), &[7], 60), &[12], 25),
);

/// Le zouglou.
pub const ZOUGLOU: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Perc, Tom, Conga, Bass808],
    parts: &[
        Part {
            vary: 0,
            ..part(Kick, FOUR, LOUD, MID)
        },
        Part {
            vary: 40,
            ..cell(Rim, SNARE, MID, SOFT)
        },
        Part {
            vary: 40,
            fill: Fill::PhraseEnd,
            ..cell(Snare, SNARE, LOUD, SOFT)
        },
        Part {
            vary: 30,
            presence: 80,
            ..part(Perc, plus(at(&[0, 3, 6, 10, 12], 100), &[14], 15), MID, SOFT)
        },
        Part {
            vary: 60,
            presence: 50,
            ..cell(Tom, two(at(&[2, 5, 10], 50), at(&[1, 3, 14], 40)), SOFT, GHOST)
        },
        Part {
            vary: 60,
            presence: 50,
            ..cell(Conga, two(at(&[6], 60), at(&[11, 12], 50)), SOFT, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(plus(at(&[0], 100), &[6, 10], 45), plus(at(&[0], 100), &[8], 50)),
        len: 4,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 0, 5, 7, -2],
};

/// Le zouglou.
pub const ZOUGLOU_META: Meta = Meta {
    id: "zouglou",
    label: "zouglou",
    family: "afro",
    tempo: bpm(100, 109, 118),
    feel: Feel::Normal,
    specs: &[&ZOUGLOU],
    missing: "écoute de l'utilisateur ; un seul projet lu (Mister Janoh, 610 vues), la basse supposée",
    doc: "docs/rythmes/AFRO.md",
    bass_name: "Bass",
    validated_on: None,
};
