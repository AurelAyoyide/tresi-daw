//! La house, version 2 : une recette (`world/recipe.rs`). Kick sur les quatre temps, clap sur le 2 et le 4,
//! charleston ouverte entre les temps ; les différences d'une boucle à l'autre viennent des petits sons et de la basse.
//! Mesuré sur sept morceaux (Robin S, Marshall Jefferson, Inner City, Crystal Waters, `CeCe` Peniston, MK, `CamelPhat`) et
//! lu dans un projet FL Studio. Voir `docs/rythmes/HOUSE.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Shaker, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, FOUR, GHOST, LOUD, MID, OFFBEATS, SHAKER, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Shaker, Perc, Bass808];

/// Le kick : les quatre temps, sans levée le plus souvent.
const KICKS: &[Choice] = &[
    way(85, &[hard(Kick, same(FOUR))]),
    way(15, &[hard(Kick, two(FOUR, plus(FOUR, &[14], 40)))]),
];

/// Le clap sur le 2 et le 4.
const CLAPS: &[Choice] = &[
    way(80, &[hard(Clap, same(BACKBEAT))]),
    way(20, &[hard(Clap, two(BACKBEAT, plus(BACKBEAT, &[15], 30)))]),
];

/// La caisse claire fantôme : le 15 de la mesure et le 1 de la suivante (projet FL Studio), sinon rien.
const GHOSTS: &[Choice] = &[
    way(55, &[]),
    way(
        25,
        &[cell(
            Snare,
            two(at(&[15], 90), plus(at(&[1], 90), &[15], 90)),
            SOFT,
            GHOST,
        )],
    ),
    way(20, &[light(Snare, two([0; 16], at(&[15], 60)))]),
];

/// La charleston : l'ouverte entre les temps, seule, avec des fermées sur les contretemps ou des doubles croches.
const OPEN: Part = light(OpenHat, same(OFFBEATS));

/// La charleston fermée en doubles croches douces, sauf là où joue l'ouverte.
const SIXTEENTHS: Part = cell(
    Hat,
    same([99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45]),
    SOFT,
    GHOST,
);

const HATS: &[Choice] = &[
    way(45, &[OPEN, light(Hat, two([0; 16], at(&[15], 20)))]),
    way(35, &[OPEN, SIXTEENTHS]),
    way(
        12,
        &[
            OPEN,
            light(
                Hat,
                two(at(&[0, 4, 8, 12], 99), plus(at(&[0, 4, 8, 12], 99), &[15], 20)),
            ),
        ],
    ),
    way(8, &[light(Hat, two(OFFBEATS, plus(OFFBEATS, &[15], 35)))]),
];

/// Le shaker, présent une boucle sur trois.
const SHAKERS: &[Choice] = &[way(65, &[]), way(35, &[light(Shaker, same(SHAKER))])];

/// Les percussions d'appoint.
const PERCS: &[Choice] = &[
    way(60, &[]),
    way(20, &[light(Perc, two([0; 16], plus(at(&[14], 90), &[15], 60)))]),
    way(20, &[light(Perc, same(plus(at(&[3], 80), &[11], 50)))]),
];

/// La basse : entre les kicks, en contretemps, en 3 + 3 + 2 ou sur le kick.
const OFFBASS: Bass = Bass::Own {
    steps: two(OFFBEATS, plus(OFFBEATS, &[13, 15], 40)),
    len: 2,
    glide: 0,
};
const BASSES: &[(u8, Bass)] = &[
    (45, OFFBASS),
    (
        25,
        Bass::Own {
            steps: two(at(&[0, 3, 6, 10], 100), plus(at(&[0, 3, 6, 10], 100), &[14], 60)),
            len: 3,
            glide: 0,
        },
    ),
    (
        20,
        Bass::Own {
            steps: two(plus(OFFBEATS, &[3], 50), plus(OFFBEATS, &[11, 13], 50)),
            len: 2,
            glide: 10,
        },
    ),
    (10, Bass::OnKicks { most: 4, glide: 0 }),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(70, Clap, Fill::None), ending(30, Clap, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, CLAPS, GHOSTS, HATS, SHAKERS, PERCS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(FOUR)),
        cell(Clap, same(BACKBEAT), LOUD, MID),
        off(Snare),
        off(Hat),
        OPEN,
        off(Shaker),
        off(Perc),
    ],
    bass: OFFBASS,
    swing: 52,
    degrees: &[0, 0, 7, 12, 5],
};

#[cfg(test)]
mod tests {
    use super::{CLAPS, HATS, KICKS};
    use crate::note::TrackKey::{Clap, Kick, OpenHat};

    /// Le squelette mesuré : le kick sur chaque temps, le clap sur 4 et 12 ; seule la dernière façon (la fermée sur les
    /// contretemps) se passe de l'ouverte.
    #[test]
    fn the_house_skeleton_never_moves() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!((0..32).step_by(4).all(|i| kick.steps[i] == 100));
        }
        for choice in CLAPS {
            let clap = choice.parts.iter().find(|p| p.key == Clap).expect("un clap");
            assert_eq!((clap.steps[4], clap.steps[12], clap.steps[20]), (100, 100, 100));
        }
        let open = HATS.iter().filter(|c| c.parts.iter().any(|p| p.key == OpenHat));
        assert_eq!(open.count(), HATS.len() - 1);
    }
}
