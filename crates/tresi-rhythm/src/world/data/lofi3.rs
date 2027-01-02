//! Le lo-fi, version 3 : la recette de la version 2 avec une forme (`world/form.rs`), et seulement les sons qu'une
//! source confirme. Les petites percussions vagues sont parties ; le shaker doux et swingué, que les guides donnent,
//! prend leur place. Voir `docs/rythmes/RAP-SUD.md`.

use crate::note::TrackKey::{self, Bass808, Hat, Kick, OpenHat, Rim, Shaker, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{EIGHTHS, GHOST, OFFBEATS, SOFT};
use crate::world::data::lofi2::{self, lazy};
use crate::world::recipe::{Choice, Recipe, way};
use crate::world::spec::{Spec, cell};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Snare, Rim, Hat, OpenHat, Shaker, Bass808];

/// Le shaker, très doux : doubles croches en retard, croches ou contretemps ; absent une fois sur deux.
const SHAKERS: &[Choice] = &[
    way(50, &[]),
    way(20, &[lazy(cell(Shaker, same([99; 16]), SOFT, GHOST))]),
    way(15, &[lazy(cell(Shaker, same(EIGHTHS), SOFT, GHOST))]),
    way(15, &[lazy(cell(Shaker, same(OFFBEATS), SOFT, GHOST))]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[
        lofi2::RECIPE.ingredients[0],
        lofi2::RECIPE.ingredients[1],
        lofi2::RECIPE.ingredients[2],
        lofi2::RECIPE.ingredients[3],
        SHAKERS,
    ],
    basses: lofi2::RECIPE.basses,
    endings: lofi2::RECIPE.endings,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        lofi2::BASE.parts[0],
        lofi2::BASE.parts[1],
        off(Rim),
        lofi2::BASE.parts[3],
        off(OpenHat),
        off(Shaker),
    ],
    ..lofi2::BASE
};
