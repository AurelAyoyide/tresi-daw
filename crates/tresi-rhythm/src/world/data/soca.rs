//! La famille soca : le kick à chaque temps qui court, la snare et la cloche qui poussent les contretemps ; bouyon,
//! soca, groovy soca, kuduro.
//!
//! Sources : Billboard France, « Shatta, bouyon : les Antilles influencent les plus gros hits » (le bouyon de la
//! Dominique, années 1980, boîte à rythmes, cloche, claviers, plus rapide que le shatta) ; `MusicRadar`, « How to
//! program a soca beat » ; Wikipedia, « Soca music » (power soca 155 à 165 BPM, groovy soca 110 à 135) ; Red Bull
//! Music Academy, « Kuduro » (Luanda, 128 à 140 BPM). Les sons de bouyon du « FREE Caribbean Drum Starter Pack »
//! (Mandragonbeat) sont en local, sans MIDI. Voir `docs/rythmes/SOCA.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, DEMBOW, EIGHTHS, FOUR, GHOST, LOUD, MID, OFFBEATS, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, part, two};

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
};

/// La basse de la soca : entre les kicks, en croches.
const OFFBASS: Bass = Bass::Own {
    steps: two(at(&[2, 6, 10, 14], 90), plus(at(&[2, 6, 10], 90), &[13, 15], 40)),
    len: 2,
    glide: 0,
};

/// Le bouyon d'après les guides de Mandragonbeat (l'auteur du pack local) et de Nogar Beats : le kick à chaque temps,
/// la snare ou le rim qui répondent sur le « et » du 2 et du 4 (pas 6 et 14), la charleston fermée en croches, la
/// cloche en ostinato, les congas entre les temps.
const BOUYON: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Cowbell, Conga, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, LOUD),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(at(&[6, 14], 100), &[4, 12], 30), LOUD, MID)
        },
        Part {
            vary: 50,
            ..part(Rim, at(&[3, 7, 11, 15], 40), MID, SOFT)
        },
        part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 25), MID, GHOST),
        part(Cowbell, plus(OFFBEATS, &[3, 11], 40), LOUD, MID),
        Part {
            vary: 50,
            ..part(Conga, at(&[5, 7, 13, 15], 45), MID, SOFT)
        },
    ],
    bass: OFFBASS,
    swing: 50,
    degrees: &[0, 0, 7, 5, 12],
};

/// Le bouyon (Dominique, Guadeloupe, Martinique).
pub const BOUYON_META: Meta = Meta {
    id: "bouyon",
    label: "bouyon",
    tempo: bpm(125, 150, 165),
    specs: &[&BOUYON],
    missing: "écoute de l'utilisateur ; positions de guides de producteurs (Mandragonbeat, Nogar Beats), aucun MIDI",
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
