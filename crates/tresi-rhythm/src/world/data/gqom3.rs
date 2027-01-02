//! Le gqom, version 3 : la recette de la version 2 avec une forme (`world/form.rs`) et une façon de plus pour les coups
//! de caisse. Mesurés à nouveau, deux morceaux sur six (« Omunye », « Drumming ») les posent sur le 4, le 7 et le 10 ;
//! la version 2 ne connaissait que 8, 11, 14 (le tuto). Voir `docs/rythmes/AFRIQUE-DU-SUD.md`.

use crate::note::TrackKey::{Clap, Snare};
use crate::world::data::brasil2::same;
use crate::world::data::gqom2;
use crate::world::data::grid::{at, plus};
use crate::world::recipe::{Choice, Recipe, hard, way};
use crate::world::spec::two;

/// La caisse claire et le clap.
const STABS: &[Choice] = &[
    way(30, &[hard(Snare, same(at(&[8, 11, 14], 100)))]),
    way(20, &[hard(Clap, same(at(&[8, 11, 14], 100)))]),
    way(
        25,
        &[hard(
            Clap,
            two(at(&[4, 7, 10], 100), plus(at(&[4, 7, 10], 100), &[14], 50)),
        )],
    ),
    way(15, &[hard(Clap, same(at(&[12], 100)))]),
    way(10, &[hard(Clap, same(at(&[4, 12], 100)))]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: gqom2::RECIPE.tracks,
    ingredients: &[
        gqom2::KICKS,
        STABS,
        gqom2::HATS,
        gqom2::SHAKERS,
        gqom2::VOICES,
        gqom2::TOMS,
    ],
    basses: gqom2::RECIPE.basses,
    endings: gqom2::RECIPE.endings,
};
