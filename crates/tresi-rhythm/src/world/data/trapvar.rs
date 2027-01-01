//! Les cousines de la trap : jerk, pluggnb, plugg, phonk, drift phonk, phonk brésilien, rap UK underground.
//! Sources : mesures des kits locaux « LEGION JERK » (130 à 152 BPM, la plupart vers 150), `raw-phonk` (221 MIDI,
//! groupés par artiste : `$UICIDEBOY$` 108 à 135 BPM, drift 118 à 130, phonk brésilien 125 à 142), l'album « Rebel »
//! d'`EsDeeKid` (262 MIDI) : moyennes par pas ; plugg et pluggnb v1 : guides. `TRAP-COUSINES.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Snare};
use crate::world::data::grid::{EIGHTHS, GHOST, LOUD, MID, SOFT, THREE, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
pub(super) const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "trap",
    tempo: bpm(130, 145, 155),
    feel: Feel::HalfTime,
    specs: &[],
    missing: "écoute de l'utilisateur ; poids mesurés sur des kits, à confirmer à l'oreille",
    doc: "docs/rythmes/TRAP-COUSINES.md",
    bass_name: "808",
    validated_on: None,
};

/// La 808 et le kick du jerk, mesurés : 0 et 12 sûrs, puis 2, 4, 10 dans la deuxième mesure.
const JERK_LOW: [u8; 32] = two(
    [100, 0, 0, 0, 0, 0, 40, 0, 0, 0, 0, 0, 100, 0, 0, 0],
    [0, 0, 80, 0, 90, 0, 0, 0, 0, 0, 50, 0, 0, 0, 0, 0],
);

const JERK: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Bass808],
    parts: &[
        cell(Kick, JERK_LOW, LOUD, MID),
        cell(Snare, two(at(&[0, 6, 12], 70), at(&[2, 4, 10], 70)), LOUD, MID),
        part(Hat, plus(EIGHTHS, &[3, 11], 20), MID, SOFT),
    ],
    bass: Bass::Own {
        steps: JERK_LOW,
        len: 2,
        glide: 20,
    },
    swing: 50,
    degrees: &[0, 0, 7, 12, 3],
};

pub const JERK_META: Meta = Meta {
    id: "jerk",
    missing: "écoute de la recette mélangée (la version d'avant est validée)",
    label: "jerk",
    tempo: bpm(130, 150, 155),
    feel: Feel::Normal,
    specs: &[&JERK, &super::jerk2::LEGION, &super::jerk2::LEGION],
    doc: "docs/rythmes/JERK.md",
    ..BASE
};

const PLUGGNB: Spec = Spec {
    tracks: &[Kick, Clap, Snare, Hat, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 50, 0, 0, 0, 30, 0], LOUD, MID),
        part(Clap, THREE, LOUD, MID),
        Part {
            presence: 60,
            ..part(Snare, at(&[8], 60), MID, SOFT)
        },
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..part(Hat, at(&[0, 4, 8, 12], 100), SOFT, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 10, glide: 30 },
    swing: 50,
    degrees: &[0, 0, 4, 7, 9, 11],
};

/// Le pluggnb (Atlanta, années 2010-2020).
pub const PLUGGNB_META: Meta = Meta {
    id: "pluggnb",
    missing: "écoute de la recette mélangée (la version d'avant est validée)",
    label: "pluggnb",
    tempo: bpm(127, 140, 160),
    specs: &[&PLUGGNB, &super::pluggnb2::YNGKANE, &super::pluggnb2::YNGKANE],
    doc: "docs/rythmes/PLUGGNB.md",
    ..BASE
};

const PLUGG: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Perc, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 30, 0, 0, 40, 0, 0, 0, 60, 0, 0, 0, 30, 0], LOUD, MID),
        part(Clap, THREE, LOUD, MID),
        part(Hat, EIGHTHS, SOFT, GHOST),
        Part {
            presence: 50,
            ..part(Perc, at(&[14], 40), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 8, glide: 15 },
    swing: 50,
    degrees: &[0, 0, 4, 7, 12],
};

