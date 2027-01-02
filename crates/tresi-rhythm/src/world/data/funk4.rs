//! Le funk 150, le mandelão et le brega funk, versions 4 : les ingrédients de leurs modèles (`brasil2`, `mandelao2`,
//! `brega2`), assemblés en recette avec une forme (`world/form.rs`). Les versions 3 mélangeaient les mêmes modèles, mais
//! répétaient souvent leurs deux mesures quatre fois. Voir `docs/rythmes/FUNK-BRESILIEN.md`.

use crate::note::TrackKey::{Clap, Hat, Perc, Snare};
use crate::world::data::brasil2::{self, kick, same, slap};
use crate::world::data::grid::{FOUR, LOUD, MID, at, plus};
use crate::world::data::{brega2, mandelao2};
use crate::world::recipe::{Choice, Recipe, ending, light, way};
use crate::world::spec::{Fill, Part, cell, two};

/// Le grave du funk 150.
const CENT_KICKS: &[Choice] = &[
    way(35, &[kick(same(plus(at(&[0, 12], 100), &[4, 6, 8, 14], 50)))]),
    way(25, &[kick(same(plus(at(&[0], 100), &[3, 8, 12], 60)))]),
    way(25, &[kick(same(plus(at(&[0, 4], 100), &[7, 12], 60)))]),
    way(
        15,
        &[kick(two(at(&[0, 12], 100), plus(at(&[0, 4, 12], 100), &[14], 70)))],
    ),
];

/// Les frappes fortes du funk 150 : la cellule 3, 6, 12, ou 3, 6, 10.
const CENT_SLAPS: &[Choice] = &[
    way(40, &[slap(same(at(&[3, 6, 12], 100)))]),
    way(30, &[slap(two(at(&[6, 12], 100), plus(at(&[6, 12], 100), &[3], 75)))]),
    way(30, &[slap(two(at(&[3, 6, 10], 100), at(&[3, 6, 10, 12], 100)))]),
];

/// Les frappes douces qui remplissent la cellule.
const CENT_ROLLS: &[Choice] = &[
    way(35, &[light(Snare, same(at(&[8, 10], 99)))]),
    way(25, &[light(Snare, same(plus(at(&[8, 10], 99), &[2, 14], 45)))]),
    way(25, &[light(Snare, same(plus(at(&[12], 99), &[8, 14], 50)))]),
    way(15, &[light(Snare, two(at(&[8, 10], 99), at(&[8, 10, 14, 15], 99)))]),
];

/// La recette du funk 150.
pub const CENT_RECIPE: Recipe = Recipe {
    tracks: brasil2::GAIOLA.tracks,
    ingredients: &[CENT_KICKS, CENT_SLAPS, CENT_ROLLS],
    basses: &[(100, brasil2::GAIOLA.bass)],
    endings: &[ending(60, Snare, Fill::PhraseEnd), ending(40, Clap, Fill::PhraseEnd)],
};

/// Le grave du mandelão et de l'automotivo.
const MANDELAO_KICKS: &[Choice] = &[
    way(
        25,
        &[kick(two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[10, 12], 50)))],
    ),
    way(
        20,
        &[kick(two(at(&[0, 4, 10], 100), plus(at(&[0, 4, 10], 100), &[14], 45)))],
    ),
    way(20, &[kick(two(FOUR, plus(FOUR, &[14], 40)))]),
    way(15, &[kick(two(FOUR, plus(FOUR, &[7], 35)))]),
    way(20, &[kick(two(at(&[0, 15], 100), plus(at(&[0, 15], 100), &[10], 40)))]),
];

/// Les frappes du mandelão : 3, 6, 10, 12, avec ou sans le 12.
const MANDELAO_SLAPS: &[Choice] = &[
    way(
        40,
        &[slap(two(
            at(&[3, 6, 10, 12], 100),
            plus(at(&[3, 6, 10, 12], 100), &[14], 40),
        ))],
    ),
    way(25, &[slap(same(plus(at(&[3, 6, 10], 100), &[12], 50)))]),
    way(
        20,
        &[slap(two(
            at(&[3, 6, 10], 100),
            plus(at(&[3, 6, 10, 12], 100), &[15], 40),
        ))],
    ),
    way(15, &[slap(two(at(&[3, 6, 12], 100), at(&[3, 6, 10, 12], 100)))]),
];

