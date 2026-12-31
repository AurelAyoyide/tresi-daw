//! Le R&B West Coast d'aujourd'hui (façon Blxst, Kalan.FrFr ; `IIInfinite`) : un modèle par projet de tuto lu dans
//! les pixels et par chanson mesurée. Voir `docs/rythmes/RNB-WESTCOAST.md`.
//!
//! Ce que les sources disent ensemble : un claquement de doigts ou un clap sur les temps 2 et 4 (les quatre
//! instrumentales mesurées aussi) ; une charleston trouée, qui suit souvent la grosse caisse ; de petites
//! percussions éparses (rim, shaker, tom, triangle) ; une 808 qui tient le grave.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker, Tom};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, cell, two};

/// Les pistes du style.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Perc, Rim, Shaker, Tom, Bass808];

/// Le claquement sur les temps 2 et 4.
const CLAP: Part = Part {
    vary: 0,
    ..cell(Clap, same(at(&[4, 12], 100)), LOUD, MID)
};

/// La charleston de deux mesures d'une source.
const fn hats(steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        ..cell(Hat, steps, MID, SOFT)
    }
}

/// Un modèle : la 808 sur les kicks, droit.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 16, glide: 25 },
        swing: 50,
        degrees: &[0, 0, 7, 10, 3, 5],
    }
}

/// Tuto `kr26qH1f6-k` (Lucid Beats avec `IIInfinite`), mesures 1 et 2.
const INFINITE: Spec = model(&[
    kick(two(at(&[0, 3, 6], 100), plus(at(&[10], 100), &[14], 30))),
    CLAP,
    hats(two(at(&[0, 3, 6], 100), at(&[10, 13, 15], 100))),
    off(OpenHat),
    light(Perc, two(at(&[6], 90), [0; 16]), 75),
    light(Rim, two([0; 16], at(&[6, 7, 10], 90)), 70),
    light(Shaker, two([0; 16], at(&[2, 3], 80)), 75),
    light(Tom, two([0; 16], at(&[13], 80)), 60),
]);

/// Le même projet, mesures 3 et 4.
const INFINITE_B: Spec = model(&[
    kick(two(at(&[0, 3, 6], 100), plus(at(&[8], 100), &[14], 30))),
    CLAP,
    hats(two(at(&[0, 3, 4, 6, 10], 100), at(&[8, 10, 11, 12, 13, 14], 100))),
    off(OpenHat),
    light(Perc, two(at(&[10], 90), [0; 16]), 75),
    off(Rim),
    light(Shaker, two([0; 16], at(&[2, 3, 10, 11], 80)), 75),
    light(Tom, two([0; 16], at(&[10, 11, 14], 80)), 60),
]);

/// Tuto `FAzCSZb95dM` : charleston serrée sur la première mesure, ouverte, percussions. Son grave ne se lit pas : il
/// vient des instrumentales.
const PROGRESSION: Spec = model(&[
    kick(two(at(&[0, 6], 100), plus(at(&[0, 6], 100), &[14], 40))),
    CLAP,
    hats(two(at(&[0, 3, 7, 8, 9, 10], 100), at(&[0, 3, 6, 10], 100))),
    light(OpenHat, two(at(&[0, 6], 80), at(&[8], 80)), 60),
    light(Perc, two(at(&[9, 10, 15], 80), at(&[6, 12, 15], 80)), 70),
    light(Rim, two(at(&[7], 90), at(&[10], 90)), 70),
    off(Shaker),
    off(Tom),
]);

/// Tuto `tM-wc1d4w_U` : charleston trouée, ouverte, percussions ; grave des instrumentales.
const STYLEDIDIT: Spec = model(&[
    kick(two(plus(at(&[0, 6], 100), &[8], 60), plus(at(&[0], 100), &[6], 80))),
    CLAP,
    hats(two(at(&[0, 1, 3, 10], 100), at(&[0, 1, 3, 10, 13], 100))),
    light(OpenHat, two(at(&[0, 10], 80), at(&[0], 80)), 60),
    light(Perc, two(at(&[6, 7, 10], 80), at(&[10, 13], 80)), 70),
    off(Rim),
    off(Shaker),
    off(Tom),
]);

/// Charleston en croches des vraies chansons (bande aiguë).
const SONG_HATS: [u8; 32] = two(
    at(&[0, 2, 4, 6, 8, 10, 12, 14], 100),
    at(&[0, 2, 4, 6, 8, 10, 12, 14], 100),
);

/// « Wrong Or Right » (`Blxst`) : grave et claquement mesurés sur la chanson.
const WRONG_OR_RIGHT: Spec = model(&[
    kick(two(at(&[0, 6, 8], 100), plus(at(&[0, 4, 6], 100), &[14], 40))),
    CLAP,
    hats(SONG_HATS),
    off(OpenHat),
    off(Perc),
    light(Rim, two([0; 16], at(&[11], 80)), 50),
    off(Shaker),
    off(Tom),
]);

/// « Light Breeze » (`Kalan.FrFr`) : de même.
const LIGHT_BREEZE: Spec = model(&[
    kick(two(at(&[0, 8], 100), plus(at(&[0, 6], 100), &[14], 40))),
    CLAP,
    hats(SONG_HATS),
    off(OpenHat),
    off(Perc),
    off(Rim),
    light(Shaker, two(at(&[6, 14], 80), at(&[6, 14], 80)), 60),
    off(Tom),
]);

/// Les modèles de la version 1 ; le premier est la fiche de la version.
pub const RNBWEST_MODELS: &[&Spec] = &[
    &INFINITE,
    &INFINITE_B,
    &PROGRESSION,
    &STYLEDIDIT,
    &WRONG_OR_RIGHT,
    &LIGHT_BREEZE,
];

/// Le R&B West Coast.
pub const RNBWEST_META: Meta = Meta {
    id: "rnbwest",
    label: "R&B West Coast",
    family: "rap 2000",
    tempo: bpm(88, 95, 100),
    feel: Feel::Normal,
    specs: &[&INFINITE],
    missing: "écoute de l'utilisateur ; chansons mesurées au spectre, pas lues coup par coup",
    doc: "docs/rythmes/RNB-WESTCOAST.md",
    bass_name: "808",
    validated_on: None,
};

#[cfg(test)]
mod tests {
    use super::{RNBWEST_MODELS, TRACKS};

    #[test]
    fn every_model_claps_on_two_and_four_and_has_a_bass() {
        for spec in RNBWEST_MODELS {
            assert_eq!(spec.tracks, TRACKS);
            assert_eq!((spec.parts[1].steps[4], spec.parts[1].steps[12]), (100, 100));
            assert_eq!(spec.parts[0].steps[0], 100);
        }
    }
}
