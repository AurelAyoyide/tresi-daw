//! La famille house et techno : le kick à chaque temps, le clap sur le 2 et le 4, la charleston ouverte entre les
//! temps.
//!
//! Sources : `MusicRadar`, « How to program a house beat » et « How to program a techno beat » ; Attack Magazine,
//! « Beat Dissected » (house, tech house, techno) ; Roland, « The 909 » : 118 à 128 BPM pour la house, 125 à 140 pour la
//! techno, la charleston fermée en doubles croches, un léger swing en deep house. Voir `docs/rythmes/HOUSE.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker, Snare, Tom};
use crate::world::data::afrohouse2;
use crate::world::data::grid::{BACKBEAT, FOUR, GHOST, LOUD, MID, OFFBEATS, SHAKER, SOFT, at, plus};
use crate::world::data::techhouse2;
use crate::world::data::{house2, house3};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "house",
    tempo: bpm(118, 124, 130),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/HOUSE.md",
    bass_name: "Bass",
    validated_on: None,
};

/// La basse de la house : entre les kicks.
const OFFBASS: Bass = Bass::Own {
    steps: two(at(&[2, 6, 10, 14], 90), plus(at(&[2, 6, 10], 90), &[13, 15], 40)),
    len: 2,
    glide: 0,
};
/// La charleston fermée : les doubles croches, douces, sauf entre les temps où joue l'ouverte (une charleston ne
/// s'ouvre pas et ne se ferme pas au même instant).
const SIXTEENTHS: [u8; 16] = [99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45];

const HOUSE: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Snare, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Clap, BACKBEAT, LOUD, MID),
        part(Hat, SIXTEENTHS, SOFT, GHOST),
        part(OpenHat, OFFBEATS, MID, SOFT),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, at(&[15], 10), MID, SOFT)
        },
    ],
    bass: OFFBASS,
    swing: 52,
    degrees: &[0, 0, 7, 12, 5],
};

/// La house (Chicago).
pub const HOUSE_META: Meta = Meta {
    id: "house",
    label: "house",
    tempo: bpm(118, 121, 130),
    specs: &[
        &HOUSE,
        &house2::BASE,
        &house3::BASE,
        &crate::world::data::club4::HOUSE_BASE,
    ],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

const DEEP: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Shaker, Bass808],
    parts: &[
        part(Kick, FOUR, MID, SOFT),
        part(Clap, plus(BACKBEAT, &[15], 15), MID, SOFT),
        part(Hat, plus(at(&[6, 14], 99), &[2, 10], 50), SOFT, GHOST),
        Part {
            presence: 70,
            ..part(OpenHat, at(&[2, 10], 50), SOFT, GHOST)
        },
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: OFFBASS,
    swing: 57,
    degrees: &[0, 0, 7, 3, 10],
};

/// La deep house (Chicago, New York).
pub const DEEP_META: Meta = Meta {
    id: "deephouse",
    label: "deep house",
    tempo: bpm(115, 121, 125),
    specs: &[&DEEP],
    ..BASE
};

const AFROHOUSE: Spec = Spec {
    tracks: &[Kick, Clap, Shaker, Conga, Tom, OpenHat, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Clap, plus(at(&[12], 100), &[4], 60), MID, SOFT),
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            vary: 50,
            ..part(Conga, at(&[3, 6, 7, 11, 13, 15], 50), MID, SOFT)
        },
        Part {
            vary: 50,
            presence: 70,
            ..part(Tom, at(&[5, 10, 14], 40), MID, SOFT)
        },
        part(OpenHat, OFFBEATS, SOFT, GHOST),
    ],
    bass: OFFBASS,
    swing: 54,
    degrees: &[0, 0, 7, 3, 5],
};

/// L'afro house (Afrique du Sud, Europe).
pub const AFROHOUSE_META: Meta = Meta {
    id: "afrohouse",
    label: "afro house",
    tempo: bpm(118, 120, 126),
    specs: &[&AFROHOUSE, &afrohouse2::BASE, &afrohouse2::BASE],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

const TECH: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Rim, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Clap, BACKBEAT, LOUD, MID),
        part(Hat, SIXTEENTHS, SOFT, GHOST),
        part(OpenHat, OFFBEATS, MID, SOFT),
        Part {
            vary: 50,
            ..part(Rim, at(&[3, 7, 9, 11, 15], 40), MID, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(
            [0, 0, 90, 40, 0, 0, 90, 0, 0, 0, 90, 40, 0, 0, 90, 0],
            [0, 0, 90, 0, 0, 40, 90, 0, 0, 0, 90, 40, 0, 0, 60, 40],
        ),
        len: 1,
        glide: 0,
    },
    swing: 54,
    degrees: &[0, 0, 0, 7, 12],
};

/// La tech house.
pub const TECH_META: Meta = Meta {
    id: "techhouse",
    label: "tech house",
    tempo: bpm(122, 125, 130),
    specs: &[
        &TECH,
        &techhouse2::BASE,
        &house3::TECH_BASE,
        &crate::world::data::club4::TECH_BASE,
    ],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

const TECHNO: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Rim, Tom],
    parts: &[
        part(Kick, FOUR, LOUD, LOUD),
        Part {
            presence: 60,
            ..part(Clap, BACKBEAT, MID, SOFT)
        },
        part(Hat, SIXTEENTHS, SOFT, GHOST),
        part(OpenHat, OFFBEATS, MID, SOFT),
        Part {
            vary: 60,
            ..part(Rim, at(&[1, 3, 6, 9, 11, 14], 40), MID, GHOST)
        },
        Part {
            presence: 50,
            vary: 60,
            ..part(Tom, at(&[3, 7, 11, 15], 30), MID, SOFT)
        },
    ],
    bass: Bass::None,
    swing: 50,
    degrees: &[0],
};

/// La techno (Detroit, Berlin).
pub const TECHNO_META: Meta = Meta {
    id: "techno",
    label: "techno",
    tempo: bpm(125, 132, 140),
    specs: &[&TECHNO],
    ..BASE
};

const DISCO: Spec = Spec {
    tracks: &[Kick, Snare, Hat, OpenHat, Shaker, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Snare, plus(BACKBEAT, &[7, 15], 15), LOUD, SOFT),
        part(
            Hat,
            plus(at(&[0, 4, 8, 12], 99), &[1, 3, 5, 9, 11, 13], 30),
            SOFT,
            GHOST,
        ),
        part(OpenHat, OFFBEATS, MID, SOFT),
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: Bass::Own {
        steps: two(
            at(&[0, 2, 4, 6, 8, 10, 12, 14], 90),
            plus(at(&[0, 2, 4, 6, 8, 10, 12], 90), &[13, 15], 50),
        ),
        len: 1,
        glide: 0,
    },
    swing: 52,
    degrees: &[0, 12, 0, 12, 7],
};

/// Le disco et le nu-disco.
pub const DISCO_META: Meta = Meta {
    id: "disco",
    label: "disco",
    tempo: bpm(110, 118, 126),
    specs: &[&DISCO],
    ..BASE
};
