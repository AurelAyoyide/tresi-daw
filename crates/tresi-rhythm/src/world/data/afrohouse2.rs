//! L'afro house, version 2 : une recette (`world/recipe.rs`). Kick sur les quatre temps, clap sur le 2 et le 4, un
//! shaker en doubles croches qui ne s'arrête jamais et des congas, toms et rims syncopés par-dessus. Mesuré sur sept
//! morceaux (Adam Port, Black Coffee, Zerb, Caiiro, `MoBlack`, Master KG, Sun-EL) : cinq à 120 BPM. Voir
//! `docs/rythmes/HOUSE.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker, Tom};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, FOUR, GHOST, LOUD, MID, OFFBEATS, SHAKER, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Rim, Hat, OpenHat, Shaker, Conga, Tom, Bass808];

/// Le kick : les quatre temps.
const KICKS: &[Choice] = &[
    way(85, &[hard(Kick, two(FOUR, plus(FOUR, &[15], 20)))]),
    way(15, &[hard(Kick, two(FOUR, plus(plus(FOUR, &[15], 40), &[15], 20)))]),
];

/// Le clap sur le 2 et le 4, parfois doublé juste avant (le 11).
const CLAPS: &[Choice] = &[
    way(65, &[hard(Clap, same(BACKBEAT))]),
    way(20, &[hard(Clap, two(BACKBEAT, plus(BACKBEAT, &[15], 40)))]),
    way(15, &[hard(Clap, two(BACKBEAT, plus(BACKBEAT, &[11], 45)))]),
];

/// Le shaker : les doubles croches, appuyées entre les temps. Toujours là.
const SHAKERS: &[Choice] = &[
    way(60, &[cell(Shaker, same(SHAKER), MID, GHOST)]),
    way(
        40,
        &[cell(
            Shaker,
            same([99, 99, 100, 99, 0, 99, 100, 99, 99, 99, 100, 99, 0, 99, 100, 99]),
            MID,
            GHOST,
        )],
    ),
];

/// La charleston ouverte ou fermée entre les temps, souvent absente (le shaker suffit).
const HATS: &[Choice] = &[
    way(40, &[]),
    way(35, &[light(OpenHat, same(OFFBEATS))]),
    way(25, &[light(Hat, same(OFFBEATS))]),
];

/// Les congas, la syncope du genre.
const CONGAS: &[Choice] = &[
    way(30, &[light(Conga, two(at(&[3, 6, 10], 100), at(&[3, 6, 11, 14], 100)))]),
    way(25, &[light(Conga, two(at(&[3, 7, 11], 100), at(&[3, 10, 14], 100)))]),
    way(25, &[light(Conga, same(plus(at(&[6, 11], 100), &[14], 70)))]),
    way(20, &[light(Conga, two(at(&[2, 7, 10], 100), at(&[2, 7, 10, 13], 100)))]),
];

/// Les rims, petits et clairsemés.
const RIMS: &[Choice] = &[
    way(40, &[]),
    way(30, &[light(Rim, same(at(&[3, 11], 90)))]),
    way(30, &[light(Rim, two(at(&[6, 9], 90), at(&[6, 9, 14], 90)))]),
];

/// Les toms, en fin de phrase.
const TOMS: &[Choice] = &[
    way(60, &[]),
    way(25, &[light(Tom, two([0; 16], at(&[13, 15], 70)))]),
    way(15, &[light(Tom, same(at(&[15], 60)))]),
];

/// La basse : la clave en 3 + 3 + 2, une ligne tenue, ou entre les kicks.
const TRESILLO_BASS: Bass = Bass::Own {
    steps: two(at(&[0, 3, 6], 100), plus(at(&[0, 3, 6, 10], 100), &[14], 50)),
    len: 3,
    glide: 10,
};
const BASSES: &[(u8, Bass)] = &[
    (45, TRESILLO_BASS),
    (
        30,
        Bass::Own {
            steps: two(OFFBEATS, plus(OFFBEATS, &[3], 60)),
            len: 2,
            glide: 0,
        },
    ),
    (
        25,
        Bass::Own {
            steps: two(at(&[0, 10], 100), at(&[0, 7, 10], 100)),
            len: 6,
            glide: 20,
        },
    ),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(70, Clap, Fill::None), ending(30, Clap, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, CLAPS, SHAKERS, HATS, CONGAS, RIMS, TOMS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(FOUR)),
        hard(Clap, same(BACKBEAT)),
        off(Rim),
        off(Hat),
        off(OpenHat),
        cell(Shaker, same(SHAKER), LOUD, GHOST),
        light(Conga, two(at(&[3, 6, 10], 100), at(&[3, 6, 11, 14], 100))),
        off(Tom),
    ],
    bass: TRESILLO_BASS,
    swing: 54,
    degrees: &[0, 0, 3, 7, 10],
};

#[cfg(test)]
mod tests {
    use super::{KICKS, SHAKERS};
    use crate::note::TrackKey::{Kick, Shaker};

    #[test]
    fn the_shaker_never_stops_and_the_kick_is_on_every_beat() {
        for choice in SHAKERS {
            assert!(choice.parts.iter().any(|p| p.key == Shaker));
        }
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!((0..32).step_by(4).all(|i| kick.steps[i] == 100));
        }
    }
}
