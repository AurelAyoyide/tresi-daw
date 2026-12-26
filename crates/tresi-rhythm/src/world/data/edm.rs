//! La famille EDM : le kick à chaque temps des grandes scènes ; big room, eurodance, trance, hardstyle, guaracha,
//! funkot.
//!
//! Sources : `MusicRadar`, « How to program trance drums », « Hardstyle kick and reverse bass » ; Attack Magazine,
//! « Beat Dissected » ; `Digital DJ Pool`, « DJ BPM Guide » (big room 126 à 130, trance 136 à 140, hardstyle 150 à 160,
//! eurodance 135 à 145) ; Wikipedia, « Guaracha (electronic music) » (Colombie, toms tribaux) et « Funkot » (Indonésie,
//! 160 à 200). Voir `docs/rythmes/EDM.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, OpenHat, Perc, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, FOUR, GHOST, LOUD, MID, OFFBEATS, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "edm",
    tempo: bpm(126, 128, 132),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/EDM.md",
    bass_name: "Bass",
    validated_on: None,
};

/// La basse entre les kicks.
const OFFBASS: Bass = Bass::Own {
    steps: two(at(&[2, 6, 10, 14], 100), at(&[2, 6, 10, 14], 100)),
    len: 2,
    glide: 0,
};
/// La charleston fermée sans les entre-temps (la place de l'ouverte).
const CLOSED: [u8; 16] = [99, 40, 0, 40, 99, 40, 0, 40, 99, 40, 0, 40, 99, 40, 0, 40];

const BIGROOM: Spec = Spec {
    tracks: &[Kick, Clap, Snare, OpenHat, Hat, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, LOUD),
        part(Clap, BACKBEAT, LOUD, MID),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, at(&[14], 10), MID, SOFT)
        },
        part(OpenHat, OFFBEATS, MID, SOFT),
        part(Hat, CLOSED, SOFT, GHOST),
    ],
    bass: OFFBASS,
    swing: 50,
    degrees: &[0, 0, 0, 7],
};

/// L'EDM et la big room.
pub const BIGROOM_META: Meta = Meta {
    id: "bigroom",
    label: "EDM, big room",
    specs: &[&BIGROOM],
    ..BASE
};

const EURODANCE: Spec = Spec {
    tracks: &[Kick, Snare, OpenHat, Hat, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Snare, plus(BACKBEAT, &[15], 20), LOUD, SOFT),
        part(OpenHat, OFFBEATS, MID, SOFT),
        part(Hat, CLOSED, SOFT, GHOST),
    ],
    bass: OFFBASS,
    swing: 50,
    degrees: &[0, 0, 12, 7, 5],
};

/// L'eurodance (années 90).
pub const EURODANCE_META: Meta = Meta {
    id: "eurodance",
    label: "eurodance",
    tempo: bpm(132, 138, 145),
    specs: &[&EURODANCE],
    ..BASE
};

const TRANCE: Spec = Spec {
    tracks: &[Kick, Clap, OpenHat, Hat, Perc, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, LOUD),
        part(Clap, BACKBEAT, MID, SOFT),
        part(OpenHat, OFFBEATS, MID, SOFT),
        part(Hat, CLOSED, SOFT, GHOST),
        Part {
            presence: 50,
            vary: 50,
            ..part(Perc, at(&[3, 11, 15], 35), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(
            [0, 0, 90, 90, 0, 0, 90, 90, 0, 0, 90, 90, 0, 0, 90, 90],
            [0, 0, 90, 90, 0, 0, 90, 90, 0, 0, 90, 90, 0, 0, 90, 90],
        ),
        len: 1,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 0, 0, 12],
};

/// La trance.
pub const TRANCE_META: Meta = Meta {
    id: "trance",
    label: "trance",
    tempo: bpm(134, 138, 142),
    specs: &[&TRANCE],
    ..BASE
};

const HARDSTYLE: Spec = Spec {
    tracks: &[Kick, Clap, OpenHat, Snare, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, LOUD),
        part(Clap, BACKBEAT, LOUD, MID),
        part(OpenHat, OFFBEATS, MID, SOFT),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, at(&[13, 15], 20), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(
            at(&[2, 3, 6, 7, 10, 11, 14, 15], 100),
            at(&[2, 3, 6, 7, 10, 11, 14, 15], 100),
        ),
        len: 1,
        glide: 0,
    },
    swing: 50,
    degrees: &[0],
};

/// Le hardstyle (Pays-Bas), sa basse inversée entre les kicks.
pub const HARDSTYLE_META: Meta = Meta {
    id: "hardstyle",
    label: "hardstyle",
    tempo: bpm(148, 152, 160),
    specs: &[&HARDSTYLE],
    ..BASE
};

const GUARACHA: Spec = Spec {
    tracks: &[Kick, Clap, Tom, Conga, OpenHat, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, LOUD),
        part(Clap, BACKBEAT, LOUD, MID),
        Part {
            vary: 50,
            ..part(Tom, at(&[3, 6, 7, 11, 13, 14], 55), MID, SOFT)
        },
        Part {
            vary: 50,
            ..part(Conga, at(&[2, 5, 10, 15], 50), MID, SOFT)
        },
        part(OpenHat, at(&[2, 10], 80), MID, SOFT),
    ],
    bass: OFFBASS,
    swing: 50,
    degrees: &[0, 0, 7],
};

/// La guaracha et l'aleteo (Colombie).
pub const GUARACHA_META: Meta = Meta {
    id: "guaracha",
    label: "guaracha, aleteo",
    tempo: bpm(126, 130, 134),
    specs: &[&GUARACHA],
    ..BASE
};

const FUNKOT: Spec = Spec {
    tracks: &[Kick, Snare, OpenHat, Hat, Tom, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Snare, plus(at(&[4, 12], 70), &[7, 15], 40), MID, SOFT),
        part(OpenHat, OFFBEATS, MID, SOFT),
        part(Hat, CLOSED, SOFT, GHOST),
        Part {
            vary: 60,
            ..part(Tom, at(&[3, 9, 11, 13], 50), MID, SOFT)
        },
    ],
    bass: OFFBASS,
    swing: 50,
    degrees: &[0, 0, 7, 12],
};

/// Le funkot (Indonésie).
pub const FUNKOT_META: Meta = Meta {
    id: "funkot",
    label: "funkot",
    tempo: bpm(160, 175, 190),
    specs: &[&FUNKOT],
    ..BASE
};
