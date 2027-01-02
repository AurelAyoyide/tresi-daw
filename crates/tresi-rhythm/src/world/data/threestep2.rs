//! Le 3-step, version 2 : une recette (`world/recipe.rs`). Trois kicks par mesure : un temps manque, le 3 sur la
//! plupart des morceaux mesurés (1, 2 puis 4 ou le « et » du 3), le 4 dans le tuto lu (1, 2, 3). Mesuré sur huit
//! morceaux (Dlala Thukzin, `Jazzworx`, Ciza, `MaWhoo`, Thakzin, Kabza De Small), tous à 118 BPM, et lu dans un tuto
//! qui montre la grille. Voir `docs/rythmes/AFRIQUE-DU-SUD.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{GHOST, MID, OFFBEATS, SHAKER, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Rim, Shaker, Hat, OpenHat, Conga, Bass808];

/// Le kick : trois coups par mesure, jamais sur le 3 (pas 8).
pub const KICKS: &[Choice] = &[
    way(
        35,
        &[hard(
            Kick,
            two(at(&[0, 4, 12], 100), plus(at(&[0, 4, 12], 100), &[14], 20)),
        )],
    ),
    way(
        20,
        &[hard(
            Kick,
            two(at(&[0, 4, 10], 100), plus(at(&[0, 4, 10], 100), &[14], 20)),
        )],
    ),
    way(
        15,
        &[hard(
            Kick,
            two(at(&[0, 4, 12], 100), plus(at(&[0, 4, 10], 100), &[14], 20)),
        )],
    ),
    way(
        15,
        &[hard(
            Kick,
            two(at(&[0, 10, 12], 100), plus(at(&[0, 4, 12], 100), &[14], 20)),
        )],
    ),
    way(
        15,
        &[hard(
            Kick,
            two(at(&[0, 4, 8], 100), plus(at(&[0, 4, 8], 100), &[14], 20)),
        )],
    ),
];

/// Le clap : sur le 2 et le 4, ou seulement le 4.
pub const CLAPS: &[Choice] = &[
    way(50, &[hard(Clap, same(at(&[4, 12], 100)))]),
    way(30, &[hard(Clap, same(at(&[12], 100)))]),
    way(
        20,
        &[hard(Clap, two(at(&[4, 12], 100), plus(at(&[4, 12], 100), &[15], 40)))],
    ),
];

/// Le rim, la syncope.
const RIMS: &[Choice] = &[
    way(30, &[light(Rim, same(at(&[3, 6, 11], 90)))]),
    way(25, &[light(Rim, two(at(&[6, 10], 90), at(&[6, 10, 14], 90)))]),
    way(25, &[light(Rim, same(at(&[11, 14], 90)))]),
    way(20, &[]),
];

/// Le shaker : les doubles croches, toujours.
pub const SHAKERS: &[Choice] = &[
    way(70, &[cell(Shaker, same(SHAKER), MID, GHOST)]),
    way(
        30,
        &[cell(
            Shaker,
            same([99, 99, 100, 0, 99, 99, 100, 99, 99, 99, 100, 0, 99, 99, 100, 99]),
            MID,
            GHOST,
        )],
    ),
];

/// La charleston, discrète.
pub const HATS: &[Choice] = &[
    way(45, &[]),
    way(30, &[light(OpenHat, same(OFFBEATS))]),
    way(25, &[light(Hat, same(at(&[2, 6, 10, 14], 100)))]),
];

/// Les congas.
const CONGAS: &[Choice] = &[
    way(40, &[]),
    way(35, &[light(Conga, two(at(&[3, 7, 11], 100), at(&[3, 7, 11, 14], 100)))]),
    way(25, &[light(Conga, same(at(&[6, 9, 14], 100)))]),
];

/// La basse (un log drum) : elle répond au kick, souvent sur le 3 vide.
const ANSWER: Bass = Bass::Own {
    steps: two(at(&[0, 7, 10, 14], 100), plus(at(&[0, 7, 10], 100), &[15], 40)),
    len: 2,
    glide: 30,
};
const BASSES: &[(u8, Bass)] = &[
    (40, ANSWER),
    (
        35,
        Bass::Own {
            steps: two(at(&[0, 4, 8, 12], 100), plus(at(&[0, 4, 8], 100), &[11, 14], 60)),
            len: 2,
            glide: 20,
        },
    ),
    (25, Bass::OnKicks { most: 6, glide: 20 }),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(75, Clap, Fill::None), ending(25, Clap, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, CLAPS, RIMS, SHAKERS, HATS, CONGAS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(at(&[0, 4, 12], 100))),
        hard(Clap, same(at(&[4, 12], 100))),
        light(Rim, same(at(&[3, 6, 11], 90))),
        cell(Shaker, same(SHAKER), SOFT, GHOST),
        off(Hat),
        off(OpenHat),
        off(Conga),
    ],
    bass: ANSWER,
    swing: 53,
    degrees: &[0, 0, -2, 3, 5],
};

#[cfg(test)]
mod tests {
    use super::KICKS;
    use crate::note::TrackKey::Kick;

    /// La signature du 3-step : trois kicks par mesure, jamais les quatre temps.
    #[test]
    fn every_bar_has_exactly_three_kicks() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            for bar in kick.steps.chunks(16) {
                assert_eq!(bar.iter().map(|&w| usize::from(w == 100)).sum::<usize>(), 3);
            }
        }
    }
}
