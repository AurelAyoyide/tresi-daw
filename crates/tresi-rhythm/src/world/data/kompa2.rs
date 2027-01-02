//! Le kompa, version 2 : une recette (`world/recipe.rs`). Kick sur chaque temps, rim en 3 + 3 + 2 (deux fois par
//! mesure), tom grave sur le 6 et le 14, cinquillo à la charleston (le « kale » haïtien), cloche. Lu dans deux tutos FL
//! Studio qui s'accordent (Samy Beatz et un projet kompa moderne) et confirmé à 112 BPM sur des morceaux mesurés. Voir
//! `docs/rythmes/ZOUK.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Conga, Cowbell, Hat, Kick, Rim, Shaker, Tom};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SHAKER, SOFT, TRESILLO, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Rim, Clap, Tom, Hat, Cowbell, Conga, Shaker, Bass808];

/// Le kick : sur chaque temps, toujours.
const KICKS: &[Choice] = &[way(100, &[hard(Kick, two(FOUR, plus(FOUR, &[14], 20)))])];

/// Le rim : la cellule 3 + 3 + 2, deux fois par mesure (0, 3, 6, 8, 11, 14).
const RIMS: &[Choice] = &[
    way(75, &[hard(Rim, same(TRESILLO))]),
    way(25, &[hard(Rim, two(TRESILLO, at(&[3, 6, 11, 14], 100)))]),
];

/// Le tom grave : le 6 et le 14 (les deux tutos).
const TOMS: &[Choice] = &[
    way(85, &[hard(Tom, same(at(&[6, 14], 100)))]),
    way(15, &[hard(Tom, two(at(&[6, 14], 100), at(&[6, 13, 14], 100)))]),
];

/// La charleston : le cinquillo, ou rien, ou les croches.
const HATS: &[Choice] = &[
    way(60, &[light(Hat, same(at(&[0, 2, 3, 5, 6, 8, 10, 11, 13, 14], 99)))]),
    way(25, &[light(Hat, same(at(&[0, 3, 6, 8, 11, 14], 99)))]),
    way(15, &[light(Hat, same(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99)))]),
];

/// La cloche : 0, 3, 10 (le second tuto) ou les temps.
const BELLS: &[Choice] = &[
    way(40, &[light(Cowbell, same(at(&[0, 3, 10], 100)))]),
    way(30, &[light(Cowbell, same(at(&[0, 3, 4, 8, 10, 12], 100)))]),
    way(30, &[light(Cowbell, same(FOUR))]),
];

/// Les congas, clairsemées.
const CONGAS: &[Choice] = &[
    way(40, &[]),
    way(35, &[light(Conga, same(at(&[4, 12], 70)))]),
    way(25, &[light(Conga, two(at(&[1], 70), at(&[1, 13], 70)))]),
];

/// Le shaker.
const SHAKERS: &[Choice] = &[way(55, &[]), way(45, &[cell(Shaker, same(SHAKER), SOFT, GHOST)])];

/// La caisse d'accent, en clap, une boucle sur quatre.
const ACCENTS: &[Choice] = &[way(75, &[]), way(25, &[cell(Clap, same(at(&[12], 70)), MID, SOFT)])];

/// La basse du kompa : sur le 1, le 6 et le 8, ou en cellule.
const WALKING: Bass = Bass::Own {
    steps: two(at(&[0, 6, 8, 14], 100), plus(at(&[0, 6, 8], 100), &[11, 14], 60)),
    len: 3,
    glide: 10,
};
const BASSES: &[(u8, Bass)] = &[
    (45, WALKING),
    (
        30,
        Bass::Own {
            steps: two(TRESILLO, plus(at(&[0, 3, 6, 8], 100), &[11, 14], 60)),
            len: 3,
            glide: 0,
        },
    ),
    (25, Bass::OnKicks { most: 4, glide: 10 }),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(70, Rim, Fill::None), ending(30, Tom, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, RIMS, TOMS, HATS, BELLS, CONGAS, SHAKERS, ACCENTS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(FOUR)),
        cell(Rim, same(TRESILLO), LOUD, MID),
        off(Clap),
        hard(Tom, same(at(&[6, 14], 100))),
        light(Hat, same(at(&[0, 2, 3, 5, 6, 8, 10, 11, 13, 14], 99))),
        light(Cowbell, same(at(&[0, 3, 10], 100))),
        off(Conga),
        off(Shaker),
    ],
    bass: WALKING,
    swing: 50,
    degrees: &[0, 0, 7, 5, 12],
};

#[cfg(test)]
mod tests {
    use super::{KICKS, RIMS, TOMS};
    use crate::note::TrackKey::{Kick, Rim, Tom};

    #[test]
    fn the_two_tutorials_agree_on_the_skeleton() {
        assert_eq!(KICKS.len(), 1);
        let kick = KICKS[0].parts.iter().find(|p| p.key == Kick).expect("un kick");
        assert_eq!(kick.steps[4], 100);
        for choice in RIMS {
            let rim = choice.parts.iter().find(|p| p.key == Rim).expect("un rim");
            assert!(rim.steps[3] == 100 && rim.steps[6] == 100);
        }
        for choice in TOMS {
            let tom = choice.parts.iter().find(|p| p.key == Tom).expect("un tom");
            assert!(tom.steps[6] == 100 && tom.steps[14] == 100);
        }
    }
}
