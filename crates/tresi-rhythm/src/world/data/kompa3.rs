//! Le kompa, version 3 : une recette avec une forme (`world/form.rs`), au vrai tempo du genre, 84 BPM (la version 2
//! jouait à 112, soit 84 × 4/3). Le squelette ne bouge pas : kick sur chaque temps, rim en 3 + 3 + 2, tom grave sur le
//! 6 et le 14. Autour, tout vit : la charleston (le « kale ») appuie le 3 + 3 + 2 et adoucit le reste, la conga grave
//! lance une descente toutes les deux mesures, la cloche et le shaker entrent et sortent.
//!
//! Lu dans quatre tutos FL Studio et mesuré sur trois batteries seules et des morceaux (T-Vice, Klass, Joé Dwèt Filé).
//! Voir `docs/rythmes/ZOUK.md`.

use crate::note::TrackKey::{self, Bass808, Conga, Cowbell, Hat, Kick, OpenHat, Rim, Shaker, Tom};
use crate::world::data::brasil2::same;
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SOFT, TRESILLO, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Rim, Tom, Hat, OpenHat, Cowbell, Conga, Shaker, Bass808];

/// Le kick : chaque temps, avec une levée de temps en temps.
const FLOOR: Part = hard(Kick, two(FOUR, plus(FOUR, &[14], 25)));
const KICKS: &[Choice] = &[way(100, &[FLOOR])];

/// Le rim : 3 + 3 + 2, les coups hors du kick appuyés (0, 3, 6, 8, 11, 14), ou la phrase « nou mele » de deux mesures
/// (0, 6, 11, 14 puis 3, 6, 11, 14).
const CROSS: [u8; 16] = plus(at(&[3, 6, 11, 14], 100), &[0, 8], 99);
const RIMS: &[Choice] = &[
    way(65, &[cell(Rim, two(CROSS, CROSS), LOUD, MID)]),
    way(
        35,
        &[cell(
            Rim,
            two(plus(at(&[6, 11, 14], 100), &[0], 99), at(&[3, 6, 11, 14], 100)),
            LOUD,
            MID,
        )],
    ),
];

/// Le tom grave : le 6 et le 14, avec une levée ou une réponse dans la seconde mesure.
const TOMS: &[Choice] = &[
    way(
        55,
        &[hard(
            Tom,
            two(at(&[6, 14], 100), plus(at(&[6, 14], 100), &[13, 15], 35)),
        )],
    ),
    way(
        25,
        &[hard(
            Tom,
            two(plus(at(&[14], 100), &[6], 60), plus(at(&[6, 14], 100), &[7], 50)),
        )],
    ),
    way(20, &[hard(Tom, two(at(&[6, 14], 100), at(&[6, 13, 14, 15], 100)))]),
];

/// Le « kale » : le 3 + 3 + 2 appuyé (100), les coups qui complètent le cinquillo doux (99).
const KALE: [u8; 16] = plus(TRESILLO, &[2, 5, 10, 13], 99);
/// Le « kale » ouvert : une fois toutes les deux mesures, sur le 14.
const OPEN: Part = light(OpenHat, two(at(&[14], 90), [0; 16]));
const HATS: &[Choice] = &[
    way(45, &[cell(Hat, same(KALE), MID, GHOST), OPEN]),
    way(
        20,
        &[
            cell(Hat, two(KALE, plus(TRESILLO, &[2, 5, 10, 13], 65)), MID, GHOST),
            light(OpenHat, same(at(&[6, 14], 80))),
        ],
    ),
    way(
        20,
        &[cell(Hat, two(TRESILLO, plus(TRESILLO, &[10, 13], 60)), MID, SOFT)],
    ),
    way(
        15,
        &[
            cell(
                Hat,
                two(plus(TRESILLO, &[2, 10], 99), plus(TRESILLO, &[2, 5, 15], 60)),
                MID,
                GHOST,
            ),
            OPEN,
        ],
    ),
];

/// La cloche : la phrase des deux sources qui s'accordent (0, 3, 4, 8, 10, 12), celle du zouk-kompa (0, 3, 8, 11),
/// ou 0, 3, 10 ; absente une fois sur cinq.
const BELLS: &[Choice] = &[
    way(40, &[light(Cowbell, same(plus(at(&[0, 4, 8, 12], 100), &[3, 10], 99)))]),
    way(
        20,
        &[light(
            Cowbell,
            two(at(&[0, 3, 8, 11], 100), plus(at(&[0, 3, 8, 11], 100), &[14], 60)),
        )],
    ),
    way(
        20,
        &[light(Cowbell, two(at(&[0, 3, 10], 100), at(&[0, 3, 10, 12], 100)))],
    ),
    way(20, &[]),
];

