//! Le jerk, version 4 : les ingrédients des sept modèles de la version 2 (`jerk2`), assemblés en recette avec une forme
//! (`world/form.rs`). La version 3 répétait souvent ses deux mesures quatre fois. Voir `docs/rythmes/JERK.md`.

use crate::note::TrackKey::{Clap, Hat, OpenHat, Perc, Snare};
use crate::world::data::brasil2::{kick, same};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::data::jerk2;
use crate::world::recipe::{Choice, Recipe, ending, hard, light, way};
use crate::world::spec::{Fill, Part, cell, two};

/// Le grave, qui est aussi la 808 : 0, parfois 12, puis 4.
const KICKS: &[Choice] = &[
    way(50, &[kick(two(at(&[0, 12], 100), at(&[4], 100)))]),
    way(20, &[kick(two(at(&[0], 100), at(&[4], 100)))]),
    way(15, &[kick(two(plus(at(&[0], 100), &[14], 30), at(&[4], 60)))]),
    way(
        15,
        &[kick(two(
            plus(at(&[0], 100), &[12], 40),
            plus(at(&[4], 100), &[14], 60),
        ))],
    ),
];

/// Le clap sur le 3, ou sur chaque temps.
const CLAPS: &[Choice] = &[
    way(70, &[hard(Clap, same(at(&[8], 100)))]),
    way(30, &[hard(Clap, same(at(&[0, 4, 8, 12], 100)))]),
];

/// La caisse claire de la figure.
const fn snare(steps: [u8; 32]) -> Part {
    cell(Snare, steps, LOUD, MID)
}

/// La figure du jerk, 0, 6, 12 puis 2, 4, 10 (ou 4, 10), et ses rappels.
const CALL: [u8; 16] = at(&[0, 6, 12], 100);
const ANSWER: [u8; 16] = at(&[2, 4, 10], 100);
const SNARES: &[Choice] = &[
    way(25, &[snare(two(CALL, ANSWER))]),
    way(20, &[snare(two(CALL, plus(ANSWER, &[14], 60)))]),
    way(20, &[snare(two(plus(CALL, &[14], 70), plus(ANSWER, &[12, 14], 55)))]),
    way(10, &[snare(two(CALL, plus(at(&[4, 8, 10], 100), &[2], 40)))]),
    way(15, &[snare(two(CALL, plus(at(&[4, 10], 100), &[8, 9], 50)))]),
    way(10, &[snare(two(at(&[0, 6, 14], 100), at(&[4, 10], 100)))]),
];

/// La charleston, souvent absente, toujours douce.
const HATS: &[Choice] = &[
    way(60, &[]),
    way(
        20,
        &[cell(Hat, same(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99)), SOFT, GHOST)],
    ),
    way(20, &[cell(Hat, same(at(&[2, 6, 10, 14], 99)), SOFT, GHOST)]),
];

/// L'ouverte du modèle « PHANTOM », rare.
const OPENS: &[Choice] = &[way(75, &[]), way(25, &[light(OpenHat, two([0; 16], at(&[4], 99)))])];

/// Le tambourin sur le 3, ou le tom sur le 1.
const PERCS: &[Choice] = &[
    way(55, &[]),
    way(25, &[light(Perc, two(at(&[8], 99), at(&[0, 8], 99)))]),
    way(20, &[light(Perc, same(at(&[0], 99)))]),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: jerk2::LEGION.tracks,
    ingredients: &[KICKS, CLAPS, SNARES, HATS, OPENS, PERCS],
    basses: &[(100, jerk2::LEGION.bass)],
    endings: &[ending(100, Snare, Fill::PhraseEnd)],
};

#[cfg(test)]
mod tests {
    use super::{SNARES, snare};
    use crate::note::TrackKey::Snare;

    #[test]
    fn every_snare_keeps_the_jerk_figure() {
        assert_eq!(snare([0; 32]).key, Snare);
        for choice in SNARES {
            assert!([0, 6, 20, 26].iter().all(|&i| choice.parts[0].steps[i] == 100));
        }
    }
}