/// Le plugg (Atlanta).
pub const PLUGG_META: Meta = Meta {
    id: "plugg",
    label: "plugg",
    tempo: bpm(140, 150, 165),
    missing: "écoute de l'utilisateur ; aucune batterie MIDI en local, guides croisés",
    specs: &[&PLUGG],
    ..BASE
};

const MEMPHIS: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Cowbell, Bass808],
    parts: &[
        cell(
            Kick,
            two(at(&[0, 12], 90), plus(at(&[4, 10], 80), &[12, 14], 40)),
            LOUD,
            MID,
        ),
        part(Clap, THREE, LOUD, MID),
        Part {
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 40), MID, SOFT)
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Cowbell, at(&[0, 3, 6, 10], 45), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 10 },
    swing: 50,
    degrees: &[0, 0, 1, 3, 7],
};

/// Le phonk de Memphis.
pub const MEMPHIS_META: Meta = Meta {
    id: "phonk",
    missing: "écoute de la recette mélangée (la version d'avant est validée)",
    label: "phonk sombre",
    tempo: bpm(104, 112, 140),
    specs: &[&MEMPHIS, &super::phonkus::LULLABY, &super::phonkus::LULLABY],
    doc: "docs/rythmes/MEMPHIS.md",
    ..BASE
};

const DRIFT: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Cowbell, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 60, 0, 0, 0, 70, 0, 0, 0, 40, 0], LOUD, MID),
        part(Clap, THREE, LOUD, MID),
        part(Hat, EIGHTHS, MID, SOFT),
        part(Cowbell, plus(at(&[0, 6], 100), &[2, 8, 10, 12, 14], 70), LOUD, MID),
    ],
    bass: Bass::OnKicks { most: 4, glide: 25 },
    swing: 50,
    degrees: &[0, 0, 1, 3, 7, -2],
};

/// Le drift phonk (Russie, monde).
pub const DRIFT_META: Meta = Meta {
    id: "driftphonk",
    label: "drift phonk",
    tempo: bpm(105, 118, 132),
    specs: &[&DRIFT, &super::phonk2::MURDER],
    ..BASE
};

const BRAZIL: Spec = Spec {
    tracks: &[Kick, Clap, Cowbell, Perc, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 80, 0, 100, 0, 0, 0, 0, 0, 60, 0], LOUD, MID),
        part(Clap, plus(at(&[3, 10], 90), &[12], 50), LOUD, MID),
        part(Cowbell, at(&[0, 3, 6, 10, 12], 100), LOUD, MID),
        Part {
            vary: 50,
            ..part(Perc, at(&[7, 13, 15], 35), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 20 },
    swing: 50,
    degrees: &[0, 0, 1, 7],
};

/// Le phonk brésilien (funk mandelão + phonk).
pub const BRAZIL_META: Meta = Meta {
    id: "brphonk",
    missing: "écoute de la recette mélangée (la version d'avant est validée)",
    label: "phonk brésilien",
    tempo: bpm(110, 130, 142),
    feel: Feel::Normal,
    specs: &[
        &BRAZIL,
        &super::phonk2::XONADA,
        &super::phonk2::XONADA,
        &super::phonk2::XONADA,
    ],
    ..BASE
};

pub(super) const REBEL: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 29, 0],
                [0, 0, 0, 0, 71, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            ),
            LOUD,
            MID,
        ),
        part(Clap, THREE, LOUD, MID),
        Part {
            fill: Fill::Rolls {
                most: 3,
                triplet: false,
            },
            ..part(
                Hat,
                [99, 30, 99, 30, 99, 20, 99, 30, 99, 30, 99, 20, 0, 30, 99, 30],
                SOFT,
                GHOST,
            )
        },
        Part {
            presence: 50,
            ..part(OpenHat, at(&[12], 60), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0], 95), at(&[4], 66)),
        len: 8,
        glide: 30,
    },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5],
};
