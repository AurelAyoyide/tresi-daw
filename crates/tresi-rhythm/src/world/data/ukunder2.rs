//! Le rap UK underground, version 2 : un modèle par morceau de l'album « Rebel » d'`EsDeeKid`, d'après les MIDI de
//! batterie d'un kit de retranscription, recoupés par deux tutos. La version 1 (`trapvar.rs`) en était la moyenne.
//! Voir `docs/rythmes/UK-UNDERGROUND.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Snare};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{EIGHTHS, LOUD, MID, SOFT, at, plus};
use crate::world::data::{trapvar, ukunder3, ukunder4};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Le rap UK underground.
pub const REBEL_META: Meta = Meta {
    id: "ukunder",
    label: "rap UK underground",
    tempo: bpm(135, 140, 195),
    specs: &[&trapvar::REBEL, &CALI, &ukunder3::CALI, &ukunder4::BASE],
    doc: "docs/rythmes/UK-UNDERGROUND.md",
    validated_on: Some("2027-01-01"),
    ..trapvar::BASE
};

/// Les pistes de la version 2.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Cowbell, Bass808];

const NONE: [u8; 16] = [0; 16];

/// Le clap sur le 3 de chaque mesure.
const CLAP: Part = sure(Clap, same(at(&[8], 100)));

/// La caisse claire grave en 3+3+2, puis sa réponse (« Cali Man », « LV Sandals », « Mist », les deux tutos).
const TRESILLO: Part = sure(Snare, two(at(&[0, 6, 12], 100), at(&[2, 4, 10], 100)));

/// Une piste jouée telle quelle dans chaque boucle.
const fn sure(key: TrackKey, steps: [u8; 32]) -> Part {
    Part {
        vary: 0,
        ..cell(key, steps, LOUD, MID)
    }
}

/// La charleston, sans remplissage.
const fn hats(steps: [u8; 32]) -> Part {
    Part {
        vary: 40,
        ..cell(Hat, steps, MID, SOFT)
    }
}

/// La caisse claire avec un petit roulement en fin de phrase.
const fn rolled(steps: [u8; 32]) -> Part {
    Part {
        vary: 0,
        fill: Fill::PhraseEnd,
        ..cell(Snare, steps, LOUD, MID)
    }
}

/// Le poids de la relance de 808.
const PICKUP: u8 = 30;

/// Un modèle : la 808 a sa propre ligne (le morceau n'a souvent pas de grosse caisse), droit.
const fn model(parts: &'static [Part], low: [u8; 32], len: u8) -> Spec {
    // La relance de « Tartan » et de « Dirty », à la fin de la cellule, dans certaines cellules seulement : sans elle,
    // les morceaux sans charleston répètent quatre fois les deux mêmes mesures.
    let mut low = low;
    low[30] = PICKUP;
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::Own {
            steps: low,
            len,
            glide: 0,
        },
        swing: 50,
        degrees: &[0, 0, -2, 3, 5],
    }
}

/// Une note de 808 au début de la première mesure.
const HELD: [u8; 32] = two(at(&[0], 100), NONE);
/// La 808 sur le 1, puis sur le 2 de la seconde mesure.
const ONE_TWO: [u8; 32] = two(at(&[0], 100), at(&[4], 100));

/// « Cali Man » et « LV Sandals » : la 808 tient deux mesures.
pub const CALI: Spec = model(
    &[off(Kick), CLAP, TRESILLO, off(Hat), off(OpenHat), off(Cowbell)],
    HELD,
    32,
);

/// « Mist ».
const MIST: Spec = model(
    &[off(Kick), CLAP, TRESILLO, off(Hat), off(OpenHat), off(Cowbell)],
    ONE_TWO,
    13,
);

/// « Phantom » : la réponse décalée, une grappe de charleston, une ouverte.
const PHANTOM: Spec = model(
    &[
        off(Kick),
        CLAP,
        sure(Snare, two(at(&[0, 6, 12], 100), at(&[4, 8, 10], 100))),
        hats(two(plus(at(&[8, 10, 12, 14], 100), &[9, 13], 80), NONE)),
        light(OpenHat, two(NONE, at(&[4], 100)), 100),
        off(Cowbell),
    ],
    ONE_TWO,
    11,
);

