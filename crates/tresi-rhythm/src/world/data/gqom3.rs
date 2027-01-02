//! Le gqom, version 3 : la recette de la version 2 avec une forme (`world/form.rs`) et une façon de plus pour les coups
//! de caisse. Mesurés à nouveau, deux morceaux sur six (« Omunye », « Drumming ») les posent sur le 4, le 7 et le 10 ;
//! la version 2 ne connaissait que 8, 11, 14 (le tuto). La charleston est partie : aucune source ne la donne. Le shaker
//! du tuto (8, 11, 14) entre. Voir `docs/rythmes/AFRIQUE-DU-SUD.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Kick, Perc, Shaker, Snare, Tom};
use crate::world::data::brasil2::{off, same};
use crate::world::data::gqom2;
use crate::world::data::grid::{GHOST, MID, SHAKER, SOFT, at, plus};
use crate::world::recipe::{Choice, Recipe, hard, light, way};
use crate::world::spec::{Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Shaker, Perc, Tom, Bass808];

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

/// Le shaker : sur la figure (le tuto), en doubles croches, ou absent.
const SHAKERS: &[Choice] = &[
    way(30, &[]),
    way(35, &[cell(Shaker, same(at(&[8, 11, 14], 100)), MID, SOFT)]),
    way(35, &[cell(Shaker, same(SHAKER), SOFT, GHOST)]),
];

/// Les toms, la mélodie du gqom : la figure, une réponse en fin de cellule, ou les deux derniers coups.
const TOMS: &[Choice] = &[
    way(30, &[]),
    way(30, &[light(Tom, two(at(&[8, 11, 14], 100), at(&[8, 9, 11, 14], 100)))]),
    way(25, &[light(Tom, two([0; 16], at(&[8, 9], 90)))]),
    way(15, &[light(Tom, same(at(&[11, 14], 80)))]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[gqom2::KICKS, STABS, SHAKERS, gqom2::VOICES, TOMS],
    basses: gqom2::RECIPE.basses,
    endings: gqom2::RECIPE.endings,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        gqom2::BASE.parts[0],
        off(Clap),
        gqom2::BASE.parts[2],
        off(Shaker),
        gqom2::BASE.parts[5],
        off(Tom),
    ],
    ..gqom2::BASE
};
