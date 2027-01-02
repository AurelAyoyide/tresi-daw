//! Le crunk, version 3 : la recette de la version 2 avec une forme (`world/form.rs`), et seulement les sons qu'une
//! source confirme. La cloche est partie : aucune source ne la donne. Le roulement de caisse claire, décrit partout
//! comme la marque du genre, entre à sa place ; les cris (« hey ») restent. Voir `docs/rythmes/RAP-SUD.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Perc, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::crunk2;
use crate::world::data::grid::{BACKBEAT, at, plus};
use crate::world::recipe::{Choice, Recipe, hard, light, way};
use crate::world::spec::{Spec, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Perc, Bass808];

/// Le clap sec sur le 2 et le 4, ou doublé d'un coup avant la phrase suivante.
const CLAPS: &[Choice] = &[
    way(75, &[hard(Clap, same(BACKBEAT))]),
    way(25, &[hard(Clap, two(BACKBEAT, plus(BACKBEAT, &[15], 50)))]),
];

/// La caisse claire : absente, en double du clap, ou en roulement d'une noire au plus.
const SNARES: &[Choice] = &[
    way(30, &[]),
    way(25, &[light(Snare, same(BACKBEAT))]),
    way(25, &[light(Snare, two([0; 16], at(&[12, 13, 14, 15], 100)))]),
    way(20, &[light(Snare, two(at(&[14, 15], 100), at(&[12, 14, 15], 100)))]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[
        crunk2::RECIPE.ingredients[0],
        CLAPS,
        SNARES,
        crunk2::RECIPE.ingredients[2],
        crunk2::RECIPE.ingredients[4],
    ],
    basses: crunk2::RECIPE.basses,
    endings: crunk2::RECIPE.endings,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        crunk2::BASE.parts[0],
        crunk2::BASE.parts[1],
        off(Snare),
        crunk2::BASE.parts[3],
        off(Perc),
    ],
    ..crunk2::BASE
};
