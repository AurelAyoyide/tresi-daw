//! La drum and bass, version 2 : une recette (`world/recipe.rs`). À 174 BPM, le kick tombe sur le 1 et le « et » du 3
//! (0 et 10) et la caisse claire sur le 2 et le 4 ; la charleston marche en croches, les notes fantômes de caisse
//! font le mouvement. Mesuré sur six morceaux (Pendulum, Roni Size, High Contrast, Chase & Status, Netsky) et lu dans
//! un tuto des dix motifs. Voir `docs/rythmes/ROYAUME-UNI.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Rim, Perc, Bass808];

/// Le kick : le 1 et le 10, avec un coup de plus de temps en temps.
const KICKS: &[Choice] = &[
    way(
        40,
        &[hard(Kick, two(at(&[0, 10], 100), plus(at(&[0, 10], 100), &[14], 20)))],
    ),
    way(
        25,
        &[hard(
            Kick,
            two(at(&[0, 10], 100), plus(at(&[0, 6, 10], 100), &[14], 20)),
        )],
    ),
    way(
        20,
        &[hard(
            Kick,
            two(at(&[0, 10], 100), plus(at(&[0, 2, 10], 100), &[14], 20)),
        )],
    ),
    way(
        15,
        &[hard(
            Kick,
            two(at(&[0, 6, 10], 100), plus(at(&[0, 6, 10], 100), &[14], 20)),
        )],
    ),
];

/// La caisse claire sur le 2 et le 4, doublée d'un clap une fois sur cinq.
const BACKBONE: &[Choice] = &[
    way(80, &[hard(Snare, same(BACKBEAT))]),
    way(20, &[hard(Snare, same(BACKBEAT)), light(Clap, same(BACKBEAT))]),
];

/// La charleston : croches, ou doubles croches douces.
const HATS: &[Choice] = &[
    way(55, &[light(Hat, same(EIGHTHS))]),
    way(25, &[light(Hat, same(plus(EIGHTHS, &[3, 11], 60)))]),
    way(
        20,
        &[cell(
            Hat,
            same([99, 45, 99, 45, 99, 45, 99, 45, 99, 45, 99, 45, 99, 45, 99, 45]),
            MID,
            GHOST,
        )],
    ),
];

/// Les notes fantômes de la caisse claire, sur le rim.
const GHOSTS: &[Choice] = &[
    way(35, &[]),
    way(25, &[cell(Rim, same(at(&[7, 9], 70)), GHOST, GHOST)]),
    way(20, &[cell(Rim, two(at(&[9], 70), at(&[7, 9, 15], 70)), GHOST, GHOST)]),
    way(20, &[cell(Rim, same(at(&[15], 60)), GHOST, GHOST)]),
];

/// La charleston ouverte, rare.
const OPENS: &[Choice] = &[way(70, &[]), way(30, &[light(OpenHat, two([0; 16], at(&[2], 80)))])];

/// Les percussions d'appoint.
const PERCS: &[Choice] = &[way(70, &[]), way(30, &[light(Perc, same(at(&[6, 14], 60)))])];

/// La basse longue sous le break.
const LONG_BASS: Bass = Bass::Own {
    steps: two(at(&[0, 10], 100), at(&[0, 7, 10], 100)),
    len: 8,
    glide: 30,
};
const BASSES: &[(u8, Bass)] = &[
    (45, LONG_BASS),
    (
        30,
        Bass::Own {
            steps: two(at(&[0, 3, 10], 100), at(&[0, 3, 11, 14], 100)),
            len: 3,
            glide: 20,
        },
    ),
    (25, Bass::OnKicks { most: 8, glide: 20 }),
];

/// Les fins de phrase : un roulement de caisse claire.
const ENDINGS: &[Ending] = &[ending(65, Snare, Fill::None), ending(35, Snare, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, BACKBONE, HATS, GHOSTS, OPENS, PERCS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(at(&[0, 10], 100))),
        off(Clap),
        cell(Snare, same(BACKBEAT), LOUD, MID),
        cell(Hat, same(EIGHTHS), MID, SOFT),
        off(OpenHat),
        off(Rim),
        off(Perc),
    ],
    bass: LONG_BASS,
    swing: 50,
    degrees: &[0, 0, 0, 3, 5, -2],
};

#[cfg(test)]
mod tests {
    use super::{BACKBONE, KICKS};
    use crate::note::TrackKey::{Kick, Snare};

    #[test]
    fn the_two_step_break_is_always_there() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!(kick.steps[0] == 100 && kick.steps[10] == 100);
        }
        for choice in BACKBONE {
            let snare = choice.parts.iter().find(|p| p.key == Snare).expect("une caisse claire");
            assert!(snare.steps[4] == 100 && snare.steps[12] == 100);
        }
    }
}
