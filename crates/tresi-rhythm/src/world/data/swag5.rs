//! Le « 2000s swag », version 5 : les ingrédients des six modèles de la version 3, assemblés en recette avec une forme
//! (`world/form.rs`). La version 4 mélangeait les mêmes modèles, mais répétait souvent ses deux mesures quatre fois.
//! Voir `docs/rythmes/RAP-2000.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Shaker};
use crate::world::data::brasil2::{kick, same};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, MID, OFFBEATS, SOFT, at, plus};
use crate::world::data::swag3_models;
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Shaker, Perc, Cowbell, Bass808];

/// Les six grosses caisses lues ou mesurées.
const KICKS: &[Choice] = &[
    way(20, &[kick(two(at(&[0, 10], 100), at(&[0, 7, 10], 100)))]),
    way(16, &[kick(two(at(&[0, 10], 100), plus(at(&[0, 10], 100), &[14], 60)))]),
    way(16, &[kick(two(at(&[0, 11], 100), at(&[0, 7, 11], 100)))]),
    way(16, &[kick(two(at(&[0, 10], 100), at(&[0, 2, 9], 100)))]),
    way(16, &[kick(two(at(&[0, 7], 100), plus(at(&[0, 7], 100), &[14], 50)))]),
    way(16, &[kick(two(at(&[0, 5, 8, 13], 100), at(&[0, 5, 8, 15], 100)))]),
];

const CLAPS: &[Choice] = &[way(100, &[hard(Clap, same(BACKBEAT))])];

/// Une charleston ou un petit son au jeu doux.
const fn soft(key: TrackKey, steps: [u8; 32]) -> Part {
    cell(key, steps, MID, GHOST)
}

/// La charleston des modèles : absente (l'ouverte mène au clap), légère, sur les contretemps, ou en croches.
const HATS: &[Choice] = &[
    way(20, &[soft(OpenHat, same(at(&[2], 99)))]),
    way(12, &[soft(Hat, same(at(&[2, 10], 99)))]),
    way(
        20,
        &[
            soft(Hat, same(at(&[6, 10, 14], 99))),
            soft(OpenHat, two(at(&[2], 90), plus(at(&[2], 90), &[14], 70))),
        ],
    ),
    way(
        18,
        &[light(Hat, same(EIGHTHS)), soft(OpenHat, two([0; 16], at(&[14], 60)))],
    ),
    way(14, &[light(Hat, same(EIGHTHS))]),
    way(16, &[soft(Hat, same(OFFBEATS))]),
];

/// Le shaker, celui qui fait le rebond, ou discret ; absent une fois sur deux.
const SHAKERS: &[Choice] = &[
    way(50, &[]),
    way(
        25,
        &[soft(
            Shaker,
            two(at(&[0, 3, 6, 7, 10, 14, 15], 99), at(&[2, 6, 8, 9, 11, 14, 15], 99)),
        )],
    ),
    way(10, &[cell(Shaker, same(at(&[0, 4, 8, 12], 99)), SOFT, GHOST)]),
    way(15, &[cell(Shaker, same(EIGHTHS), SOFT, GHOST)]),
];

/// La percussion : après le clap, avant le 3, sur le kick ou entre les temps ; absente quatre fois sur dix.
const PERCS: &[Choice] = &[
    way(40, &[]),
    way(
        22,
        &[soft(
            Perc,
            two(
                plus(at(&[5, 13], 99), &[2, 3], 55),
                plus(at(&[5, 13], 99), &[12, 14], 45),
            ),
        )],
    ),
    way(14, &[soft(Perc, same(at(&[7], 99)))]),
    way(8, &[soft(Perc, two(at(&[0, 11], 99), at(&[0, 7, 11], 99)))]),
    way(8, &[soft(Perc, two([0; 16], at(&[6], 99)))]),
    way(8, &[soft(Perc, two(at(&[3, 11], 80), at(&[11], 80)))]),
];

/// Le triangle, rare.
const TRIANGLES: &[Choice] = &[way(75, &[]), way(25, &[soft(Cowbell, two(at(&[14], 99), [0; 16]))])];

/// La 808 courte, qui recopie le kick.
const SHORT: Bass = Bass::OnKicks { most: 4, glide: 15 };

/// La fin de phrase : les trois coups de percussion du tuto « 2000s swag », ou rien.
const ENDINGS: &[Ending] = &[ending(60, Perc, Fill::PhraseEnd), ending(40, Clap, Fill::None)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, CLAPS, HATS, SHAKERS, PERCS, TRIANGLES],
    basses: &[(100, SHORT)],
    endings: ENDINGS,
};

/// La fiche de la version, celle de la version 3, avec le swing du milieu des six modèles (50 à 62).
pub const BASE: Spec = Spec {
    swing: 54,
    ..swag3_models::CIRCUS
};

#[cfg(test)]
mod tests {
    use super::{BASE, RECIPE, soft};
    use crate::note::TrackKey::Perc;

    #[test]
    fn the_recipe_plays_the_tracks_of_the_models() {
        assert_eq!(soft(Perc, [0; 32]).key, Perc);
        assert!(BASE.tracks == RECIPE.tracks && BASE.swing == 54);
    }
}
