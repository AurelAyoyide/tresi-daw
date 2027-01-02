//! Le drift phonk, version 4 : une recette (`world/recipe.rs`). Le squelette est celui de la house : kick sur les
//! quatre temps, clap sur le 2 et le 4, charleston ouverte entre les temps ; la cloche fait le reste. Mesuré sur
//! treize morceaux (Kordhell, Interworld, SHADXWBXRN, MC ORSEN, ONIMXRU, Hensonn) et lu dans deux remakes FL Studio ;
//! les façons de la cloche suivent leur part dans 120 MIDI du kit `raw-phonk`. Voir `docs/rythmes/DRIFT-PHONK.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, FOUR, GHOST, LOUD, MID, OFFBEATS, SOFT, TRESILLO, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Perc, Cowbell, Bass808];

/// Une façon de faire.
pub(super) const fn way(weight: u8, parts: &'static [Part]) -> Choice {
    Choice { weight, parts }
}

/// Un coup de grosse caisse, de clap ou de cloche.
pub(super) const fn hard(key: TrackKey, steps: [u8; 32]) -> Part {
    cell(key, steps, LOUD, MID)
}

/// Une charleston ou un petit son.
pub(super) const fn light(key: TrackKey, steps: [u8; 32]) -> Part {
    cell(key, steps, MID, SOFT)
}

/// Une charleston fermée tout doux, qui remplit sans se montrer.
const fn faint(steps: [u8; 32]) -> Part {
    cell(Hat, steps, SOFT, GHOST)
}

/// Le kick sur chaque temps ; les levées sont rares et en fin de mesure.
const KICKS: &[Choice] = &[
    way(45, &[hard(Kick, two(FOUR, plus(FOUR, &[14], 20)))]),
    way(25, &[hard(Kick, two(FOUR, plus(FOUR, &[14], 60)))]),
    way(15, &[hard(Kick, two(FOUR, plus(FOUR, &[10], 50)))]),
    way(15, &[hard(Kick, two(plus(FOUR, &[14], 30), plus(FOUR, &[10, 14], 30)))]),
];

const CLAP: Part = hard(Clap, same(BACKBEAT));

/// Le clap sur le 2 et le 4, parfois doublé d'une caisse claire (une fois par mesure dans le remake de Dope Track).
const BACKBONE: &[Choice] = &[
    way(55, &[CLAP]),
    way(20, &[CLAP, light(Snare, same(at(&[4], 100)))]),
    way(10, &[CLAP, light(Snare, same(BACKBEAT))]),
    way(15, &[hard(Clap, two(BACKBEAT, plus(BACKBEAT, &[14], 35)))]),
];

const OPEN: Part = light(OpenHat, same(OFFBEATS));

/// La charleston : ouverte entre les temps, seule ou sur des doubles croches douces ; sinon fermée, entre les temps.
const HATS: &[Choice] = &[
    way(45, &[OPEN]),
    way(
        25,
        &[
            OPEN,
            faint(same([99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45, 99, 45, 0, 45])),
        ],
    ),
    way(15, &[light(Hat, two(OFFBEATS, plus(OFFBEATS, &[15], 35)))]),
    way(
        15,
        &[
            light(Hat, two(OFFBEATS, at(&[2, 6, 10], 100))),
            light(OpenHat, two([0; 16], at(&[14], 100))),
        ],
    ),
];

/// Les petits sons : absents une boucle sur deux.
const PERCS: &[Choice] = &[
    way(50, &[]),
    way(25, &[light(Perc, same(plus(at(&[2], 90), &[5], 80)))]),
    way(15, &[light(Perc, two([0; 16], plus(at(&[13], 70), &[15], 50)))]),
    way(10, &[light(Perc, two(at(&[6], 80), plus(at(&[6], 80), &[14], 60)))]),
];