/// Les congas, la réponse du kompa : des appels courts, puis une descente toutes les deux mesures.
const CONGAS: &[Choice] = &[
    way(
        35,
        &[light(
            Conga,
            two(
                at(&[0, 1, 15], 100),
                plus(at(&[0, 1, 12, 13, 14, 15], 100), &[9, 10, 11], 99),
            ),
        )],
    ),
    way(
        25,
        &[light(
            Conga,
            two(
                plus(at(&[6, 12, 14], 100), &[11, 13], 50),
                plus(at(&[6, 12, 14], 100), &[9, 10, 11, 13, 15], 65),
            ),
        )],
    ),
    way(
        20,
        &[light(
            Conga,
            two(
                plus(at(&[4, 6, 14], 100), &[1, 2], 55),
                plus(at(&[4, 6, 14], 100), &[7, 9], 70),
            ),
        )],
    ),
    way(
        20,
        &[light(
            Conga,
            two(
                plus(at(&[4, 8], 100), &[14], 50),
                plus(at(&[4, 8, 11], 100), &[14, 15], 60),
            ),
        )],
    ),
];

/// Le shaker, une boucle sur deux : les doubles croches, avec des trous, ou les croches.
const SHAKERS: &[Choice] = &[
    way(50, &[]),
    way(
        30,
        &[cell(
            Shaker,
            same([99, 60, 100, 60, 99, 60, 100, 60, 99, 60, 100, 60, 99, 60, 100, 60]),
            SOFT,
            GHOST,
        )],
    ),
    way(
        20,
        &[cell(
            Shaker,
            same([99, 0, 100, 0, 99, 0, 100, 40, 99, 0, 100, 0, 99, 0, 100, 40]),
            SOFT,
            GHOST,
        )],
    ),
];

/// La basse du kompa : sur le 1, l'avant du 3 et le 3, avec une marche qui change.
const WALKING: Bass = Bass::Own {
    steps: two(
        plus(at(&[0, 6, 8], 100), &[12, 14], 60),
        plus(at(&[0, 6, 8], 100), &[4, 11, 14], 55),
    ),
    len: 3,
    glide: 10,
};
const BASSES: &[(u8, Bass)] = &[
    (55, WALKING),
    (
        30,
        Bass::Own {
            steps: two(
                plus(at(&[0, 3, 6], 100), &[8, 12], 60),
                plus(at(&[0, 6, 8], 100), &[11, 14], 70),
            ),
            len: 3,
            glide: 0,
        },
    ),
    (15, Bass::OnKicks { most: 4, glide: 10 }),
];

/// Les pistes qui peuvent finir la phrase par un remplissage.
const ENDINGS: &[Ending] = &[
    ending(40, Tom, Fill::PhraseEnd),
    ending(40, Conga, Fill::PhraseEnd),
    ending(20, Rim, Fill::PhraseEnd),
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, RIMS, TOMS, HATS, BELLS, CONGAS, SHAKERS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : le squelette et une façon de chaque ingrédient.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        FLOOR,
        cell(Rim, same(CROSS), LOUD, MID),
        hard(Tom, same(at(&[6, 14], 100))),
        cell(Hat, same(KALE), MID, GHOST),
        OPEN,
        light(Cowbell, same(at(&[0, 3, 4, 8, 10, 12], 100))),
        light(Conga, same(at(&[0, 1, 15], 100))),
        crate::world::data::brasil2::off(Shaker),
    ],
    bass: WALKING,
    swing: 50,
    degrees: &[0, 0, 7, 5, 12],
};

#[cfg(test)]
mod tests {
    use super::{CONGAS, HATS, KALE, KICKS, RIMS, TOMS};
    use crate::note::TrackKey::{Conga, Hat, Kick, Rim, Tom};

    /// Ce que les quatre tutos ont en commun : le kick sur chaque temps, le rim sur 6, 11 et 14, le tom sur le 14.
    #[test]
    fn the_kompa_skeleton_never_moves() {
        let kick = KICKS[0].parts.iter().find(|p| p.key == Kick).expect("un kick");
        assert!((0..32).step_by(4).all(|i| kick.steps[i] == 100));
        for choice in RIMS {
            let rim = choice.parts.iter().find(|p| p.key == Rim).expect("un rim");
            assert!([6, 11, 14, 22, 27, 30].iter().all(|&i| rim.steps[i] == 100));
        }
        for choice in TOMS {
            let tom = choice.parts.iter().find(|p| p.key == Tom).expect("un tom");
            assert!(tom.steps[14] == 100 && tom.steps[30] == 100);
        }
    }

    /// Le « kale » a deux forces, et les congas ne répètent jamais la même mesure.
    #[test]
    fn the_hat_breathes_and_the_congas_answer() {
        assert!(KALE[3] == 100 && KALE[2] == 99 && KALE[1] == 0);
        assert!(HATS.iter().all(|c| c.parts.iter().any(|p| p.key == Hat)));
        for choice in CONGAS {
            let conga = choice.parts.iter().find(|p| p.key == Conga).expect("des congas");
            assert_ne!(conga.steps[..16], conga.steps[16..]);
        }
    }
}
