//! La house et la tech house, versions 3 : les recettes des versions 2 avec une forme (`world/form.rs`), sans les
//! percussions d'appoint qu'aucune source ne donnait. Voir `docs/rythmes/HOUSE.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Rim, Shaker, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{GHOST, SOFT, at, plus};
use crate::world::data::{house2, techhouse2};
use crate::world::recipe::{Choice, Recipe, light, way};
use crate::world::spec::{Spec, cell, two};

/// Les pistes de la house.
const HOUSE: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Shaker, Bass808];

/// La caisse claire fantôme de la house : le 15 et le 1 du projet lu, ou un roulement court avant la reprise.
const GHOSTS: &[Choice] = &[
    way(40, &[]),
    way(
        30,
        &[cell(
            Snare,
            two(at(&[15], 90), plus(at(&[1], 90), &[15], 90)),
            SOFT,
            GHOST,
        )],
    ),
    way(30, &[light(Snare, two([0; 16], at(&[14, 15], 90)))]),
];

/// Le shaker : doubles croches ou croches douces ; absent une fois sur deux.
const SHAKERS: &[Choice] = &[
    way(50, &[]),
    way(30, &[cell(Shaker, same([99; 16]), SOFT, GHOST)]),
    way(
        20,
        &[cell(
            Shaker,
            same(plus(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99), &[3, 11], 60)),
            SOFT,
            GHOST,
        )],
    ),
];

/// La recette de la house.
pub const RECIPE: Recipe = Recipe {
    tracks: HOUSE,
    ingredients: &[
        house2::RECIPE.ingredients[0],
        house2::RECIPE.ingredients[1],
        GHOSTS,
        house2::RECIPE.ingredients[3],
        SHAKERS,
    ],
    basses: house2::RECIPE.basses,
    endings: house2::RECIPE.endings,
};

/// La fiche de la house.
pub const BASE: Spec = Spec {
    tracks: HOUSE,
    parts: &[
        house2::BASE.parts[0],
        house2::BASE.parts[1],
        off(Snare),
        off(Hat),
        house2::BASE.parts[4],
        off(Shaker),
    ],
    ..house2::BASE
};

/// Les pistes de la tech house.
const TECH: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Rim, Shaker, Bass808];

/// La recette de la tech house.
pub const TECH_RECIPE: Recipe = Recipe {
    tracks: TECH,
    ingredients: &[
        techhouse2::RECIPE.ingredients[0],
        techhouse2::RECIPE.ingredients[1],
        techhouse2::RECIPE.ingredients[2],
        techhouse2::RECIPE.ingredients[3],
        techhouse2::RECIPE.ingredients[4],
    ],
    basses: techhouse2::RECIPE.basses,
    endings: techhouse2::RECIPE.endings,
};

/// La fiche de la tech house.
pub const TECH_BASE: Spec = Spec {
    tracks: TECH,
    parts: &[
        techhouse2::BASE.parts[0],
        techhouse2::BASE.parts[1],
        off(Snare),
        off(Hat),
        techhouse2::BASE.parts[4],
        techhouse2::BASE.parts[5],
        off(Shaker),
    ],
    ..techhouse2::BASE
};
