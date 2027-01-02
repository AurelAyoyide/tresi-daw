//! Les Neptunes, version 6 : les ingrédients des sept modèles de la version 4 (`neptunes_models`), assemblés en recette
//! avec une forme (`world/form.rs`). La version 5 répétait souvent ses deux mesures quatre fois. Voir
//! `docs/rythmes/RAP-2000.md`.

use crate::note::TrackKey::{Hat, Perc, Rim, Shaker, Snare};
use crate::world::data::brasil2::{kick, same};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, at, plus};
use crate::world::data::neptunes_models;
use crate::world::recipe::{Choice, Recipe, ending, way};
use crate::world::spec::{Fill, Part, Spec, cell, two};

/// Les sept grosses caisses lues.
const KICKS: &[Choice] = &[
    way(
        16,
        &[kick(two(
            plus(at(&[0, 14], 100), &[15], 45),
            plus(at(&[0, 14], 100), &[8, 15], 50),
        ))],
    ),
    way(
        14,
        &[kick(two(
            plus(at(&[0, 8], 100), &[9], 60),
            plus(at(&[0, 8], 100), &[5, 9], 60),
        ))],
    ),
    way(
        14,
        &[kick(two(
            plus(at(&[0, 3], 100), &[6, 10], 45),
            plus(at(&[0, 3, 10], 100), &[6], 35),
        ))],
    ),
    way(
        14,
        &[kick(two(
            plus(at(&[0], 100), &[13], 40),
            plus(at(&[0], 100), &[12, 13], 50),
        ))],
    ),
    way(
        14,
        &[kick(two(
            at(&[0, 2, 6, 9], 100),
            plus(at(&[0, 2, 6, 9], 100), &[12, 13], 40),
        ))],
    ),
    way(14, &[kick(two(at(&[0, 10], 100), plus(at(&[0], 100), &[10], 70)))]),
    way(
        14,
        &[kick(two(
            at(&[0, 3, 6, 10], 100),
            plus(at(&[0, 3, 6], 100), &[10, 13], 35),
        ))],
    ),
];

/// La snare sèche sur 2 et 4.
const SNARES: &[Choice] = &[way(100, &[cell(Snare, same(BACKBEAT), LOUD, MID)])];

/// Un petit son, doux et sec.
const fn dry(key: crate::note::TrackKey, steps: [u8; 32]) -> Part {
    cell(key, steps, MID, GHOST)
}

/// Le rim juste avant le 3 ; absent une fois sur deux.
const RIMS: &[Choice] = &[
    way(50, &[]),
    way(25, &[dry(Rim, two(at(&[7], 100), plus(at(&[7], 100), &[14], 60)))]),
    way(25, &[dry(Rim, two(at(&[7], 100), at(&[7, 13], 100)))]),
];

/// La charleston, rare chez eux : quelques coups syncopés, les contretemps, ou rien.
const HATS: &[Choice] = &[
    way(45, &[]),
    way(
        25,
        &[dry(
            Hat,
            two(plus(at(&[6, 9, 10], 99), &[13, 14], 50), at(&[6, 9, 10, 13, 14], 99)),
        )],
    ),
    way(15, &[dry(Hat, same(at(&[2, 6, 10, 14], 99)))]),
    way(15, &[dry(Hat, same(at(&[0, 8], 99)))]),
];

/// La cloche ou la percussion qui fait la mélodie.
const PERCS: &[Choice] = &[
    way(40, &[]),
    way(30, &[dry(Perc, two(at(&[6, 11], 100), at(&[6, 10, 11], 100)))]),
    way(
        30,
        &[dry(
            Perc,
            two(at(&[2, 6, 7, 14], 100), plus(at(&[2, 6, 7], 100), &[9, 10], 60)),
        )],
    ),
];

/// Le shaker : des croches douces, ou les contretemps lâches.
const SHAKERS: &[Choice] = &[
    way(55, &[]),
    way(
        25,
        &[dry(
            Shaker,
            two(
                plus(at(&[0, 8], 100), &[2, 4, 6, 10, 12, 14], 99),
                plus(at(&[0, 8], 100), &[2, 4, 6, 10, 12, 14, 15], 99),
            ),
        )],
    ),
    way(20, &[dry(Shaker, same(at(&[2, 6, 10, 14], 99)))]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: neptunes_models::GRINDIN.tracks,
    ingredients: &[KICKS, SNARES, RIMS, HATS, PERCS, SHAKERS],
    basses: &[(100, neptunes_models::GRINDIN.bass)],
    endings: &[
        ending(40, Perc, Fill::PhraseEnd),
        ending(30, Rim, Fill::PhraseEnd),
        ending(30, Snare, Fill::None),
    ],
};

/// La fiche de la version, avec le swing du milieu des sept modèles (50 à 56).
pub const BASE: Spec = Spec {
    swing: 54,
    ..neptunes_models::GRINDIN
};

#[cfg(test)]
mod tests {
    use super::{BASE, KICKS, RECIPE, dry};
    use crate::note::TrackKey::Rim;

    #[test]
    fn the_kick_always_starts_the_bar() {
        assert_eq!(dry(Rim, [0; 32]).key, Rim);
        assert!(BASE.tracks == RECIPE.tracks && BASE.swing == 54);
        assert!(
            KICKS
                .iter()
                .all(|c| c.parts[0].steps[0] == 100 && c.parts[0].steps[16] == 100)
        );
    }
}
