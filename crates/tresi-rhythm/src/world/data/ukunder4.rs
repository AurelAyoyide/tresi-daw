//! Le rap UK underground, version 4 : une recette (`world/recipe.rs`). Les façons de faire viennent de ce que les
//! sources ont en commun (onze partitions de « Rebel » d'`EsDeeKid`, deux tutos `EsDeeKid`, deux tutos Fakemink) ;
//! aucune boucle ne rejoue un morceau. Les poids suivent la fréquence de chaque façon dans ces sources. Voir
//! `docs/rythmes/UK-UNDERGROUND.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Snare, Tom};
use crate::world::data::brasil2::off;
use crate::world::data::grid::{CLAP_ON_THREE, EIGHTHS, LOUD, MID, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes, celles de la version 3.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Tom, Perc, Rim, Cowbell, Bass808];

/// La caisse claire d'un socle.
const fn snare(steps: [u8; 32]) -> Part {
    cell(Snare, steps, LOUD, MID)
}

/// Le kick.
const fn kick(steps: [u8; 32]) -> Part {
    cell(Kick, steps, LOUD, MID)
}

/// Un petit son ou une charleston.
const fn colour(key: TrackKey, steps: [u8; 32]) -> Part {
    cell(key, steps, MID, SOFT)
}

/// Une façon de faire.
const fn way(weight: u8, parts: &'static [Part]) -> Choice {
    Choice { weight, parts }
}

const SILENT: [u8; 16] = [0; 16];

/// La caisse claire grave en 3+3+2 et sa réponse.
const TRESILLO: Part = snare(two(at(&[0, 6, 12], 100), plus(at(&[2, 4, 10], 100), &[14], 20)));

/// Le socle : le clap sur le 3 et la caisse claire. La première est la plus fréquente (trois morceaux, deux tutos).
const BACKBONE: &[Choice] = &[
    way(30, &[CLAP_ON_THREE, TRESILLO]),
    way(
        8,
        &[
            CLAP_ON_THREE,
            snare(two(at(&[0, 6, 12], 100), plus(at(&[4, 8, 10], 100), &[2], 25))),
        ],
    ),
    way(
        8,
        &[snare(two(
            plus(at(&[8], 100), &[14], 20),
            plus(at(&[8], 100), &[6], 35),
        ))],
    ),
    way(
        8,
        &[
            CLAP_ON_THREE,
            snare(two(plus(at(&[8], 100), &[2], 20), plus(at(&[12], 100), &[6], 25))),
        ],
    ),
    way(
        8,
        &[CLAP_ON_THREE, snare(two(at(&[14], 60), plus(at(&[6], 40), &[2], 30)))],
    ),
    way(
        10,
        &[
            CLAP_ON_THREE,
            snare(two(plus(at(&[0, 12], 100), &[6], 25), at(&[4, 10], 100))),
        ],
    ),
    way(8, &[snare(two(at(&[6, 12], 100), plus(at(&[4, 10], 100), &[14], 25)))]),
    way(
        10,
        &[
            CLAP_ON_THREE,
            snare(two(at(&[2], 70), plus(at(&[2, 10], 100), &[14], 30))),
        ],
    ),
    way(
        6,
        &[
            CLAP_ON_THREE,
            snare(two(plus(at(&[2, 6, 10], 100), &[3, 13], 60), at(&[0, 2, 6, 10], 100))),
        ],
    ),
];

/// Le kick : absent de la plupart des morceaux (la 808 tient le grave).
const KICKS: &[Choice] = &[
    way(55, &[]),
    way(10, &[kick(two(at(&[0], 100), at(&[4], 100)))]),
    way(10, &[kick(two(plus(at(&[0], 100), &[14], 70), at(&[4], 100)))]),
    way(10, &[kick(two(at(&[0, 12], 100), at(&[2, 10], 100)))]),
    way(
        8,
        &[kick(two(
            plus(at(&[0, 6], 100), &[12], 30),
            plus(at(&[4], 100), &[0, 12], 50),
        ))],
    ),
    way(7, &[kick(two(at(&[0], 100), SILENT))]),
];

/// La charleston : absente, en croches, en doubles croches ou en grappes trouées.
const HATS: &[Choice] = &[
    way(50, &[]),
    way(18, &[colour(Hat, two(EIGHTHS, plus(EIGHTHS, &[5], 40)))]),
    way(10, &[colour(Hat, [100; 32])]),
    way(
        22,
        &[colour(
            Hat,
            two(
                plus(at(&[0, 1, 2, 8, 9, 12], 100), &[3, 4, 14], 50),
                plus(at(&[0, 2, 6, 8, 12], 100), &[4, 10, 13], 50),
            ),
        )],
    ),
];

