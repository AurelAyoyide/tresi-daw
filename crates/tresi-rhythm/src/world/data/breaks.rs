//! Les breaks et les cousins du garage : breakbeat et big beat, breakcore, speed garage et bassline, Philly club.
//!
//! Sources : `MusicRadar`, « How to program breakbeats » et « Speed garage and bassline » ; Attack Magazine, « Beat
//! Dissected » ; Wikipedia, « Breakcore » (breaks découpés à 160 à 200 BPM) et « Philly club ». Voir
//! `docs/rythmes/BREAKS.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Rim, Shaker, Snare};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, FOUR, GHOST, LOUD, MID, OFFBEATS, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "breaks",
    tempo: bpm(125, 132, 140),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/BREAKS.md",
    bass_name: "Bass",
    validated_on: None,
};

const BREAKBEAT: Spec = Spec {
    tracks: &[Kick, Snare, Hat, OpenHat, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0],
                [100, 0, 40, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 30, 0, 0],
            ),
            LOUD,
            MID,
        ),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(BACKBEAT, &[7, 9, 15], 25), LOUD, GHOST)
        },
        part(Hat, plus(plus(EIGHTHS, &[3, 11], 30), &[14], 0), MID, SOFT),
        Part {
            presence: 60,
            ..part(OpenHat, at(&[14], 60), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 0 },
    swing: 54,
    degrees: &[0, 0, 7, 5, 3],
};

/// Le breakbeat et le big beat.
pub const BREAKBEAT_META: Meta = Meta {
    id: "breakbeat",
    label: "breakbeat, big beat",
    specs: &[&BREAKBEAT],
    ..BASE
};

const BREAKCORE: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Bass808],
    parts: &[
        Part {
            vary: 80,
            ..part(
                Kick,
                [100, 0, 50, 0, 0, 30, 0, 40, 0, 0, 70, 30, 0, 40, 0, 0],
                LOUD,
                MID,
            )
        },
        Part {
            vary: 80,
            fill: Fill::Rolls {
                most: 3,
                triplet: false,
            },
            ..part(Snare, plus(BACKBEAT, &[3, 7, 9, 11, 15], 40), LOUD, GHOST)
        },
        part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 50), MID, GHOST),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 1, 6],
};

/// Le breakcore.
pub const BREAKCORE_META: Meta = Meta {
    id: "breakcore",
    label: "breakcore",
    tempo: bpm(160, 180, 200),
    specs: &[&BREAKCORE],
    ..BASE
};

const SPEED: Spec = Spec {
    tracks: &[Kick, Snare, Hat, OpenHat, Shaker, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Snare, plus(BACKBEAT, &[15], 15), LOUD, SOFT),
        part(Hat, at(&[3, 7, 11, 15], 60), SOFT, GHOST),
        part(OpenHat, OFFBEATS, MID, SOFT),
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: Bass::Own {
        steps: two(
            [0, 0, 90, 0, 0, 0, 90, 40, 0, 0, 90, 0, 0, 40, 90, 0],
            [0, 0, 90, 40, 0, 0, 90, 0, 0, 0, 90, 40, 0, 0, 90, 40],
        ),
        len: 1,
        glide: 30,
    },
    swing: 58,
    degrees: &[0, 0, 12, 7, 5],
};

/// Le speed garage et la bassline (Royaume-Uni).
pub const SPEED_META: Meta = Meta {
    id: "speedgarage",
    label: "speed garage, bassline",
    tempo: bpm(130, 136, 142),
    specs: &[&SPEED],
    ..BASE
};

const PHILLY: Spec = Spec {
    tracks: &[Kick, Clap, Rim, Hat, Bass808],
    parts: &[
        part(
            Kick,
            [100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 60, 0, 0, 70, 50],
            LOUD,
            MID,
        ),
        part(Clap, plus(BACKBEAT, &[7], 30), LOUD, MID),
        Part {
            vary: 60,
            ..part(Rim, at(&[2, 6, 10, 13], 40), MID, GHOST)
        },
        part(Hat, at(&[2, 6, 10, 14], 100), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 7],
};

/// Le Philly club.
pub const PHILLY_META: Meta = Meta {
    id: "phillyclub",
    label: "Philly club",
    tempo: bpm(128, 134, 140),
    specs: &[&PHILLY],
    bass_name: "808",
    validated_on: None,
    ..BASE
};
