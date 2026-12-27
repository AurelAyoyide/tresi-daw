//! Les drills hors du Royaume-Uni : New York, sexy drill, Chicago, afro-drill. La UK drill a son propre moteur.
//!
//! Sources : mesures des kits locaux « HELLSCAPE DRILL » (21 MIDI) et « LEGION DRILL » (6, 143 à 151 BPM) pour New
//! York, « HELLSCAPE SEXY DRILL » (5) pour la sexy drill : des moyennes par pas, aucun motif recopié ; Red Bull Music
//! Academy et `Complex` pour la drill de Chicago (Young Chop, 2012 : 808 tenue, snare sur le 3, triolets). Voir
//! `docs/rythmes/DRILL-MONDE.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Conga, Hat, Kick, Perc, Shaker, Snare};
use crate::world::data::grid::{GHOST, LOUD, MID, SHAKER, SOFT, THREE, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "drill",
    tempo: bpm(138, 144, 152),
    feel: Feel::HalfTime,
    specs: &[],
    missing: "écoute de l'utilisateur ; poids mesurés sur des kits, à confirmer à l'oreille",
    doc: "docs/rythmes/DRILL.md",
    bass_name: "808",
    validated_on: None,
};

/// La charleston de la drill : 0, 3, 6, 10, 12 (le motif en croches pointées), d'autres pas parfois.
const HAT: [u8; 16] = [100, 0, 0, 100, 0, 0, 100, 0, 30, 0, 100, 0, 100, 0, 30, 0];

const NY: Spec = Spec {
    tracks: &[Kick, Snare, Perc, Hat, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 12, 0, 0, 0],
                [0, 0, 0, 12, 0, 0, 25, 0, 58, 0, 33, 0, 0, 0, 29, 0],
            ),
            LOUD,
            MID,
        ),
        cell(Snare, two(THREE, at(&[12], 100)), LOUD, MID),
        Part {
            vary: 40,
            ..cell(
                Perc,
                two(
                    [67, 0, 0, 67, 0, 0, 78, 0, 0, 0, 0, 44, 0, 0, 69, 0],
                    [89, 0, 0, 78, 0, 0, 92, 0, 0, 0, 0, 67, 0, 0, 89, 0],
                ),
                MID,
                SOFT,
            )
        },
        Part {
            fill: Fill::Rolls { most: 3, triplet: true },
            ..part(Hat, HAT, MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0], 100), plus(plus(at(&[8], 86), &[10], 53), &[4, 12, 14], 40)),
        len: 4,
        glide: 45,
    },
    swing: 50,
    degrees: &[0, 0, 1, -2, 3, 5, 7],
};

/// La drill de New York (Brooklyn, Bronx).
pub const NY_META: Meta = Meta {
    id: "nydrill",
    label: "drill de New York",
    specs: &[&NY, &crate::world::data::drillvar2::NY2],
    missing: "validée à l'écoute ; l'oreille la trouve pauvre en éléments, à enrichir par la mélodie et les couches",
    validated_on: Some("2026-12-27"),
    ..BASE
};

const SEXY: Spec = Spec {
    tracks: &[Kick, Snare, Perc, Hat, Bass808],
    parts: &[
        cell(
            Kick,
            two(plus(at(&[0], 100), &[10, 12], 85), at(&[8, 11, 14], 75)),
            LOUD,
            MID,
        ),
        cell(Snare, two(at(&[8], 100), at(&[12], 100)), LOUD, MID),
        Part {
            vary: 50,
            ..part(Perc, at(&[0, 1, 3, 6, 7, 9, 10, 12, 13], 35), MID, GHOST)
        },
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..cell(Hat, two(at(&[0, 3, 6, 14], 100), at(&[0, 3, 6], 100)), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 40 },
    swing: 50,
    degrees: &[0, 0, 3, 5, 7, 10],
};

/// La sexy drill (New York), qui échantillonne du R&B.
pub const SEXY_META: Meta = Meta {
    id: "sexydrill",
    label: "sexy drill",
    tempo: bpm(138, 150, 160),
    specs: &[&SEXY, &crate::world::data::drillvar2::SEXY2],
    missing: "validée à l'écoute ; proche de la New York avec moins d'éléments, c'est le style ; tempo 150 à 158",
    validated_on: Some("2026-12-27"),
    ..BASE
};

const CHICAGO: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 40, 0, 0, 0, 50, 0, 0, 0, 30, 0], LOUD, MID),
        part(Snare, plus(THREE, &[15], 15), LOUD, MID),
        Part {
            fill: Fill::Rolls { most: 3, triplet: true },
            ..part(
                Hat,
                [100, 0, 30, 0, 100, 0, 30, 0, 100, 0, 30, 0, 100, 0, 30, 0],
                MID,
                SOFT,
            )
        },
        Part {
            presence: 60,
            ..part(Perc, at(&[6, 14], 30), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 8, glide: 25 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 1],
};

/// La drill de Chicago (2012).
pub const CHICAGO_META: Meta = Meta {
    id: "chicagodrill",
    label: "drill de Chicago",
    tempo: bpm(120, 135, 160),
    specs: &[&CHICAGO, &crate::world::data::drillvar2::CHICAGO2],
    missing: "validée à l'écoute ; proche de la trap à l'oreille, ce que disent aussi les sources ; 808 lue dans un seul projet",
    validated_on: Some("2026-12-27"),
    ..BASE
};

const AFRODRILL: Spec = Spec {
    tracks: &[Kick, Snare, Perc, Hat, Shaker, Conga, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 30, 0, 0, 0, 40, 0, 0, 0, 30, 0], LOUD, MID),
        cell(Snare, two(THREE, at(&[12], 100)), LOUD, MID),
        Part {
            vary: 40,
            ..part(Perc, at(&[3, 6, 11, 14], 60), MID, SOFT)
        },
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..part(Hat, HAT, MID, SOFT)
        },
        part(Shaker, SHAKER, GHOST, GHOST),
        Part {
            vary: 50,
            ..part(Conga, at(&[7, 9, 13, 15], 40), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0], 100), plus(at(&[8], 80), &[10, 14], 45)),
        len: 4,
        glide: 40,
    },
    swing: 52,
    degrees: &[0, 0, 1, -2, 3, 7],
};

/// La drill ghanéenne (Asakaa) et l'afro-drill.
pub const AFRODRILL_META: Meta = Meta {
    id: "afrodrill",
    label: "afro-drill (Asakaa)",
    tempo: bpm(138, 144, 150),
    specs: &[&AFRODRILL, &crate::world::data::drillvar2::AFRODRILL2],
    missing: "validée à l'écoute ; deux projets lus (Jay Cactus), aucun tuto ghanéen assez vu",
    validated_on: Some("2026-12-27"),
    ..BASE
};
