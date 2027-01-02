//! La tech house, version 2 : une recette (`world/recipe.rs`). Le squelette de la house (kick sur les quatre temps,
//! clap sur le 2 et le 4), un rim qui syncope, une charleston en doubles croches et une basse courte qui roule entre
//! les kicks. Mesuré sur cinq morceaux (Fisher, Chris Lake, Mau P, Dom Dolla). Voir `docs/rythmes/HOUSE.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, FOUR, GHOST, OFFBEATS, SHAKER, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Rim, Shaker, Perc, Bass808];

/// Le kick : les quatre temps.
const KICKS: &[Choice] = &[
    way(90, &[hard(Kick, same(FOUR))]),
    way(10, &[hard(Kick, two(FOUR, plus(FOUR, &[15], 30)))]),
];

/// Le clap sur le 2 et le 4 (les cinq morceaux), parfois suivi d'une caisse claire en fin de phrase.
const CLAPS: &[Choice] = &[
    way(75, &[hard(Clap, same(BACKBEAT))]),
    way(
        25,
        &[
            hard(Clap, same(BACKBEAT)),
            light(Snare, two([0; 16], at(&[14, 15], 45))),
        ],
    ),
];

/// La charleston : ouverte entre les temps, le plus souvent avec des fermées.
const OPEN: Part = light(OpenHat, same(OFFBEATS));
const HATS: &[Choice] = &[
    way(
        40,
        &[
            OPEN,
            cell(
                Hat,
                same([99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45]),
                SOFT,
                GHOST,
            ),
        ],
    ),
    way(30, &[OPEN, light(Hat, same(at(&[3, 11], 100)))]),
    way(30, &[OPEN]),
];

/// Le rim syncopé, la signature de la tech house.
const RIMS: &[Choice] = &[
    way(30, &[hard(Rim, same(at(&[3, 10], 100)))]),
    way(25, &[hard(Rim, two(at(&[3, 6, 11], 100), at(&[3, 11, 14], 100)))]),
    way(20, &[hard(Rim, same(at(&[7, 15], 80)))]),
    way(25, &[]),
];

/// Le shaker en doubles croches.
const SHAKERS: &[Choice] = &[way(50, &[]), way(50, &[cell(Shaker, same(SHAKER), SOFT, GHOST)])];

/// Les percussions d'appoint.
const PERCS: &[Choice] = &[
    way(65, &[]),
    way(20, &[light(Perc, two([0; 16], plus(at(&[14], 90), &[15], 60)))]),
    way(15, &[light(Perc, same(at(&[6], 80)))]),
];

/// La basse courte, entre les kicks (les lignes des cinq morceaux évitent le temps).
const ROLLING: Bass = Bass::Own {
    steps: two(
        at(&[2, 3, 6, 10, 11, 14], 90),
        plus(at(&[2, 3, 6, 10, 14], 90), &[11], 60),
    ),
    len: 1,
    glide: 0,
};
const BASSES: &[(u8, Bass)] = &[
    (35, ROLLING),
    (
        35,
        Bass::Own {
            steps: two(OFFBEATS, plus(OFFBEATS, &[3], 60)),
            len: 2,
            glide: 0,
        },
    ),
    (
        30,
        Bass::Own {
            steps: two(at(&[3, 6, 7, 11, 14], 100), plus(at(&[3, 6, 11, 14], 100), &[15], 50)),
            len: 1,
            glide: 0,
        },
    ),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(75, Clap, Fill::None), ending(25, Clap, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, CLAPS, HATS, RIMS, SHAKERS, PERCS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(FOUR)),
        hard(Clap, same(BACKBEAT)),
        off(Snare),
        off(Hat),
        OPEN,
        hard(Rim, same(at(&[3, 10], 100))),
        off(Shaker),
        off(Perc),
    ],
    bass: ROLLING,
    swing: 52,
    degrees: &[0, 0, 0, 7, 10],
};

#[cfg(test)]
mod tests {
    use super::{BASSES, KICKS};
    use crate::note::TrackKey::Kick;
    use crate::world::spec::Bass;

    /// Le kick tient les quatre temps et la basse ne tombe jamais sur un temps.
    #[test]
    fn the_bass_leaves_the_beats_to_the_kick() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!((0..32).step_by(4).all(|i| kick.steps[i] == 100));
        }
        for (_, bass) in BASSES {
            let Bass::Own { steps, .. } = bass else {
                panic!("la basse a sa ligne");
            };
            assert!((0..32).step_by(4).all(|i| steps[i] == 0));
        }
    }
}
