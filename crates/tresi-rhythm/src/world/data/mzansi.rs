//! Les styles d'Afrique du Sud : amapiano (le log drum, une basse jouée comme une percussion), private school, bacardi,
//! 3-step, gqom, kwaito.
//!
//! Sources : `Splice`, « What is amapiano music? » (Kooldrink) ; `Roland`, « Creating amapiano tracks » ; `RouteNote`,
//! « How to make an amapiano beat » : 108 à 118 BPM, shaker continu en doubles croches, kick rare, log drum qui
//! change d'une mesure à l'autre, roulements de fin de phrase ; Wikipedia, « Gqom » (120 à 128 BPM, kick cassé,
//! toms) ; le kwaito, une house ralentie. Voir `docs/rythmes/AFRIQUE-DU-SUD.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, OFFBEATS, SHAKER, SOFT, at, plus};
use crate::world::data::{gqom2, gqom3};
use crate::world::data::{threestep2, threestep3};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "afrique du sud",
    tempo: bpm(108, 113, 118),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/AFRIQUE-DU-SUD.md",
    bass_name: "Log drum",
    validated_on: None,
};

/// Le log drum : des coups syncopés (0, 3, 7, 10, 13 selon audio.com), qui changent d'une mesure à l'autre.
const LOG: Bass = Bass::Own {
    steps: two(
        [75, 0, 0, 65, 0, 0, 0, 60, 0, 0, 65, 0, 0, 55, 0, 0],
        [65, 0, 0, 60, 0, 40, 0, 55, 0, 0, 60, 0, 0, 50, 0, 35],
    ),
    len: 2,
    glide: 20,
};

const AMAPIANO: Spec = Spec {
    tracks: &[Kick, Clap, Rim, Conga, Shaker, OpenHat, Snare, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Clap, plus(at(&[12], 100), &[4], 45), MID, SOFT),
        Part {
            vary: 50,
            ..part(Rim, at(&[3, 6, 10, 14], 55), MID, GHOST)
        },
        Part {
            vary: 40,
            ..part(Conga, at(&[4, 7, 10, 12], 70), MID, SOFT)
        },
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            presence: 70,
            ..part(OpenHat, at(&[2, 6, 10, 14], 70), MID, SOFT)
        },
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, at(&[14], 15), MID, SOFT)
        },
    ],
    bass: LOG,
    swing: 54,
    degrees: &[0, 0, 7, 3, 5, 12],
};

/// L'amapiano (Afrique du Sud).
pub const AMAPIANO_META: Meta = Meta {
    id: "amapiano",
    label: "amapiano",
    specs: &[&AMAPIANO, &crate::world::data::mzansi2::AMAPIANO2],
    missing: "écoute de l'utilisateur ; version 2 : deux projets lus et Kooldrink ; le log drum n'est pas lu",
    ..BASE
};

/// Le private school : l'amapiano doux et jazzy, peu de log drum, plus de rim et de shaker.
const PRIVATE: Spec = Spec {
    tracks: &[Kick, Rim, Shaker, Hat, Bass808],
    parts: &[
        part(Kick, plus(at(&[0], 100), &[8], 50), MID, SOFT),
        part(Rim, at(&[3, 6, 10, 12, 15], 55), MID, GHOST),
        part(Shaker, SHAKER, SOFT, GHOST),
        part(Hat, at(&[2, 6, 10, 14], 80), SOFT, GHOST),
    ],
    bass: Bass::Own {
        steps: two(
            [60, 0, 0, 0, 0, 0, 40, 0, 0, 0, 50, 0, 0, 0, 0, 0],
            [50, 0, 0, 40, 0, 0, 0, 0, 0, 0, 50, 0, 0, 0, 35, 0],
        ),
        len: 3,
        glide: 20,
    },
    swing: 56,
    degrees: &[0, 0, 7, 4, 9],
};