/// « 4 Raws » : clap et caisse claire ne font qu'un, la 808 en 3+3+2.
const RAWS: Spec = model(
    &[
        off(Kick),
        off(Clap),
        rolled(same(at(&[8], 100))),
        off(Hat),
        off(OpenHat),
        off(Cowbell),
    ],
    two(at(&[0, 6, 12], 100), at(&[4], 100)),
    8,
);

/// « Dirty » : le contretemps de la seconde mesure tombe sur le 4.
const DIRTY: Spec = model(
    &[
        off(Kick),
        off(Clap),
        sure(Snare, two(at(&[8], 100), at(&[12], 100))),
        hats(same(EIGHTHS)),
        off(OpenHat),
        off(Cowbell),
    ],
    two(at(&[0, 10, 14], 100), at(&[4], 100)),
    7,
);

/// « Rottweiler » : kick rare, cloche dans la seconde mesure.
const ROTTWEILER: Spec = model(
    &[
        kick(ONE_TWO),
        CLAP,
        sure(Snare, two(at(&[14], 100), NONE)),
        hats(two(plus(EIGHTHS, &[1], 100), plus(EIGHTHS, &[5], 100))),
        off(OpenHat),
        sure(Cowbell, two(NONE, at(&[0, 6, 12], 100))),
    ],
    ONE_TWO,
    14,
);

/// « Tartan » : la charleston en doubles croches.
const TARTAN: Spec = model(
    &[
        kick(two(at(&[0, 14], 100), at(&[4], 100))),
        CLAP,
        sure(Snare, two(plus(at(&[8], 100), &[6], 45), plus(at(&[8], 100), &[2], 45))),
        hats(same([
            100, 99, 100, 99, 100, 99, 100, 99, 100, 99, 100, 99, 100, 99, 100, 99,
        ])),
        off(OpenHat),
        off(Cowbell),
    ],
    two(at(&[0, 14], 100), at(&[4], 100)),
    9,
);

/// « Prague » : le seul au kick fourni.
const PRAGUE: Spec = model(
    &[
        kick(two(at(&[0, 6], 100), plus(at(&[4], 100), &[0, 12], 50))),
        off(Clap),
        rolled(same(at(&[8], 100))),
        hats(two(plus(EIGHTHS, &[5, 7, 9, 13], 99), plus(EIGHTHS, &[5, 9, 13], 99))),
        off(OpenHat),
        off(Cowbell),
    ],
    two(at(&[0, 6], 100), plus(at(&[4], 100), &[0, 12], 50)),
    7,
);

/// « Panic » : un kick toutes les deux mesures.
const PANIC: Spec = model(
    &[
        kick(HELD),
        CLAP,
        sure(Snare, two(at(&[0, 12], 100), at(&[4, 10], 100))),
        hats(two(at(&[0, 2, 6, 12], 100), at(&[2, 4, 10], 100))),
        off(OpenHat),
        off(Cowbell),
    ],
    HELD,
    16,
);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const UKUNDER_MODELS: &[&Spec] = &[
    &CALI,
    &MIST,
    &PHANTOM,
    &RAWS,
    &DIRTY,
    &ROTTWEILER,
    &TARTAN,
    &PRAGUE,
    &PANIC,
];

#[cfg(test)]
mod tests {
    use super::{TRACKS, UKUNDER_MODELS, hats, model, rolled, sure};
    use crate::note::TrackKey::Clap;

    #[test]
    fn every_model_has_a_backbeat_on_three() {
        let parts = Box::leak(Box::new([sure(Clap, [0; 32]), hats([0; 32]), rolled([0; 32])]));
        assert_eq!(model(parts, [0; 32], 4).tracks, TRACKS);
        for spec in UKUNDER_MODELS {
            assert_eq!(spec.tracks, TRACKS);
            // Un coup sûr au milieu d'une mesure : sur le 3, ou sur le 4 pour « Dirty ».
            assert!(spec.parts[1..3].iter().any(|p| p.presence == 100 && p.steps[8] == 100));
        }
    }
}