/// La charleston ouverte, rare.
const OPENS: &[Choice] = &[
    way(80, &[]),
    way(10, &[colour(OpenHat, two(at(&[12], 100), at(&[12], 60)))]),
    way(10, &[colour(OpenHat, two(SILENT, plus(at(&[4], 100), &[12], 30)))]),
];

/// La voix rythmique (un petit échantillon).
const VOICES: &[Choice] = &[
    way(40, &[]),
    way(20, &[colour(Perc, two(at(&[4, 12], 100), at(&[4, 12], 100)))]),
    way(25, &[colour(Perc, two(SILENT, plus(at(&[12], 100), &[2], 30)))]),
    way(15, &[colour(Perc, two(SILENT, plus(at(&[4], 100), &[12], 30)))]),
];

/// Le tom ou le coup de pied au sol.
const TOMS: &[Choice] = &[
    way(75, &[]),
    way(13, &[colour(Tom, two(at(&[0], 100), at(&[0], 100)))]),
    way(12, &[colour(Tom, two(SILENT, plus(at(&[0, 8], 100), &[10, 13], 35)))]),
];

/// Le triangle ou le petit clic.
const RIMS: &[Choice] = &[
    way(75, &[]),
    way(13, &[colour(Rim, two(at(&[0], 100), at(&[0], 40)))]),
    way(12, &[colour(Rim, two(at(&[8], 100), plus(at(&[0, 8], 100), &[2], 30)))]),
];

/// La cloche, dans un morceau sur onze.
const BELLS: &[Choice] = &[
    way(90, &[]),
    way(10, &[colour(Cowbell, two(SILENT, at(&[0, 6, 12], 100)))]),
];

/// Une ligne de 808 tenue, avec une levée de temps en temps en fin de cellule.
const fn low(first: [u8; 16], second: [u8; 16]) -> Bass {
    Bass::Own {
        steps: two(first, plus(second, &[14], 25)),
        len: 16,
        glide: 10,
    }
}

const LOW_ONCE: Bass = low(at(&[0], 100), at(&[0], 100));

/// Les lignes de 808.
const BASSES: &[(u8, Bass)] = &[
    (30, LOW_ONCE),
    (30, low(at(&[0], 100), at(&[4], 100))),
    (10, low(plus(at(&[0], 100), &[6, 12], 80), at(&[4], 100))),
    (10, low(at(&[0, 10, 14], 100), at(&[4], 100))),
    (10, low(at(&[0, 14], 100), at(&[4], 100))),
    (10, low(at(&[0, 12], 100), plus(at(&[0], 100), &[12], 70))),
];

/// Les fins de phrase : le plus souvent rien, parfois un roulement de caisse claire ou de charleston.
const ENDINGS: &[Ending] = &[
    Ending {
        weight: 60,
        key: Snare,
        fill: Fill::None,
    },
    Ending {
        weight: 12,
        key: Snare,
        fill: Fill::Rolls { most: 2, triplet: true },
    },
    Ending {
        weight: 10,
        key: Snare,
        fill: Fill::PhraseEnd,
    },
    Ending {
        weight: 18,
        key: Hat,
        fill: Fill::Rolls { most: 3, triplet: true },
    },
];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[BACKBONE, KICKS, HATS, OPENS, TOMS, VOICES, RIMS, BELLS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon (pistes exportées et réglages).
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        off(Kick),
        CLAP_ON_THREE,
        TRESILLO,
        off(Hat),
        off(OpenHat),
        off(Tom),
        off(Perc),
        off(Rim),
        off(Cowbell),
    ],
    bass: LOW_ONCE,
    swing: 50,
    degrees: &[0, 0, 0, 0, -2, 1],
};

#[cfg(test)]
mod tests {
    use super::{RECIPE, colour, kick, low, snare, way};
    use crate::note::TrackKey::Perc;

    #[test]
    fn the_helpers_build_what_they_name() {
        let parts = Box::leak(Box::new([kick([0; 32]), snare([0; 32]), colour(Perc, [0; 32])]));
        assert_eq!(way(3, parts).weight, 3);
        assert_ne!(low([0; 16], [0; 16]), low([100; 16], [0; 16]));
        assert_eq!(RECIPE.ingredients.len(), 8);
    }
}
