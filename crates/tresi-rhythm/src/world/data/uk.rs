//! La famille britannique : UK garage et 2-step, grime, dubstep, drum and bass, jungle, UK funky.
//!
//! Sources : `MusicRadar`, « How to program a UK garage beat », « How to make dubstep », « Drum and bass beat
//! basics » ; Attack Magazine, « Beat Dissected: 2-step » ; Red Bull Music Academy, « Grime: a history » : le 2-step
//! saute le kick du 2 et du 4 et swingue fort (130 à 136 BPM), le grime et le dubstep jouent à 140 avec la snare sur le
//! 3, la drum and bass à 170-176 avec un kick sur le 1 et le « et » du 3. Voir `docs/rythmes/ROYAUME-UNI.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Rim, Snare, Tom};
use crate::world::data::dnb2;
use crate::world::data::grid::{BACKBEAT, EIGHTHS, FOUR, GHOST, LOUD, MID, SOFT, THREE, at, plus};
use crate::world::data::{uk3, ukgarage2};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "royaume-uni",
    tempo: bpm(130, 134, 138),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/ROYAUME-UNI.md",
    bass_name: "Bass",
    validated_on: None,
};

const GARAGE: Spec = Spec {
    tracks: &[Kick, Clap, Snare, OpenHat, Hat, Rim, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 20],
                [100, 40, 0, 0, 0, 0, 20, 0, 0, 0, 80, 30, 0, 0, 0, 0],
            ),
            LOUD,
            MID,
        ),
        part(Clap, BACKBEAT, LOUD, MID),
        part(Snare, at(&[7, 9], 45), SOFT, GHOST),
        part(OpenHat, at(&[2, 6, 10, 14], 100), MID, SOFT),
        part(Hat, plus(at(&[3, 7, 11, 15], 99), &[1, 5], 25), SOFT, GHOST),
        Part {
            vary: 50,
            ..part(Rim, at(&[1, 9, 13], 35), MID, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 10 },
    swing: 58,
    degrees: &[0, 0, 7, 5, 10],
};

/// Le UK garage en 2-step.
pub const GARAGE_META: Meta = Meta {
    id: "ukgarage",
    label: "UK garage (2-step)",
    tempo: bpm(130, 132, 138),
    specs: &[
        &GARAGE,
        &ukgarage2::BASE,
        &uk3::GARAGE_BASE,
        &crate::world::data::club4::GARAGE_BASE,
    ],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

const GRIME: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Clap, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 30, 0, 0, 0, 50, 0, 0, 0, 25, 0], LOUD, MID),
        part(Snare, THREE, LOUD, MID),
        Part {
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, plus(EIGHTHS, &[3, 11], 25), MID, SOFT)
        },
        Part {
            presence: 50,
            ..part(Clap, at(&[8], 60), LOUD, MID)
        },
    ],
    bass: Bass::OnKicks { most: 8, glide: 20 },
    swing: 50,
    degrees: &[0, 0, 1, -2, 3],
};

/// Le grime (Londres).
pub const GRIME_META: Meta = Meta {
    id: "grime",
    label: "grime",
    tempo: bpm(136, 140, 144),
    feel: Feel::HalfTime,
    specs: &[&GRIME],
    bass_name: "808",
    validated_on: None,
    ..BASE
};

const DUBSTEP: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Tom, Bass808],
    parts: &[
        part(Kick, plus(at(&[0], 100), &[10, 14], 30), LOUD, MID),
        part(Snare, THREE, LOUD, MID),
        part(Hat, plus(at(&[2, 6, 10, 14], 99), &[4, 12], 40), SOFT, GHOST),
        Part {
            presence: 40,
            vary: 60,
            ..part(Tom, at(&[13, 14, 15], 30), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 6, 10], 80), plus(at(&[0, 3, 6], 80), &[12, 14], 50)),
        len: 3,
        glide: 30,
    },
    swing: 54,
    degrees: &[0, 0, 1, 3, -2],
};

/// Le dubstep des origines (Croydon, 2005).
pub const DUBSTEP_META: Meta = Meta {
    id: "dubstep",
    label: "dubstep",
    tempo: bpm(138, 140, 142),
    feel: Feel::HalfTime,
    specs: &[&DUBSTEP],
    ..BASE
};

const DNB: Spec = Spec {
    tracks: &[Kick, Snare, Hat, OpenHat, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0],
                [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 60, 0, 0, 30, 0, 0],
            ),
            LOUD,
            MID,
        ),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(BACKBEAT, &[7, 9, 15], 15), LOUD, GHOST)
        },
        part(Hat, plus(plus(EIGHTHS, &[3, 7, 11, 15], 20), &[14], 0), MID, SOFT),
        Part {
            presence: 50,
            ..part(OpenHat, at(&[14], 40), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 10, glide: 20 },
    swing: 50,
    degrees: &[0, 0, 5, 7, -2],
};

/// La drum and bass.
pub const DNB_META: Meta = Meta {
    id: "dnb",
    label: "drum and bass",
    tempo: bpm(165, 174, 178),
    specs: &[&DNB, &dnb2::BASE, &uk3::DNB_BASE, &crate::world::data::club4::DNB_BASE],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

const JUNGLE: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Rim, Bass808],
    parts: &[
        part(Kick, [100, 0, 30, 0, 0, 0, 0, 0, 0, 0, 80, 30, 0, 0, 0, 0], LOUD, MID),
        part(Snare, plus(BACKBEAT, &[7, 9, 13, 15], 35), LOUD, GHOST),
        part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 35), SOFT, GHOST),
        Part {
            vary: 60,
            ..part(Rim, at(&[6, 14], 30), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 10], 90), plus(at(&[0], 90), &[6, 10, 14], 50)),
        len: 6,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 0, 5, 7],
};

/// La jungle (Londres, 1993).
pub const JUNGLE_META: Meta = Meta {
    id: "jungle",
    label: "jungle",
    tempo: bpm(155, 165, 175),
    specs: &[&JUNGLE],
    ..BASE
};

const FUNKY: Spec = Spec {
    tracks: &[Kick, Clap, Rim, Tom, Hat, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Clap, BACKBEAT, MID, SOFT),
        Part {
            vary: 50,
            ..part(Rim, at(&[3, 6, 10, 13], 60), MID, GHOST)
        },
        Part {
            vary: 50,
            ..part(Tom, at(&[5, 7, 11, 15], 40), MID, SOFT)
        },
        part(Hat, at(&[2, 6, 10, 14], 100), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 56,
    degrees: &[0, 0, 7, 10],
};

/// Le UK funky (Londres, 2008).
pub const FUNKY_META: Meta = Meta {
    id: "ukfunky",
    label: "UK funky",
    tempo: bpm(126, 130, 134),
    specs: &[&FUNKY],
    ..BASE
};
