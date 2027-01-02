//! La famille zouk et kompa : lente et roulée, la cloche ou le rim qui tiennent le motif, le kick sur le 1 et le 3.
//!
//! Sources : `Melodigging`, « Compas » et `SongBPM` (kompa 105 à 120 BPM : « Magie Nan Caille » de 100 % Konpa à 115) ;
//! Wikipedia, « Compas », « Zouk », « Kizomba » (le kompa vient du merengue haïtien : tanbou et cloche ; le zouk des
//! Antilles, années 1980 ; la kizomba d'Angola, plus lente) ; une boucle de percussion de kompa du pack local « FREE
//! Caribbean Drum Starter Pack » (`kompa_Loop_Perc_01.wav`, sans MIDI). Voir `docs/rythmes/ZOUK.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Conga, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, FOUR, GHOST, LOUD, MID, SHAKER, SOFT, TRESILLO, at, plus};
use crate::world::data::{kompa2, kompa3};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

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
    validated_on: None,
};

/// La basse du zouk : le 1, l'avant du 3, le 3.
const BASS: Bass = Bass::Own {
    steps: two(at(&[0, 6, 8], 90), plus(at(&[0, 6, 8], 90), &[12, 14], 50)),
    len: 2,
    glide: 10,
};

/// Le kompa : kick à chaque temps, snare sur 0 (ou 3), 6, 11, 14 et tom sur 6 et 14 (Samy Beatz, « How to Make Smooth
/// Konpa Beats from Scratch ») ; la charleston en cinquillo (0, 2, 3, 5, 6 par demi-mesure) chez Samy Beatz et dans la
/// notation de mycongaplace ; la cloche de mycongaplace.
const KOMPA: Spec = Spec {
    tracks: &[Kick, Snare, Cowbell, Hat, OpenHat, Tom, Conga, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        cell(
            Snare,
            two(
                plus(at(&[6, 11, 14], 100), &[0], 85),
                plus(at(&[6, 11, 14], 100), &[3], 85),
            ),
            MID,
            SOFT,
        ),
        part(Cowbell, plus(at(&[0, 4, 8, 12], 100), &[3, 10], 85), MID, SOFT),
        part(Hat, plus(at(&[0, 2, 8, 10], 99), &[3, 5, 11, 13], 70), SOFT, GHOST),
        Part {
            presence: 80,
            ..part(OpenHat, at(&[6, 14], 80), MID, SOFT)
        },
        part(Tom, plus(at(&[6, 14], 100), &[12], 35), MID, SOFT),
        Part {
            vary: 50,
            ..part(Conga, plus(at(&[4, 8], 90), &[0, 6, 10, 11, 14, 15], 50), MID, SOFT)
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
    tempo: bpm(76, 84, 120),
    specs: &[&KOMPA, &kompa2::BASE, &kompa3::BASE, &crate::world::data::kompa4::BASE],
    missing: "écoute de l'utilisateur (recette mesurée sur de vrais morceaux) ; arrangement ; sons",
    ..BASE
};

/// Le zouk : cross-stick en 3 + 3 + 2 (0, 3, 6, 8, 11, 14), kick à chaque temps et cloche sur 0, 3, 8, 11 (Guto Keys,
/// « Comment faire une bonne base instru zouk kompa », 85 BPM) ; la charleston en cinquillo (Wikipedia, « Tresillo »).
const ZOUK: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Cowbell, Hat, Shaker, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 4, 8], 100), &[12], 80), LOUD, MID),
        part(Rim, TRESILLO, MID, SOFT),
        part(Snare, at(&[12], 90), MID, SOFT),
        Part {
            presence: 70,
            ..part(Cowbell, plus(at(&[0, 3, 8, 11], 90), &[14], 40), MID, SOFT)
        },
        part(Hat, at(&[0, 2, 3, 5, 6, 8, 10, 11, 13, 14], 85), SOFT, GHOST),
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
    tempo: bpm(82, 96, 108),
    specs: &[&ZOUK],
    missing: "écoute de l'utilisateur ; positions d'un tuto (Guto Keys, zouk-kompa à 85 BPM) et de Wikipedia",
    ..BASE
};

/// La kizomba : kick à chaque temps et sur le 14 (le 11 à la seconde mesure), rim et tom en 3 + 3 + 2 (3, 6, 11, 14 et
/// 6, 14), charleston sur 0, 3, 6, 8, 11, 14, congas sur 1, 8, 9, 11, percussion sur 2 et 10 (Guto Keys, « Comment
/// faire une bonne base instru kizomba », 92 BPM).
const KIZOMBA: Spec = Spec {
    tracks: &[Kick, Rim, Tom, Hat, OpenHat, Conga, Perc, Bass808],
    parts: &[
        cell(
            Kick,
            two(at(&[0, 4, 8, 12, 14], 100), at(&[0, 4, 8, 11, 14], 100)),
            LOUD,
            MID,
        ),
        part(Rim, plus(at(&[3, 6, 11, 14], 100), &[10], 25), MID, SOFT),
        part(Tom, at(&[6, 14], 90), MID, SOFT),
        part(Hat, plus(at(&[0, 3, 6, 8, 11, 14], 99), &[12], 25), SOFT, GHOST),
        Part {
            presence: 50,
            ..part(OpenHat, at(&[11], 80), MID, SOFT)
        },
        Part {
            vary: 40,
            ..cell(
                Conga,
                two(at(&[1, 8, 9, 11], 85), plus(at(&[1, 8, 9, 11], 85), &[15], 70)),
                MID,
                SOFT,
            )
        },
        part(Perc, at(&[2, 10], 80), SOFT, GHOST),
    ],
    bass: Bass::OnKicks { most: 6, glide: 25 },
    swing: 54,
    degrees: &[0, 0, 7, 3, 5],
};

/// La kizomba et le ghetto zouk (Angola, Lusophonie).
pub const KIZOMBA_META: Meta = Meta {
    id: "kizomba",
    label: "kizomba, ghetto zouk",
    tempo: bpm(80, 90, 98),
    specs: &[&KIZOMBA],
    missing: "écoute de l'utilisateur ; positions de deux tutos (Guto Keys à 92 BPM, Malcom Beatz)",
    bass_name: "808",
    validated_on: None,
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
