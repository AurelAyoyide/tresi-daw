//! Le UK garage 2-step, version 2 : une recette (`world/recipe.rs`). Le kick saute le deuxième temps (0 et 10, ou 0,
//! 3 et 10), la caisse claire tient le 2 et le 4, la charleston ouverte rebondit entre les temps et les doubles croches
//! sont retardées (le swing). Mesuré sur sept morceaux de 130 à 135 BPM et lu dans un tuto qui montre les grilles. Voir
//! `docs/rythmes/ROYAUME-UNI.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, OFFBEATS, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Rim, Shaker, Perc, Bass808];

/// Les doubles croches impaires sont retardées de 30 ticks : le rebond du 2-step.
const SWUNG: [i8; 4] = [0, 25, 0, 25];
/// Une piste au swing du 2-step.
pub(super) const fn swung(part: Part) -> Part {
    Part { push: SWUNG, ..part }
}

/// Le kick : jamais sur le deuxième temps.
const KICKS: &[Choice] = &[
    way(
        40,
        &[swung(hard(
            Kick,
            two(at(&[0, 10], 100), plus(at(&[0, 10], 100), &[14], 20)),
        ))],
    ),
    way(
        25,
        &[swung(hard(
            Kick,
            two(at(&[0, 3, 10], 100), plus(at(&[0, 3, 10], 100), &[14], 20)),
        ))],
    ),
    way(
        20,
        &[swung(hard(
            Kick,
            two(at(&[0, 10], 100), plus(at(&[0, 7, 10], 100), &[14], 20)),
        ))],
    ),
    way(
        15,
        &[swung(hard(
            Kick,
            two(at(&[0, 10], 100), plus(at(&[0, 9], 100), &[14], 20)),
        ))],
    ),
];

/// Le clap sur le 2 et le 4.
const CLAPS: &[Choice] = &[
    way(75, &[hard(Clap, same(BACKBEAT))]),
    way(25, &[swung(hard(Clap, two(BACKBEAT, plus(at(&[4], 100), &[11], 100))))]),
];

/// La charleston : ouverte entre les temps, fermées par paires.
const OPEN: Part = light(OpenHat, same(OFFBEATS));
const HATS: &[Choice] = &[
    way(
        40,
        &[OPEN, swung(light(Hat, same(at(&[0, 1, 4, 5, 8, 9, 12, 13], 99))))],
    ),
    way(25, &[OPEN, swung(light(Hat, same(at(&[0, 4, 8, 12, 15], 99))))]),
    way(20, &[OPEN]),
    way(
        15,
        &[swung(light(
            Hat,
            same(plus(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99), &[15], 50)),
        ))],
    ),
];

/// Le rim en syncope (7 et 9 dans le tuto).
const RIMS: &[Choice] = &[
    way(40, &[]),
    way(30, &[swung(light(Rim, same(at(&[7, 9], 90))))]),
    way(30, &[swung(light(Rim, same(at(&[3, 9], 90))))]),
];

/// Le shaker en doubles croches swinguées.
const SHAKERS: &[Choice] = &[
    way(60, &[]),
    way(40, &[swung(cell(Shaker, same([99; 16]), SOFT, GHOST))]),
];

/// Les percussions d'appoint.
const PERCS: &[Choice] = &[
    way(60, &[]),
    way(25, &[swung(light(Perc, two([0; 16], at(&[13, 15], 70))))]),
    way(15, &[swung(light(Perc, same(at(&[7], 70))))]),
];

/// La basse syncopée.
const SKIP_BASS: Bass = Bass::Own {
    steps: two(at(&[0, 3, 10], 100), plus(at(&[0, 7, 10], 100), &[13], 60)),
    len: 2,
    glide: 10,
};
const BASSES: &[(u8, Bass)] = &[
    (45, SKIP_BASS),
    (
        30,
        Bass::Own {
            steps: two(at(&[2, 6, 11, 14], 100), plus(at(&[2, 6, 11], 100), &[15], 50)),
            len: 2,
            glide: 0,
        },
    ),
    (25, Bass::OnKicks { most: 4, glide: 10 }),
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
        swung(hard(Kick, same(at(&[0, 10], 100)))),
        cell(Clap, same(BACKBEAT), LOUD, MID),
        off(Hat),
        OPEN,
        off(Rim),
        off(Shaker),
        off(Perc),
    ],
    bass: SKIP_BASS,
    swing: 50,
    degrees: &[0, 0, 3, 7, 10, -2],
};

#[cfg(test)]
mod tests {
    use super::{CLAPS, KICKS, SWUNG, swung};
    use crate::note::TrackKey::Kick;
    use crate::world::data::brasil2::off;

    #[test]
    fn two_step_never_kicks_the_second_beat() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!(kick.steps[4] == 0 && kick.steps[20] == 0);
            assert_eq!(kick.push, SWUNG);
        }
        assert!(CLAPS.iter().all(|c| c.parts.iter().any(|p| p.steps[4] == 100)));
        assert_eq!(swung(off(Kick)).push, SWUNG);
    }
}
