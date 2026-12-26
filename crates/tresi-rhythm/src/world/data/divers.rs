//! Les autres moteurs régionaux et la pop : cumbia, cumbia villera, singeli, pop, K-pop, Miami bass.
//!
//! Sources : Wikipedia, « Cumbia » (deux temps, la güira ou le guache en « ch-chk-chk », la tumbadora sur le contretemps,
//! 80 à 120 BPM) et « Cumbia villera » (Buenos Aires, plus électronique) ; Wikipedia et `The Guardian` sur le singeli
//! (Dar es Salaam, 160 à 200 BPM) ; `MusicRadar`, « How to program a pop beat » ; Wikipedia, « Miami bass » (808, kick
//! syncopé, 125 à 140 BPM). Voir `docs/rythmes/DIVERS.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "divers",
    tempo: bpm(90, 98, 110),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/DIVERS.md",
    bass_name: "Bass",
    validated_on: None,
};

/// La güira de la cumbia : une croche, puis deux doubles croches.
const GUIRA: [u8; 16] = [100, 0, 99, 99, 100, 0, 99, 99, 100, 0, 99, 99, 100, 0, 99, 99];

const CUMBIA: Spec = Spec {
    tracks: &[Kick, Shaker, Conga, Rim, Bass808],
    parts: &[
        part(Kick, at(&[0, 8], 100), LOUD, MID),
        part(Shaker, GUIRA, MID, GHOST),
        part(Conga, plus(at(&[4, 12], 100), &[6, 14], 50), MID, SOFT),
        Part {
            vary: 50,
            ..part(Rim, at(&[7, 15], 40), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 6, 8], 90), at(&[0, 8, 12], 90)),
        len: 2,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 7, 0, 7, 5],
};

/// La cumbia colombienne.
pub const CUMBIA_META: Meta = Meta {
    id: "cumbia",
    label: "cumbia",
    specs: &[&CUMBIA],
    ..BASE
};

const VILLERA: Spec = Spec {
    tracks: &[Kick, Snare, Shaker, Tom, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[6, 14], 40), LOUD, MID),
        part(Snare, plus(at(&[4, 12], 90), &[7, 15], 30), LOUD, SOFT),
        part(Shaker, GUIRA, MID, GHOST),
        Part {
            vary: 50,
            ..part(Tom, at(&[3, 10, 13], 40), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 50,
    degrees: &[0, 7, 0, 5],
};

/// La cumbia villera, sonidera et rebajada.
pub const VILLERA_META: Meta = Meta {
    id: "villera",
    label: "cumbia villera, sonidera",
    tempo: bpm(85, 96, 108),
    specs: &[&VILLERA],
    ..BASE
};

const SINGELI: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Tom, Bass808],
    parts: &[
        part(
            Kick,
            [100, 0, 0, 0, 100, 0, 0, 40, 100, 0, 0, 0, 100, 0, 30, 0],
            LOUD,
            MID,
        ),
        part(Snare, plus(at(&[4, 12], 80), &[2, 10, 15], 40), MID, SOFT),
        part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 60), MID, GHOST),
        Part {
            vary: 70,
            ..part(Tom, at(&[3, 6, 9, 11, 14], 45), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 2, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 7],
};

/// Le singeli (Dar es Salaam).
pub const SINGELI_META: Meta = Meta {
    id: "singeli",
    label: "singeli",
    tempo: bpm(160, 180, 200),
    specs: &[&SINGELI],
    ..BASE
};

const POP: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 0, 0, 100, 0, 40, 0, 0, 0, 0, 0],
                [100, 0, 0, 0, 0, 0, 0, 30, 100, 0, 50, 0, 0, 0, 0, 0],
            ),
            LOUD,
            MID,
        ),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, BACKBEAT, LOUD, MID)
        },
        Part {
            presence: 60,
            ..part(Clap, BACKBEAT, MID, SOFT)
        },
        part(Hat, plus(EIGHTHS, &[7, 15], 20), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 7, 5, 9],
};

/// La pop et la pop-rock (contretemps droit).
pub const POP_META: Meta = Meta {
    id: "pop",
    label: "pop",
    tempo: bpm(96, 112, 128),
    specs: &[&POP],
    ..BASE
};

const KPOP: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, OpenHat, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 50, 0, 100, 0, 40, 0, 0, 0, 30, 0], LOUD, MID),
        part(Snare, BACKBEAT, LOUD, MID),
        part(Clap, at(&[4, 12], 80), LOUD, MID),
        Part {
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, plus(plus(EIGHTHS, &[3, 11], 30), &[14], 0), MID, SOFT)
        },
        Part {
            presence: 50,
            ..part(OpenHat, at(&[14], 60), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 20 },
    swing: 50,
    degrees: &[0, 0, 7, 5, 3],
};

/// La K-pop dansante.
pub const KPOP_META: Meta = Meta {
    id: "kpop",
    label: "K-pop dansante",
    tempo: bpm(100, 120, 135),
    specs: &[&KPOP],
    bass_name: "808",
    validated_on: None,
    ..BASE
};

const MIAMI: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 60, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 40, 0], LOUD, MID),
        part(Snare, BACKBEAT, LOUD, MID),
        part(Clap, at(&[4, 12], 70), LOUD, MID),
        part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 70), MID, GHOST),
    ],
    bass: Bass::OnKicks { most: 8, glide: 15 },
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// La Miami bass.
pub const MIAMI_META: Meta = Meta {
    id: "miamibass",
    label: "Miami bass",
    tempo: bpm(125, 132, 140),
    specs: &[&MIAMI],
    bass_name: "808",
    validated_on: None,
    ..BASE
};