/// Le private school piano (Afrique du Sud).
pub const PRIVATE_META: Meta = Meta {
    id: "privateschool",
    label: "private school",
    tempo: bpm(106, 112, 116),
    specs: &[&PRIVATE],
    ..BASE
};

/// Le bacardi : la house de Pretoria, kick à chaque temps, plus rapide, log drum court.
const BACARDI: Spec = Spec {
    tracks: &[Kick, Clap, Shaker, Tom, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            vary: 50,
            ..part(Tom, at(&[3, 6, 11, 14], 50), MID, SOFT)
        },
    ],
    bass: LOG,
    swing: 52,
    degrees: &[0, 0, 7, 12],
};

/// Le bacardi (Pretoria).
pub const BACARDI_META: Meta = Meta {
    id: "bacardi",
    label: "bacardi",
    tempo: bpm(112, 118, 124),
    specs: &[&BACARDI],
    ..BASE
};

/// Le 3-step : un kick groupé par trois doubles croches pointées (pas 0, 6, 12 puis 2, 8, 14).
const THREESTEP: Spec = Spec {
    tracks: &[Kick, Clap, Shaker, Conga, Bass808],
    parts: &[
        cell(
            Kick,
            two(at(&[0, 6, 12], 100), plus(at(&[2, 8, 14], 100), &[4], 20)),
            LOUD,
            MID,
        ),
        part(Clap, at(&[4, 12], 80), MID, SOFT),
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            vary: 50,
            ..part(Conga, at(&[3, 9, 15], 45), MID, SOFT)
        },
    ],
    bass: LOG,
    swing: 54,
    degrees: &[0, 0, 7, 3],
};

/// Le 3-step (Afrique du Sud).
pub const THREESTEP_META: Meta = Meta {
    id: "threestep",
    label: "3-step",
    tempo: bpm(110, 118, 122),
    specs: &[&THREESTEP, &threestep2::BASE, &threestep3::BASE],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

/// Le gqom : pas de kick à chaque temps, un kick cassé et des toms en 3 + 3 + 2, presque pas de clap.
const GQOM: Spec = Spec {
    tracks: &[Kick, Tom, Clap, Shaker, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 55, 0, 0, 65, 0, 0, 0, 50, 0, 40, 0, 0, 0], LOUD, MID),
        part(Tom, plus(at(&[0, 3, 6], 90), &[10, 13], 55), LOUD, MID),
        Part {
            presence: 60,
            ..part(Clap, at(&[12], 50), MID, SOFT)
        },
        part(Shaker, at(&[2, 6, 10, 14], 99), SOFT, GHOST),
    ],
    bass: Bass::OnKicks { most: 3, glide: 0 },
    swing: 50,
    degrees: &[0, 0, -2],
};

/// Le gqom (Durban).
pub const GQOM_META: Meta = Meta {
    id: "gqom",
    label: "gqom",
    tempo: bpm(118, 126, 134),
    specs: &[&GQOM, &gqom2::BASE, &gqom3::BASE, &crate::world::data::sons4::GQOM_BASE],
    bass_name: "Bass",
    validated_on: None,
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

/// Le kwaito : une house ralentie, kick à chaque temps, clap sur le 2 et le 4, charleston ouverte entre les temps.
const KWAITO: Spec = Spec {
    tracks: &[Kick, Clap, OpenHat, Shaker, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Clap, plus(at(&[4, 12], 100), &[15], 20), LOUD, MID),
        part(OpenHat, OFFBEATS, MID, SOFT),
        Part {
            presence: 70,
            ..part(Shaker, SHAKER, SOFT, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 6, 10], 70), at(&[0, 3, 10, 14], 60)),
        len: 2,
        glide: 0,
    },
    swing: 52,
    degrees: &[0, 0, 7, 5],
};

/// Le kwaito (Afrique du Sud).
pub const KWAITO_META: Meta = Meta {
    id: "kwaito",
    label: "kwaito",
    tempo: bpm(98, 108, 116),
    specs: &[&KWAITO],
    bass_name: "Bass",
    validated_on: None,
    ..BASE
};
