//! Le 3-step, version 3 : la recette de la version 2 avec une forme (`world/form.rs`) et une syncope corrigée. Mesurés
//! à nouveau coup par coup, cinq morceaux sur huit (Kabza De Small, `Jazzworx`, `MaWhoo`, Thakzin) appuient les coups
//! aigus sur le 2, le 7, le 10 et le 15 ; la version 2 jouait 3, 6 et 11. Voir `docs/rythmes/AFRIQUE-DU-SUD.md`.

use crate::note::TrackKey::{Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{GHOST, SHAKER, SOFT, at, plus};
use crate::world::data::threestep2;
use crate::world::recipe::{Choice, Recipe, hard, light, way};
use crate::world::spec::{Spec, cell, two};

/// Le rim : le 7 d'abord, seul ou avec le 2, le 10 et le 15.
const RIMS: &[Choice] = &[
    way(
        35,
        &[light(
            Rim,
            two(at(&[2, 7, 10], 90), plus(at(&[2, 7, 10], 90), &[15], 80)),
        )],
    ),
    way(25, &[light(Rim, two(at(&[7, 10], 90), at(&[7, 15], 90)))]),
    way(20, &[light(Rim, two(at(&[7], 90), at(&[7, 10, 15], 90)))]),
    way(20, &[]),
];

/// Les congas, autour du rim.
const CONGAS: &[Choice] = &[
    way(35, &[]),
    way(
        35,
        &[light(
            Conga,
            two(at(&[2, 7, 15], 90), plus(at(&[2, 7, 15], 90), &[10, 13], 60)),
        )],
    ),
    way(30, &[light(Conga, two(at(&[10, 15], 90), at(&[7, 9, 10], 85)))]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: threestep2::RECIPE.tracks,
    ingredients: &[
        threestep2::KICKS,
        threestep2::CLAPS,
        RIMS,
        threestep2::SHAKERS,
        threestep2::HATS,
        CONGAS,
    ],
    basses: threestep2::RECIPE.basses,
    endings: threestep2::RECIPE.endings,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    parts: &[
        hard(Kick, same(at(&[0, 4, 12], 100))),
        hard(Clap, same(at(&[4, 12], 100))),
        light(Rim, same(at(&[2, 7, 10], 90))),
        cell(Shaker, same(SHAKER), SOFT, GHOST),
        off(Hat),
        off(OpenHat),
        off(Conga),
    ],
    ..threestep2::BASE
};

#[cfg(test)]
mod tests {
    use super::RIMS;

    /// Le 7 est le coup commun aux cinq morceaux.
    #[test]
    fn every_rim_plays_the_seven() {
        for rim in RIMS.iter().flat_map(|c| c.parts) {
            assert!(rim.steps[7] == 90 && rim.steps[23] == 90);
        }
    }
}
