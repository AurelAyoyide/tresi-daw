//! Le gqom, version 2 : une recette (`world/recipe.rs`). Le kick n'est pas sur les quatre temps : sa signature est la
//! figure 8, 11, 14 (3 + 3 + 2) de la deuxième moitié de mesure, reprise par les coups de caisse et de tom, et les voix
//! entre les temps. Mesuré sur six morceaux (DJ Lag, Babes Wodumo, Distruction Boyz, Rudeboyz) et lu dans un tuto FL
//! Studio. Voir `docs/rythmes/AFRIQUE-DU-SUD.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Perc, Shaker, Snare, Tom};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Shaker, Perc, Tom, Bass808];

/// Le kick : la figure 3 + 3 + 2 de la deuxième moitié, précédée d'un ou deux coups.
pub const KICKS: &[Choice] = &[
    way(
        35,
        &[hard(
            Kick,
            two(
                at(&[0, 4, 8, 11, 14], 100),
                plus(at(&[0, 4, 8, 11, 14], 100), &[15], 20),
            ),
        )],
    ),
    way(
        25,
        &[hard(
            Kick,
            two(at(&[0, 4, 8, 11, 14], 100), plus(at(&[5, 8, 11, 14], 100), &[15], 40)),
        )],
    ),
    way(
        20,
        &[hard(
            Kick,
            two(at(&[2, 6, 9, 14], 100), plus(at(&[2, 6, 9, 14], 100), &[15], 40)),
        )],
    ),
    way(
        20,
        &[hard(
            Kick,
            two(at(&[0, 4, 8, 10, 12], 100), plus(at(&[0, 4, 8, 12], 100), &[3, 15], 60)),
        )],
    ),
];

/// La caisse claire et le clap : les coups de la figure, ou le seul 4.
const STABS: &[Choice] = &[
    way(40, &[hard(Snare, same(at(&[8, 11, 14], 100)))]),
    way(25, &[hard(Clap, same(at(&[8, 11, 14], 100)))]),
    way(20, &[hard(Clap, same(at(&[12], 100)))]),
    way(15, &[hard(Clap, same(at(&[4, 12], 100)))]),
];

/// La charleston, dépouillée.
pub const HATS: &[Choice] = &[
    way(40, &[]),
    way(35, &[light(Hat, same(at(&[2, 6, 10, 14], 100)))]),
    way(25, &[light(Hat, same(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99)))]),
];

/// Le shaker.
pub const SHAKERS: &[Choice] = &[way(45, &[]), way(55, &[cell(Shaker, same(SHAKER), SOFT, GHOST)])];

/// Les voix (« hey »), sur la piste des percussions.
pub const VOICES: &[Choice] = &[
    way(35, &[light(Perc, same(at(&[2, 6, 10, 14], 100)))]),
    way(30, &[light(Perc, two(at(&[2, 10, 14], 100), at(&[2, 6, 10], 100)))]),
    way(35, &[]),
];

/// Les toms, en fin de phrase.
pub const TOMS: &[Choice] = &[
    way(45, &[]),
    way(35, &[light(Tom, two([0; 16], at(&[8, 9], 90)))]),
    way(20, &[light(Tom, same(at(&[11, 14], 80)))]),
];

/// La basse, longue et grave, sur les coups du kick.
const ON_KICK: Bass = Bass::OnKicks { most: 6, glide: 10 };
const BASSES: &[(u8, Bass)] = &[
    (60, ON_KICK),
    (
        40,
        Bass::Own {
            steps: two(at(&[0, 8, 11, 14], 100), at(&[0, 8, 11, 14], 100)),
            len: 3,
            glide: 10,
        },
    ),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(70, Snare, Fill::None), ending(30, Snare, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, STABS, HATS, SHAKERS, VOICES, TOMS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(at(&[0, 4, 8, 11, 14], 100))),
        off(Clap),
        cell(Snare, same(at(&[8, 11, 14], 100)), LOUD, MID),
        off(Hat),
        off(Shaker),
        light(Perc, same(at(&[2, 6, 10, 14], 100))),
        off(Tom),
    ],
    bass: ON_KICK,
    swing: 50,
    degrees: &[0, 0, 0, 1, 3],
};

#[cfg(test)]
mod tests {
    use super::KICKS;
    use crate::note::TrackKey::Kick;

    /// Le gqom n'est jamais un kick à chaque temps tout seul : chaque façon a un coup hors des temps.
    #[test]
    fn the_kick_always_leaves_the_grid_of_the_beats() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!((0..32).any(|i| i % 4 != 0 && kick.steps[i] == 100));
        }
    }
}