/// Les petits coups du mandelão, entre les frappes.
const MANDELAO_PERCS: &[Choice] = &[
    way(20, &[]),
    way(30, &[light(Perc, same(at(&[8], 99)))]),
    way(25, &[light(Perc, same(plus(at(&[2, 7], 99), &[8, 14], 45)))]),
    way(25, &[light(Perc, two(at(&[14], 99), plus(at(&[9], 99), &[14], 60)))]),
];

/// La recette du mandelão.
pub const MANDELAO_RECIPE: Recipe = Recipe {
    tracks: mandelao2::MILTIM.tracks,
    ingredients: &[MANDELAO_KICKS, MANDELAO_SLAPS, MANDELAO_PERCS],
    basses: &[(100, mandelao2::MILTIM.bass)],
    endings: &[ending(60, Clap, Fill::PhraseEnd), ending(40, Perc, Fill::PhraseEnd)],
};

/// Le kick du brega funk : 0 et 8, et ce qui les relance.
const BEATS: [u8; 16] = at(&[0, 8], 100);
const BREGA_KICKS: &[Choice] = &[
    way(20, &[kick(two(BEATS, plus(at(&[0, 8, 10, 12], 100), &[14], 60)))]),
    way(20, &[kick(two(plus(BEATS, &[12], 85), plus(BEATS, &[12], 50)))]),
    way(15, &[kick(same(plus(BEATS, &[4], 45)))]),
    way(15, &[kick(two(plus(BEATS, &[4, 6], 40), plus(BEATS, &[4, 6, 12], 50)))]),
    way(15, &[kick(two(BEATS, plus(BEATS, &[12], 99)))]),
    way(15, &[kick(two(BEATS, plus(BEATS, &[14], 99)))]),
];

/// La caisse du brega funk.
const fn snare(steps: [u8; 32]) -> Part {
    cell(Snare, steps, LOUD, MID)
}

/// Les caisses : la famille « 6 et 12 » (sept sources sur neuf), et la famille « 4 et 8 ».
const OFF: [u8; 16] = at(&[6, 12], 100);
const BREGA_SNARES: &[Choice] = &[
    way(20, &[snare(two(OFF, at(&[0, 2, 8, 10], 100)))]),
    way(20, &[snare(same(OFF))]),
    way(15, &[snare(two(plus(OFF, &[4], 60), plus(OFF, &[4, 14], 55)))]),
    way(15, &[snare(two(OFF, plus(OFF, &[0], 70)))]),
    way(15, &[snare(two(OFF, plus(at(&[6, 8, 12], 100), &[2], 55)))]),
    way(8, &[snare(two(at(&[4, 8, 10], 100), at(&[4, 8, 12], 100)))]),
    way(7, &[snare(same(at(&[4, 8, 14], 100)))]),
];

/// Le clap qui double un coup de la caisse, et le coup aigu sur le 1.
const BREGA_CLAPS: &[Choice] = &[
    way(50, &[]),
    way(30, &[light(Clap, same(at(&[12], 99)))]),
    way(20, &[light(Clap, two([0; 16], at(&[4, 12], 99)))]),
];
const BREGA_HATS: &[Choice] = &[way(70, &[]), way(30, &[light(Hat, two(at(&[0], 99), at(&[0, 8], 99)))])];

/// La recette du brega funk.
pub const BREGA_RECIPE: Recipe = Recipe {
    tracks: brega2::TUTO.tracks,
    ingredients: &[BREGA_KICKS, BREGA_SNARES, BREGA_CLAPS, BREGA_HATS],
    basses: &[(100, brega2::TUTO.bass)],
    endings: &[ending(100, Snare, Fill::PhraseEnd)],
};

#[cfg(test)]
mod tests {
    use super::{BREGA_KICKS, CENT_SLAPS, MANDELAO_SLAPS, snare};
    use crate::note::TrackKey::Snare;

    /// Ce que toutes les sources ont en commun ne dépend d'aucun tirage.
    #[test]
    fn the_cell_of_the_funk_never_moves() {
        assert_eq!(snare([0; 32]).key, Snare);
        for choice in CENT_SLAPS.iter().chain(MANDELAO_SLAPS) {
            assert!(choice.parts[0].steps[6] == 100 && choice.parts[0].steps[22] == 100);
        }
        for choice in BREGA_KICKS {
            assert!([0, 8, 16, 24].iter().all(|&i| choice.parts[0].steps[i] == 100));
        }
    }
}
