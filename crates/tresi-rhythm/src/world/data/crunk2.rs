//! Le crunk, version 2 : une recette (`world/recipe.rs`). L'ancienne version jouait à 76 BPM : les morceaux sont à
//! 100-105 (Get Low, Yeah!, Salt Shaker, Freek-a-Leek, Goodies, Neva Eva, What U Gon' Do). Le kick tient le 1 et le
//! « a » du 2 (0 et 6), le clap sec le 2 et le 4, la charleston reste clairsemée, la 808 longue suit le kick. Voir
//! `docs/rythmes/RAP-SUD.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, Perc, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, LOUD, MID, OFFBEATS, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Cowbell, Perc, Bass808];

/// Le kick : le 1 et le 6, parfois le 10 ou le 3.
const KICKS: &[Choice] = &[
    way(
        40,
        &[hard(Kick, two(at(&[0, 6], 100), plus(at(&[0, 6], 100), &[14], 20)))],
    ),
    way(
        25,
        &[hard(Kick, two(at(&[0, 6], 100), plus(at(&[0, 6, 10], 100), &[14], 20)))],
    ),
    way(
        20,
        &[hard(Kick, two(at(&[0, 6], 100), plus(at(&[0, 3, 6], 100), &[14], 20)))],
    ),
    way(
        15,
        &[hard(
            Kick,
            two(at(&[0, 6, 10], 100), plus(at(&[0, 6, 10], 100), &[14], 20)),
        )],
    ),
];

/// Le clap sur le 2 et le 4, parfois doublé d'une caisse claire.
const CLAPS: &[Choice] = &[
    way(60, &[hard(Clap, same(BACKBEAT))]),
    way(40, &[hard(Clap, same(BACKBEAT)), light(Snare, same(BACKBEAT))]),
];

/// La charleston : rare, croches, noires ou entre les temps.
const HATS: &[Choice] = &[
    way(30, &[light(Hat, same(EIGHTHS))]),
    way(30, &[light(Hat, same(at(&[0, 4, 8, 12], 100)))]),
    way(20, &[light(Hat, same(OFFBEATS))]),
    way(20, &[]),
];

/// La cloche ou le stab, une boucle sur deux.
const BELLS: &[Choice] = &[
    way(50, &[]),
    way(25, &[light(Cowbell, same(at(&[0, 3, 6, 10], 100)))]),
    way(25, &[light(Cowbell, two(at(&[0, 6], 100), at(&[0, 6, 12, 14], 100)))]),
];

/// Les cris (« hey »), sur la piste des percussions.
const SHOUTS: &[Choice] = &[
    way(55, &[]),
    way(25, &[light(Perc, same(at(&[10], 80)))]),
    way(20, &[light(Perc, two([0; 16], at(&[6, 14], 90)))]),
];

/// La 808 : longue sur le kick, ou sa propre ligne.
const ON_KICK: Bass = Bass::OnKicks { most: 6, glide: 10 };
const BASSES: &[(u8, Bass)] = &[
    (65, ON_KICK),
    (
        35,
        Bass::Own {
            steps: two(at(&[0, 6], 100), plus(at(&[0, 6], 100), &[10, 14], 50)),
            len: 6,
            glide: 10,
        },
    ),
];

/// Les fins de phrase : le roulement de caisse claire du crunk.
const ENDINGS: &[Ending] = &[ending(55, Clap, Fill::None), ending(45, Clap, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, CLAPS, HATS, BELLS, SHOUTS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(at(&[0, 6], 100))),
        cell(Clap, same(BACKBEAT), LOUD, MID),
        off(Snare),
        cell(Hat, same(EIGHTHS), MID, SOFT),
        off(Cowbell),
        off(Perc),
    ],
    bass: ON_KICK,
    swing: 50,
    degrees: &[0, 0, 1, 3],
};

#[cfg(test)]
mod tests {
    use super::{CLAPS, KICKS};
    use crate::note::TrackKey::{Clap, Kick};

    #[test]
    fn the_crunk_bounce_is_on_one_and_the_and_of_two() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!(kick.steps[0] == 100 && kick.steps[6] == 100);
        }
        assert!(CLAPS.iter().all(|c| c.parts.iter().any(|p| p.key == Clap)));
    }
}
