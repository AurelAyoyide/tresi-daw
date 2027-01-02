//! Le kompa, version 4 : la version 3 avec son shaker. La version 3 l'avait retiré parce que quatre tutos ne le
//! montraient pas ; c'était une erreur. Le compas direct a ses `tcha-tcha` (maracas) depuis Nemours Jean-Baptiste, et les
//! kits de kompa d'aujourd'hui ont des shakers (Jay Dauph, Audentity). Il se joue en fond : des doubles croches très
//! douces, un peu appuyées sur le 1 et le 3, jamais devant. Voir `docs/rythmes/ZOUK.md` et `INSTRUMENTS.md`.

use crate::note::TrackKey::{self, Bass808, Conga, Cowbell, Hat, Kick, OpenHat, Rim, Shaker, Tom};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{EIGHTHS, plus};
use crate::world::data::kompa3;
use crate::world::recipe::{Choice, Recipe, way};
use crate::world::spec::{Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Rim, Tom, Hat, OpenHat, Cowbell, Conga, Shaker, Bass808];

/// Un shaker de fond : plus doux qu'une note fantôme de charleston.
const fn faint(steps: [u8; 32]) -> Part {
    cell(Shaker, steps, (34, 46), (20, 33))
}

/// Les doubles croches, appuyées sur le 1 et le 3.
const RUN: [u8; 16] = plus([99; 16], &[0, 8], 100);
/// Le shaker : des doubles croches, des croches, ou des doubles croches qui respirent avant le 1 ; parfois absent.
const SHAKERS: &[Choice] = &[
    way(20, &[]),
    way(35, &[faint(same(RUN))]),
    way(25, &[faint(two(RUN, plus(RUN, &[13, 15], 0)))]),
    way(20, &[faint(two(EIGHTHS, plus(EIGHTHS, &[11, 15], 99)))]),
];

/// La recette : celle de la version 3, et le shaker.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[
        kompa3::RECIPE.ingredients[0],
        kompa3::RECIPE.ingredients[1],
        kompa3::RECIPE.ingredients[2],
        kompa3::RECIPE.ingredients[3],
        kompa3::RECIPE.ingredients[4],
        kompa3::RECIPE.ingredients[5],
        SHAKERS,
    ],
    ..kompa3::RECIPE
};

/// La fiche de la version.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        kompa3::BASE.parts[0],
        kompa3::BASE.parts[1],
        kompa3::BASE.parts[2],
        kompa3::BASE.parts[3],
        kompa3::BASE.parts[4],
        kompa3::BASE.parts[5],
        kompa3::BASE.parts[6],
        off(Shaker),
    ],
    ..kompa3::BASE
};

#[cfg(test)]
mod tests {
    use super::{RECIPE, SHAKERS, faint};
    use crate::note::TrackKey::{Hat, Shaker};

    /// Le shaker reste sous tout le reste : son coup le plus fort est sous le plus fort des coups doux de charleston.
    #[test]
    fn the_shaker_stays_in_the_background() {
        assert_eq!(faint([0; 32]).key, Shaker);
        let hat = RECIPE.ingredients[3][0].parts.iter().find(|p| p.key == Hat);
        let hat = hat.expect("une charleston");
        for shaker in SHAKERS.iter().flat_map(|c| c.parts) {
            assert!(shaker.strong.1 < hat.strong.0 && shaker.weak.1 < hat.weak.0);
            assert_eq!(shaker.steps[0], 100);
        }
    }
}