/// La cloche, toujours là : d'abord les croches, puis les découpes en 3.
const BELLS: &[Choice] = &[
    way(18, &[hard(Cowbell, two(EIGHTHS, plus(EIGHTHS, &[5, 9], 35)))]),
    way(
        14,
        &[hard(
            Cowbell,
            two(
                plus(EIGHTHS, &[12, 14], 60),
                plus(at(&[0, 2, 4, 6, 8, 10], 100), &[1, 12, 14], 55),
            ),
        )],
    ),
    way(12, &[hard(Cowbell, two(TRESILLO, plus(TRESILLO, &[2, 12], 40)))]),
    way(
        12,
        &[hard(
            Cowbell,
            two(
                at(&[0, 6, 7, 10, 12, 14], 100),
                plus(at(&[0, 6, 7, 10, 12, 14], 100), &[4, 13], 45),
            ),
        )],
    ),
    way(
        12,
        &[hard(
            Cowbell,
            two(
                at(&[0, 3, 6, 8, 10, 12, 14], 100),
                plus(at(&[0, 3, 6, 8, 10, 12], 100), &[14, 15], 50),
            ),
        )],
    ),
    way(
        7,
        &[hard(
            Cowbell,
            two(
                at(&[0, 4, 7, 10, 12, 14], 100),
                plus(at(&[0, 4, 6, 7, 10, 12], 100), &[14], 50),
            ),
        )],
    ),
    way(
        6,
        &[hard(
            Cowbell,
            two(
                at(&[0, 3, 6, 9, 12, 14], 100),
                plus(at(&[0, 3, 6, 9, 12], 100), &[14], 50),
            ),
        )],
    ),
    way(5, &[hard(Cowbell, two(FOUR, plus(FOUR, &[2, 6, 10, 14], 50)))]),
    way(4, &[hard(Cowbell, two([99; 16], plus([99; 16], &[13, 15], 50)))]),
    way(
        10,
        &[hard(
            Cowbell,
            two(
                plus(plus(at(&[0, 6], 100), &[10, 12, 14], 70), &[3, 4], 45),
                plus(plus(at(&[0, 6], 100), &[10, 12, 14], 70), &[2, 4, 7, 8], 45),
            ),
        )],
    ),
];

/// La 808 : sur chaque kick (remake de Murder in My Mind), pompée entre les temps (Shadow), ou tenue.
const BASSES: &[(u8, Bass)] = &[
    (55, ON_BEATS),
    (
        25,
        Bass::Own {
            steps: two(plus(OFFBEATS, &[0], 100), OFFBEATS),
            len: 2,
            glide: 10,
        },
    ),
    (
        20,
        Bass::Own {
            steps: two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[12], 45)),
            len: 8,
            glide: 20,
        },
    ),
];

const ON_BEATS: Bass = Bass::OnKicks { most: 4, glide: 15 };

/// Une fin de phrase.
pub(super) const fn ending(weight: u8, key: TrackKey, fill: Fill) -> Ending {
    Ending { weight, key, fill }
}

/// Les fins de phrase : rien le plus souvent, un roulement de clap (Dope Track), parfois la charleston.
const ENDINGS: &[Ending] = &[
    ending(55, Clap, Fill::None),
    ending(33, Clap, Fill::PhraseEnd),
    ending(
        12,
        Hat,
        Fill::Rolls {
            most: 2,
            triplet: false,
        },
    ),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, BACKBONE, HATS, PERCS, BELLS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon (pistes exportées et réglages).
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(FOUR)),
        CLAP,
        off(Snare),
        off(Hat),
        OPEN,
        off(Perc),
        hard(Cowbell, same(EIGHTHS)),
    ],
    bass: ON_BEATS,
    swing: 50,
    degrees: &[0, 0, 0, 1, 3, -2],
};

#[cfg(test)]
mod tests {
    use super::{KICKS, RECIPE, ending, faint, hard, light, way};
    use crate::note::TrackKey::{Clap, Cowbell, Hat, Kick, Perc};
    use crate::world::spec::Fill;

    #[test]
    fn the_helpers_build_what_they_name() {
        let parts = Box::leak(Box::new([hard(Clap, [0; 32]), light(Perc, [0; 32]), faint([0; 32])]));
        assert_eq!(way(3, parts).weight, 3);
        assert_eq!((parts[0].key, parts[1].key, parts[2].key), (Clap, Perc, Hat));
        assert_eq!(ending(5, Clap, Fill::None).key, Clap);
    }

    /// Le squelette mesuré dans les treize morceaux ne dépend d'aucun tirage.
    #[test]
    fn the_kick_is_on_every_beat_and_the_bell_always_plays() {
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert!((0..32).step_by(4).all(|i| kick.steps[i] == 100));
        }
        let bells = RECIPE.ingredients[4];
        assert!(
            bells
                .iter()
                .all(|c| c.parts.iter().any(|p| p.key == Cowbell && p.steps[0] >= 99))
        );
    }
}
