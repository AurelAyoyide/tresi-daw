//! Le reste du rap : crunk, hyphy, Detroit et Flint, lo-fi, R&B des années 2000.
//!
//! Sources : Wikipedia, « Crunk » (Lil Jon, 70 à 80 BPM, 808 et claps appuyés) et « Hyphy » (Bay Area, 95 à 105,
//! kick qui rebondit) ; `MusicRadar`, « How to make lo-fi hip hop » (swing fort, kick et snare ronds, 70 à 90 BPM) ;
//! les deux MIDI « Flint Type » de Proof en local (trop peu pour une mesure) et des guides croisés pour Detroit (kick
//! très syncopé, clap sur le 3, tempo vif) ; le R&B des années 2000 (Timbaland, Darkchild : kick en doubles croches,
//! rim, swing). Voir `docs/rythmes/RAP-SUD.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SHAKER, SOFT, THREE, at, plus};
use crate::world::data::hyphy2;
use crate::world::data::{crunk2, crunk3};
use crate::world::data::{lofi2, lofi3};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "rap",
    tempo: bpm(70, 76, 84),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/RAP-SUD.md",
    bass_name: "808",
    validated_on: None,
};

const CRUNK: Spec = Spec {
    tracks: &[Kick, Clap, Snare, Hat, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 90, 0, 0, 0, 40, 0], LOUD, LOUD),
        part(Clap, BACKBEAT, LOUD, LOUD),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(BACKBEAT, &[15], 20), LOUD, MID)
        },
        part(Hat, plus(EIGHTHS, &[3, 11], 30), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 8, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 1, 3],
};

/// Le crunk (Atlanta, Memphis, années 2000).
pub const CRUNK_META: Meta = Meta {
    id: "crunk",
    label: "crunk",
    tempo: bpm(70, 102, 110),
    specs: &[
        &CRUNK,
        &crunk2::BASE,
        &crunk3::BASE,
        &crate::world::data::sons4::CRUNK_BASE,
    ],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

const HYPHY: Spec = Spec {
    tracks: &[Kick, Clap, Snare, Hat, Perc, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 50, 0, 0, 70, 0, 0, 0, 80, 0, 0, 40, 0, 0], LOUD, MID),
        part(Clap, BACKBEAT, LOUD, MID),
        Part {
            presence: 60,
            ..part(Snare, at(&[7, 15], 40), MID, SOFT)
        },
        part(Hat, plus(EIGHTHS, &[1, 5, 9, 13], 30), MID, SOFT),
        Part {
            presence: 60,
            vary: 50,
            ..part(Perc, at(&[3, 11], 40), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 20 },
    swing: 52,
    degrees: &[0, 0, 7, 5, 10],
};

/// Le hyphy (Bay Area, 2004-2008), rangé avec la West Coast.
pub const HYPHY_META: Meta = Meta {
    id: "hyphy",
    label: "West Coast hyphy (Bay Area)",
    family: "rap 2000",
    tempo: bpm(95, 101, 108),
    specs: &[
        &HYPHY,
        &hyphy2::FEDERATION,
        &hyphy2::FEDERATION,
        &crate::world::data::hyphy2::FEDERATION,
    ],
    missing: "écoute de la version avec une forme (la version d'avant est validée)",
    doc: "docs/rythmes/RAP-2000.md",
    validated_on: None,
    ..BASE
};

const FLINT: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 60, 0, 0, 60, 0, 0, 0, 70, 0, 0, 50, 0, 0],
                [100, 0, 40, 0, 0, 60, 0, 0, 0, 50, 0, 70, 0, 0, 50, 0],
            ),
            LOUD,
            MID,
        ),
        part(Clap, THREE, LOUD, MID),
        Part {
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, plus(EIGHTHS, &[3, 11], 30), MID, SOFT)
        },
        Part {
            presence: 40,
            ..part(OpenHat, at(&[7], 50), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 15 },
    swing: 50,
    degrees: &[0, 0, 1, 3, 7],
};

/// Le rap de Detroit et de Flint.
pub const FLINT_META: Meta = Meta {
    id: "detroit",
    label: "Detroit, Flint",
    tempo: bpm(140, 150, 165),
    feel: Feel::HalfTime,
    missing: "écoute de l'utilisateur ; deux MIDI « Flint Type » en local, trop peu pour une mesure",
    specs: &[&FLINT],
    ..BASE
};

const LOFI: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Shaker, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 0, 30, 0, 0, 80, 0, 0, 0, 0, 20], MID, SOFT),
        part(Snare, BACKBEAT, MID, SOFT),
        Part {
            vary: 50,
            ..part(Rim, at(&[7, 14], 40), SOFT, GHOST)
        },
        part(
            Hat,
            plus(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99), &[3, 11], 25),
            SOFT,
            GHOST,
        ),
        Part {
            presence: 50,
            ..part(Shaker, SHAKER, GHOST, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 0 },
    swing: 62,
    degrees: &[0, 0, 7, 5, 10, 3],
};

/// Le lo-fi hip-hop.
pub const LOFI_META: Meta = Meta {
    id: "lofi",
    label: "lo-fi",
    tempo: bpm(66, 80, 92),
    specs: &[&LOFI, &lofi2::BASE, &lofi3::BASE, &crate::world::data::sons4::LOFI_BASE],
    bass_name: "Bass",
    validated_on: None,
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

const RNB: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Clap, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 60, 0, 0, 0, 0, 0, 0, 80, 40, 0, 0, 0, 0],
                [100, 0, 0, 50, 0, 0, 40, 0, 0, 0, 70, 0, 0, 50, 0, 0],
            ),
            LOUD,
            MID,
        ),
        part(Snare, BACKBEAT, LOUD, MID),
        Part {
            vary: 50,
            ..part(Rim, at(&[2, 7, 9, 15], 40), MID, GHOST)
        },
        part(Hat, plus(EIGHTHS, &[3, 7, 11, 15], 30), SOFT, GHOST),
        Part {
            presence: 50,
            ..part(Clap, at(&[12], 70), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 56,
    degrees: &[0, 0, 7, 5, 9, 3],
};

/// Le R&B des années 2000 (Timbaland, Darkchild).
pub const RNB_META: Meta = Meta {
    id: "rnb",
    label: "R&B des années 2000",
    tempo: bpm(80, 92, 104),
    specs: &[&RNB],
    ..BASE
};
