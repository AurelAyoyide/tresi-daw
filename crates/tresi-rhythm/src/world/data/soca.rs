//! La famille soca : le kick à chaque temps qui court, la snare et la cloche qui poussent les contretemps ; bouyon,
//! soca, groovy soca, kuduro.
//!
//! Sources : Billboard France, « Shatta, bouyon : les Antilles influencent les plus gros hits » (le bouyon de la
//! Dominique, années 1980, boîte à rythmes, cloche, claviers, plus rapide que le shatta) ; `MusicRadar`, « How to
//! program a soca beat » ; Wikipedia, « Soca music » (power soca 155 à 165 BPM, groovy soca 110 à 135) ; Red Bull
//! Music Academy, « Kuduro » (Luanda, 128 à 140 BPM). Les sons de bouyon du « FREE Caribbean Drum Starter Pack »
//! (Mandragonbeat) sont en local, sans MIDI. Voir `docs/rythmes/SOCA.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, DEMBOW, FOUR, GHOST, LOUD, MID, OFFBEATS, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "soca",
    tempo: bpm(150, 158, 168),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/SOCA.md",
    bass_name: "Bass",
    validated_on: None,
};

/// La basse de la soca : entre les kicks, en croches.
const OFFBASS: Bass = Bass::Own {
    steps: two(at(&[2, 6, 10, 14], 90), plus(at(&[2, 6, 10], 90), &[13, 15], 40)),
    len: 2,
    glide: 0,
};

/// La basse du bouyon : sur les kicks, tenue, avec une reprise avant la mesure suivante (DJ Sam).
const BOUYON_BASS: Bass = Bass::Own {
    steps: two(
        plus(at(&[0, 4, 8, 12], 100), &[14], 35),
        plus(at(&[0, 4, 8, 12], 100), &[14, 15], 30),
    ),
    len: 4,
    glide: 0,
};

/// Le bouyon d'après dix fichiers MIDI de séquenceur en ligne fournis par l'utilisateur (158 à 165 BPM, le plus
/// souvent 160), qui s'accordent avec les tutos `YouTube` (SKT KOSMO, Hitsound, Djibril) : kick à chaque temps,
/// snare sur les pas 3 et 10, toms sur 6 et 14, et une ligne de percussion sur 0, 3, 8 et 11 (charleston chez DJ Sam,
/// trois sons accordés ailleurs), reprise sur le 15. Aucune charleston en croches : c'est elle qui faisait sonner
/// les premières boucles « pas bouyon ».
const BOUYON: Spec = Spec {
    tracks: &[Kick, Snare, Tom, Hat, Cowbell, OpenHat, Rim, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, LOUD),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(at(&[3, 10], 100), &[1, 14, 15], 25), LOUD, MID)
        },
        part(Tom, at(&[6, 14], 100), LOUD, MID),
        part(Hat, plus(at(&[0, 3, 8, 11], 99), &[15], 35), MID, SOFT),
        Part {
            presence: 70,
            vary: 40,
            ..part(Cowbell, plus(at(&[0, 3, 8], 85), &[10, 15], 45), MID, SOFT)
        },
        Part {
            presence: 50,
            ..part(OpenHat, at(&[14], 60), MID, SOFT)
        },
        Part {
            presence: 60,
            vary: 60,
            ..cell(Rim, two([0; 16], at(&[7, 13], 30)), SOFT, GHOST)
        },
    ],
    bass: BOUYON_BASS,
    swing: 50,
    degrees: &[0, 0, 0, 5, 7],
};

/// Le bouyon (Dominique, Guadeloupe, Martinique).
pub const BOUYON_META: Meta = Meta {
    id: "bouyon",
    label: "bouyon",
    tempo: bpm(145, 160, 170),
    specs: &[&BOUYON],
    missing: "positions mesurées dans dix MIDI fournis et trois tutos",
    validated_on: Some("2026-12-26"),
    ..BASE
};

const SOCA: Spec = Spec {
    tracks: &[Kick, Snare, Hat, OpenHat, Cowbell, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(at(&[4, 12], 100), &[7, 10, 15], 45), LOUD, SOFT)
        },
        part(Hat, at(&[0, 4, 8, 12], 99), SOFT, GHOST),
        part(OpenHat, OFFBEATS, MID, SOFT),
        Part {
            presence: 60,
            vary: 50,
            ..part(Cowbell, at(&[3, 6, 11, 14], 50), MID, SOFT)
        },
    ],
    bass: OFFBASS,
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// La soca et la power soca (Trinité-et-Tobago).
pub const SOCA_META: Meta = Meta {
    id: "soca",
    label: "soca",
    specs: &[&SOCA],
    ..BASE
};

const GROOVY: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Perc, Bass808],
    parts: &[
        part(Kick, plus(FOUR, &[14], 20), LOUD, MID),
        part(Snare, plus(DEMBOW, &[3, 11], 80), MID, SOFT),
        part(Clap, at(&[12], 80), LOUD, MID),
        part(Hat, plus(at(&[2, 6, 10, 14], 100), &[1, 5, 9, 13], 30), MID, SOFT),
        Part {
            presence: 60,
            ..part(Perc, at(&[7, 15], 40), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: twice_tresillo(),
        len: 3,
        glide: 10,
    },
    swing: 52,
    degrees: &[0, 0, 7, 5, 9],
};

/// La basse en 3 + 3 + 2 de la groovy soca.
const fn twice_tresillo() -> [u8; 32] {
    two(
        [100, 0, 0, 70, 0, 0, 70, 0, 100, 0, 0, 60, 0, 0, 60, 0],
        [100, 0, 0, 70, 0, 0, 70, 0, 80, 0, 0, 0, 60, 0, 40, 0],
    )
}

/// La groovy soca et l'afro soca.
pub const GROOVY_META: Meta = Meta {
    id: "groovysoca",
    label: "groovy soca",
    tempo: bpm(110, 120, 135),
    specs: &[&GROOVY],
    ..BASE
};

const KUDURO: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Tom, Perc, Bass808],
    parts: &[
        part(
            Kick,
            [100, 0, 0, 60, 0, 0, 80, 0, 100, 0, 0, 50, 0, 0, 70, 0],
            LOUD,
            MID,
        ),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(BACKBEAT, &[7, 10, 15], 35), LOUD, SOFT)
        },
        part(Hat, plus(OFFBEATS, &[1, 5, 9, 13], 40), MID, SOFT),
        Part {
            vary: 60,
            ..part(Tom, at(&[3, 9, 11, 13], 45), MID, SOFT)
        },
        Part {
            presence: 60,
            vary: 60,
            ..part(Perc, at(&[5, 15], 40), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 3, glide: 0 },
    swing: 50,
    degrees: &[0, 0, -2, 3],
};

/// Le kuduro (Angola).
pub const KUDURO_META: Meta = Meta {
    id: "kuduro",
    label: "kuduro",
    tempo: bpm(128, 134, 140),
    specs: &[&KUDURO],
    ..BASE
};
