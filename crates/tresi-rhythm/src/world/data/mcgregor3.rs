//! Le dancehall de la génération `McGregor`, version 3 : la version 2 avec sa percussion rare, retirée à tort. Les
//! banques de dancehall de ces années (« Dancehall Madness », 2007) ont des boucles de percussion et de shaker. Voir
//! `docs/rythmes/DANCEHALL.md`.

use crate::note::TrackKey::{self, Bass808, Hat, Kick, Perc, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{GHOST, SOFT, at};
use crate::world::data::mcgregor2;
use crate::world::recipe::{Choice, Recipe, way};
use crate::world::spec::{Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Snare, Hat, Perc, Bass808];

/// La percussion, un ornement : un coup avant le 3 ou avant le 1 ; absente deux fois sur trois.
const PERCS: &[Choice] = &[
    way(65, &[]),
    way(20, &[cell(Perc, two(at(&[7], 100), at(&[7, 15], 100)), SOFT, GHOST)]),
    way(15, &[cell(Perc, same(at(&[15], 100)), SOFT, GHOST)]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[
        mcgregor2::RECIPE.ingredients[0],
        mcgregor2::RECIPE.ingredients[1],
        mcgregor2::RECIPE.ingredients[2],
        PERCS,
    ],
    ..mcgregor2::RECIPE
};

/// La fiche de la version.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        mcgregor2::BASE.parts[0],
        mcgregor2::BASE.parts[1],
        mcgregor2::BASE.parts[2],
        off(Perc),
    ],
    ..mcgregor2::BASE
};
