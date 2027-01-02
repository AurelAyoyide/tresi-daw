//! Le hyphy, version 4, et le G-funk, version 3 : les ingrédients de leurs sources (`hyphy2`, `hiphop2`), assemblés en
//! recette avec une forme (`world/form.rs`). Les versions d'avant répétaient souvent leurs deux mesures. Voir
//! `docs/rythmes/RAP-2000.md`.

use crate::note::TrackKey::{Clap, Cowbell, Hat, OpenHat, Perc, Snare};
use crate::world::data::brasil2::{kick, same};
use crate::world::data::grid::{BACKBEAT, GHOST, MID, SOFT, at, plus};
use crate::world::data::{hiphop2, hyphy2};
use crate::world::recipe::{Choice, Recipe, ending, hard, light, way};
use crate::world::spec::{Fill, Part, cell, two};

/// Les grosses caisses des six morceaux.
const HYPHY_KICKS: &[Choice] = &[
    way(
        20,
        &[kick(two(plus(at(&[0, 12], 100), &[9, 10], 40), at(&[0, 12], 100)))],
    ),
    way(
        15,
        &[kick(two(
            plus(at(&[0], 100), &[3, 6], 50),
            plus(at(&[0], 100), &[6, 12], 60),
        ))],
    ),
    way(
        20,
        &[kick(two(
            plus(at(&[0, 6, 10], 100), &[13, 14], 50),
            plus(at(&[0, 6, 10], 100), &[14], 50),
        ))],
    ),
    way(
        15,
        &[kick(two(
            plus(at(&[0, 2], 100), &[10], 35),
            plus(at(&[0, 2], 100), &[8, 13], 30),
        ))],
    ),
    way(
        15,
        &[kick(two(
            plus(at(&[0, 10], 100), &[14], 50),
            plus(at(&[0, 10], 100), &[11, 14], 40),
        ))],
    ),
    way(
        15,
        &[kick(two(
            plus(at(&[0, 10], 100), &[11, 13], 60),
            plus(at(&[0, 10], 100), &[7, 13], 50),
        ))],
    ),
];

/// Le clap sur 2 et 4.
const CLAPS: &[Choice] = &[way(100, &[hard(Clap, same(BACKBEAT))])];

/// Le coup juste avant le clap (« Tell Me When to Go »), rare.
const PICKUPS: &[Choice] = &[
    way(75, &[]),
    way(15, &[light(Snare, same(at(&[3], 99)))]),
    way(10, &[light(Snare, two([0; 16], at(&[3, 11], 99)))]),
];

/// La charleston, presque toujours absente : les noires, ou un coup en levée.
const HYPHY_HATS: &[Choice] = &[
    way(65, &[]),
    way(
        20,
        &[light(
            Hat,
            two(at(&[0, 4, 8, 12], 99), plus(at(&[0, 4, 8, 12], 99), &[10, 14], 40)),
        )],
    ),
    way(15, &[light(Hat, same(at(&[15], 99)))]),
];

/// Les percussions syncopées, la signature du genre.
const fn hit(steps: [u8; 32]) -> Part {
    cell(Perc, steps, MID, SOFT)
}
const HYPHY_PERCS: &[Choice] = &[
    way(
        30,
        &[hit(two(
            at(&[3, 7, 9, 11], 100),
            plus(at(&[3, 7, 9, 11], 100), &[14], 50),
        ))],
    ),
    way(
        20,
        &[hit(two(
            plus(at(&[10], 100), &[9], 50),
            plus(at(&[9, 10], 100), &[8], 40),
        ))],
    ),
    way(
        20,
        &[hit(two(
            plus(at(&[6, 10], 100), &[14], 40),
            plus(at(&[6, 10], 100), &[11], 60),
        ))],
    ),
    way(
        20,
        &[hit(two(
            plus(at(&[6, 9], 100), &[7], 60),
            plus(at(&[6, 9], 100), &[3, 7], 50),
        ))],
    ),
    way(10, &[]),
];

/// La recette du hyphy.
pub const HYPHY_RECIPE: Recipe = Recipe {
    tracks: hyphy2::FEDERATION.tracks,
    ingredients: &[HYPHY_KICKS, CLAPS, PICKUPS, HYPHY_HATS, HYPHY_PERCS],
    basses: &[(100, hyphy2::FEDERATION.bass)],
    endings: &[ending(70, Perc, Fill::PhraseEnd), ending(30, Clap, Fill::None)],
};

/// Le kick du G-funk : 0, 6, 8 dans les deux projets lus, et ses relances.
const G: [u8; 16] = at(&[0, 6, 8], 100);
const GFUNK_KICKS: &[Choice] = &[
    way(35, &[kick(two(G, plus(G, &[10], 40)))]),
    way(25, &[kick(two(at(&[0, 8], 100), G))]),
    way(20, &[kick(two(G, plus(at(&[0, 6], 100), &[10], 75)))]),
    way(20, &[kick(two(plus(at(&[0, 8], 100), &[10], 60), plus(G, &[14], 35)))]),
];

/// La charleston en croches, une sur deux baissée, et ses fantômes qui swinguent.
const EIGHTHS: [u8; 16] = plus(at(&[0, 4, 8, 12], 100), &[2, 6, 10, 14], 99);
const GFUNK_HATS: &[Choice] = &[
    way(40, &[light(Hat, same(EIGHTHS))]),
    way(25, &[light(Hat, two(EIGHTHS, plus(EIGHTHS, &[7, 15], 70)))]),
    way(20, &[light(Hat, two(plus(EIGHTHS, &[11], 70), EIGHTHS))]),
    way(
        15,
        &[light(Hat, same(plus(at(&[0, 8, 12], 100), &[2, 4, 6, 10, 14], 99)))],
    ),
];

/// L'ouverte sur 2 et 8, et la cloche ou le tambourin en ornement.
const GFUNK_OPENS: &[Choice] = &[
    way(45, &[]),
    way(20, &[light(OpenHat, two(at(&[2], 99), [0; 16]))]),
    way(20, &[light(OpenHat, two([0; 16], at(&[8], 99)))]),
    way(15, &[light(OpenHat, two(at(&[2], 99), at(&[8], 99)))]),
];
const GFUNK_BELLS: &[Choice] = &[
    way(50, &[]),
    way(20, &[cell(Cowbell, two([0; 16], at(&[14], 100)), SOFT, GHOST)]),
    way(15, &[cell(Cowbell, two([0; 16], at(&[10, 14], 100)), SOFT, GHOST)]),
    way(15, &[cell(Cowbell, same(at(&[4, 12], 100)), SOFT, GHOST)]),
];

/// La recette du G-funk ; aucun tuto ne finit par un roulement.
pub const GFUNK_RECIPE: Recipe = Recipe {
    tracks: hiphop2::GFUNK2.tracks,
    ingredients: &[GFUNK_KICKS, CLAPS, GFUNK_HATS, GFUNK_OPENS, GFUNK_BELLS],
    basses: &[(100, hiphop2::GFUNK2.bass)],
    endings: &[ending(100, Clap, Fill::None)],
};

#[cfg(test)]
mod tests {
    use super::{HYPHY_PERCS, hit};
    use crate::note::TrackKey::Perc;

    #[test]
    fn the_hyphy_percussion_stays_off_the_beat() {
        assert_eq!(hit([0; 32]).key, Perc);
        for part in HYPHY_PERCS.iter().flat_map(|c| c.parts) {
            assert!(
                [0, 4, 12]
                    .iter()
                    .all(|&i| part.steps[i] == 0 && part.steps[i + 16] == 0)
            );
        }
    }
}
