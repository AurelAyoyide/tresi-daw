//! La famille zouk et kompa : lente et roulée, la cloche ou le rim qui tiennent le motif, le kick sur le 1 et le 3.
//!
//! Sources : `Melodigging`, « Compas » et `SongBPM` (kompa 105 à 120 BPM : « Magie Nan Caille » de 100 % Konpa à 115) ;
//! Wikipedia, « Compas », « Zouk », « Kizomba » (le kompa vient du merengue haïtien : tanbou et cloche ; le zouk des
//! Antilles, années 1980 ; la kizomba d'Angola, plus lente) ; une boucle de percussion de kompa du pack local « FREE
//! Caribbean Drum Starter Pack » (`kompa_Loop_Perc_01.wav`, sans MIDI). Voir `docs/rythmes/ZOUK.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Conga, Cowbell, Hat, Kick, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SHAKER, SOFT, TRESILLO, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "zouk",
    tempo: bpm(105, 112, 120),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/ZOUK.md",
    bass_name: "Bass",
};

/// La basse du zouk : le 1, l'avant du 3, le 3.
const BASS: Bass = Bass::Own {
    steps: two(at(&[0, 6, 8], 90), plus(at(&[0, 6, 8], 90), &[12, 14], 50)),
    len: 2,
    glide: 10,
};

const KOMPA: Spec = Spec {
    tracks: &[Kick, Snare, Cowbell, Shaker, Tom, Conga, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[6, 14], 50), LOUD, MID),
        part(Snare, plus(at(&[12], 100), &[4, 7, 15], 30), MID, SOFT),
        part(Cowbell, plus(at(&[0, 4, 8, 12], 100), &[2, 6, 10, 14], 60), MID, SOFT),
        part(Shaker, SHAKER, GHOST, GHOST),
        Part {
            vary: 50,
            ..part(Tom, at(&[5, 10, 13, 15], 40), MID, SOFT)
        },
        Part {
            vary: 50,
            ..part(Conga, at(&[3, 7, 11, 14], 45), MID, SOFT)
        },
    ],
    bass: BASS,
    swing: 54,
    degrees: &[0, 0, 7, 5, 9],
};

/// Le kompa (Haïti).
pub const KOMPA_META: Meta = Meta {
    id: "kompa",
    label: "kompa",
    specs: &[&KOMPA],
    missing: "écoute de l'utilisateur ; tempo (113) et percussions en croches mesurés sur `kompa_Loop_Perc_01.wav` (45 mesures)",
    ..BASE
};

const ZOUK: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Hat, Shaker, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[6, 14], 40), LOUD, MID),
        part(Rim, TRESILLO, MID, SOFT),
        part(Snare, at(&[12], 90), MID, SOFT),
        part(Hat, plus(EIGHTHS, &[3, 11], 30), SOFT, GHOST),
        Part {
            presence: 70,
            ..part(Shaker, SHAKER, GHOST, GHOST)
        },
    ],
    bass: BASS,
    swing: 54,
    degrees: &[0, 0, 7, 5, 3],
};

/// Le zouk et le zouk love (Antilles).
pub const ZOUK_META: Meta = Meta {
    id: "zouk",
    label: "zouk",
    tempo: bpm(86, 96, 108),
    specs: &[&ZOUK],
    ..BASE
};

const KIZOMBA: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Shaker, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 6, 8], 100), &[14], 40), LOUD, MID),
        part(Rim, plus(at(&[3, 6, 11, 14], 90), &[10], 30), MID, SOFT),
        part(Snare, at(&[4, 12], 70), MID, SOFT),
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: Bass::OnKicks { most: 6, glide: 25 },
    swing: 54,
    degrees: &[0, 0, 7, 3, 5],
};

/// La kizomba et le ghetto zouk (Angola, Lusophonie).
pub const KIZOMBA_META: Meta = Meta {
    id: "kizomba",
    label: "kizomba, ghetto zouk",
    tempo: bpm(80, 88, 98),
    specs: &[&KIZOMBA],
    bass_name: "808",
    ..BASE
};

const KADANS: Spec = Spec {
    tracks: &[Kick, Snare, Cowbell, Hat, Conga, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[10], 40), LOUD, MID),
        part(Snare, plus(BACKBEAT, &[15], 20), MID, SOFT),
        part(Cowbell, at(&[0, 3, 6, 8, 12], 80), MID, SOFT),
        part(Hat, EIGHTHS, SOFT, GHOST),
        Part {
            vary: 50,
            ..part(Conga, at(&[7, 11, 14], 45), MID, SOFT)
        },
    ],
    bass: BASS,
    swing: 52,
    degrees: &[0, 0, 7, 5],
};

/// La cadence (kadans) de la Dominique et des Antilles.
pub const KADANS_META: Meta = Meta {
    id: "kadans",
    label: "kadans",
    tempo: bpm(108, 116, 126),
    specs: &[&KADANS],
    ..BASE
};
