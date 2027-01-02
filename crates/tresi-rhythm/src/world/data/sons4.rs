//! Le crunk, le lo-fi et le gqom, versions 4 : les versions 3 avec les sons qu'elles avaient perdus. Ne pas avoir vu un
//! son dans quelques tutos ne prouve pas qu'il n'est pas du genre ; cherchés plus largement (contenu des kits, guides),
//! ils y sont. Un son peu attesté revient plus rare, pas absent. Voir `docs/rythmes/INSTRUMENTS.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare, Tom};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{EIGHTHS, GHOST, OFFBEATS, SOFT, at};
use crate::world::data::{crunk3, gqom3, lofi2, lofi3};
use crate::world::recipe::{Choice, Recipe, light, way};
use crate::world::spec::{Spec, cell, two};

/// Les pistes du crunk.
const CRUNK: &[TrackKey] = &[Kick, Clap, Snare, Hat, Cowbell, Perc, Bass808];

/// La cloche de la 808, l'héritage de Memphis : une boucle sur quatre.
const BELLS: &[Choice] = &[
    way(75, &[]),
    way(13, &[light(Cowbell, same(at(&[0, 3, 6, 10], 100)))]),
    way(12, &[light(Cowbell, two(at(&[0, 6], 100), at(&[0, 6, 12, 14], 100)))]),
];

/// La recette du crunk.
pub const CRUNK_RECIPE: Recipe = Recipe {
    tracks: CRUNK,
    ingredients: &[
        crunk3::RECIPE.ingredients[0],
        crunk3::RECIPE.ingredients[1],
        crunk3::RECIPE.ingredients[2],
        crunk3::RECIPE.ingredients[3],
        BELLS,
        crunk3::RECIPE.ingredients[4],
    ],
    ..crunk3::RECIPE
};

/// La fiche du crunk.
pub const CRUNK_BASE: Spec = Spec {
    tracks: CRUNK,
    parts: &[
        crunk3::BASE.parts[0],
        crunk3::BASE.parts[1],
        off(Snare),
        crunk3::BASE.parts[3],
        off(Cowbell),
        off(Perc),
    ],
    ..crunk3::BASE
};

/// Les pistes du lo-fi.
const LOFI: &[TrackKey] = &[Kick, Snare, Rim, Hat, OpenHat, Shaker, Perc, Bass808];

/// La recette du lo-fi : le petit bois ou le bongo de la version 2 revient, un ou deux coups décalés.
pub const LOFI_RECIPE: Recipe = Recipe {
    tracks: LOFI,
    ingredients: &[
        lofi3::RECIPE.ingredients[0],
        lofi3::RECIPE.ingredients[1],
        lofi3::RECIPE.ingredients[2],
        lofi3::RECIPE.ingredients[3],
        lofi3::RECIPE.ingredients[4],
        lofi2::RECIPE.ingredients[4],
    ],
    ..lofi3::RECIPE
};

/// La fiche du lo-fi.
pub const LOFI_BASE: Spec = Spec {
    tracks: LOFI,
    parts: &[
        lofi3::BASE.parts[0],
        lofi3::BASE.parts[1],
        off(Rim),
        lofi3::BASE.parts[3],
        off(OpenHat),
        off(Shaker),
        off(Perc),
    ],
    ..lofi3::BASE
};

/// Les pistes du gqom.
const GQOM: &[TrackKey] = &[Kick, Clap, Snare, Hat, Shaker, Perc, Tom, Bass808];

/// La charleston du gqom, dépouillée et douce ; absente plus d'une fois sur deux.
const HATS: &[Choice] = &[
    way(55, &[]),
    way(30, &[cell(Hat, same(OFFBEATS), SOFT, GHOST)]),
    way(15, &[cell(Hat, same(EIGHTHS), SOFT, GHOST)]),
];

/// La recette du gqom.
pub const GQOM_RECIPE: Recipe = Recipe {
    tracks: GQOM,
    ingredients: &[
        gqom3::RECIPE.ingredients[0],
        gqom3::RECIPE.ingredients[1],
        HATS,
        gqom3::RECIPE.ingredients[2],
        gqom3::RECIPE.ingredients[3],
        gqom3::RECIPE.ingredients[4],
    ],
    ..gqom3::RECIPE
};

/// La fiche du gqom.
pub const GQOM_BASE: Spec = Spec {
    tracks: GQOM,
    parts: &[
        gqom3::BASE.parts[0],
        off(Clap),
        gqom3::BASE.parts[2],
        off(Hat),
        off(Shaker),
        gqom3::BASE.parts[4],
        off(Tom),
    ],
    ..gqom3::BASE
};
