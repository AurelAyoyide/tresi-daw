//! Le UK garage et la drum and bass, versions 3 : les recettes des versions 2 avec une forme (`world/form.rs`), sans
//! les percussions d'appoint qu'aucune source ne donnait. Dans la drum and bass, les notes fantômes reviennent à la
//! caisse claire : la version 2 les jouait sur un rim que rien ne confirme. Voir `docs/rythmes/ROYAUME-UNI.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Rim, Shaker, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, at, plus};
use crate::world::data::{dnb2, ukgarage2};
use crate::world::recipe::{Choice, Recipe, hard, light, way};
use crate::world::spec::{Part, Spec, cell, two};

/// Les pistes du garage.
const GARAGE: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Rim, Shaker, Bass808];

/// La recette du garage.
pub const GARAGE_RECIPE: Recipe = Recipe {
    tracks: GARAGE,
    ingredients: &[
        ukgarage2::RECIPE.ingredients[0],
        ukgarage2::RECIPE.ingredients[1],
        ukgarage2::RECIPE.ingredients[2],
        ukgarage2::RECIPE.ingredients[3],
        ukgarage2::RECIPE.ingredients[4],
    ],
    basses: ukgarage2::RECIPE.basses,
    endings: ukgarage2::RECIPE.endings,
};

/// La fiche du garage.
pub const GARAGE_BASE: Spec = Spec {
    tracks: GARAGE,
    parts: &[
        ukgarage2::BASE.parts[0],
        ukgarage2::BASE.parts[1],
        off(Hat),
        ukgarage2::BASE.parts[3],
        off(Rim),
        off(Shaker),
    ],
    ..ukgarage2::BASE
};

/// Les pistes de la drum and bass.
const DNB: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Bass808];

/// La caisse claire de deux mesures : le 2 et le 4 forts, les fantômes très doux.
const fn snare(steps: [u8; 32]) -> Part {
    cell(Snare, steps, LOUD, GHOST)
}

/// La caisse claire et ses fantômes (7 et 9 dans les morceaux), doublée d'un clap une fois sur huit.
const SNARES: &[Choice] = &[
    way(28, &[snare(same(plus(BACKBEAT, &[7, 9], 99)))]),
    way(
        25,
        &[snare(two(plus(BACKBEAT, &[9], 99), plus(BACKBEAT, &[7, 9, 15], 99)))],
    ),
    way(20, &[snare(two(BACKBEAT, plus(BACKBEAT, &[7, 9], 99)))]),
    way(15, &[snare(two(BACKBEAT, plus(BACKBEAT, &[15], 99)))]),
    way(12, &[hard(Snare, same(BACKBEAT)), light(Clap, same(BACKBEAT))]),
];

/// L'ouverte : la dernière croche de la cellule, ou le 2 d'une mesure sur deux ; absente une fois sur deux.
const OPENS: &[Choice] = &[
    way(50, &[]),
    way(30, &[light(OpenHat, two([0; 16], at(&[14], 90)))]),
    way(20, &[light(OpenHat, two([0; 16], at(&[2], 90)))]),
];

/// La recette de la drum and bass.
pub const DNB_RECIPE: Recipe = Recipe {
    tracks: DNB,
    ingredients: &[dnb2::RECIPE.ingredients[0], SNARES, dnb2::RECIPE.ingredients[2], OPENS],
    basses: dnb2::RECIPE.basses,
    endings: dnb2::RECIPE.endings,
};

/// La fiche de la drum and bass.
pub const DNB_BASE: Spec = Spec {
    tracks: DNB,
    parts: &[
        dnb2::BASE.parts[0],
        off(Clap),
        dnb2::BASE.parts[2],
        dnb2::BASE.parts[3],
        off(OpenHat),
    ],
    ..dnb2::BASE
};

#[cfg(test)]
mod tests {
    use super::{SNARES, snare};
    use crate::note::TrackKey::Snare;

    #[test]
    fn the_snare_holds_two_and_four_and_its_ghosts_stay_soft() {
        assert_eq!(snare([0; 32]).key, Snare);
        for choice in SNARES {
            let part = choice.parts.iter().find(|p| p.key == Snare).expect("une caisse claire");
            for (i, &weight) in part.steps.iter().enumerate() {
                assert_eq!(weight == 100, [4, 12].contains(&(i % 16)), "pas {i}");
            }
        }
    }
}
