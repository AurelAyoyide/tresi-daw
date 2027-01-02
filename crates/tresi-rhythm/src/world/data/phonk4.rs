//! La phonk sombre, version 4, et le phonk brésilien, version 5 : les ingrédients de leurs modèles (`phonkus`, `phonk2`,
//! `phonk3`), assemblés en recette avec une forme (`world/form.rs`). Les versions d'avant répétaient souvent leurs deux
//! mesures. Voir `docs/rythmes/MEMPHIS.md` et `PHONK-BRESILIEN.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc};
use crate::world::data::brasil2::{kick, off, same};
use crate::world::data::grid::{CLAP_ON_THREE, EIGHTHS, FOUR, at, plus};
use crate::world::data::phonk2::{self, bell};
use crate::world::data::phonkus;
use crate::world::recipe::{Choice, Ending, Recipe, ending, light, way};
use crate::world::spec::{Bass, Fill, Spec, two};

/// Les pistes de la phonk sombre.
const DARK: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Cowbell, Bass808];

/// Les cinq grosses caisses lues (LULLABY, RUNNIN, `PARI$`, et les deux tutos).
const DARK_KICKS: &[Choice] = &[
    way(20, &[kick(two(at(&[0, 6, 12], 100), at(&[4], 100)))]),
    way(20, &[kick(two(at(&[0, 10, 12], 100), at(&[4, 10, 12], 100)))]),
    way(20, &[kick(two(at(&[0, 2, 4, 6, 12], 100), at(&[4, 12], 100)))]),
    way(20, &[kick(two(at(&[0, 6, 12], 100), at(&[0, 10, 14], 100)))]),
    way(20, &[kick(two(at(&[0, 6, 12], 100), at(&[2, 4], 100)))]),
];

/// La charleston : des croches, avec les doubles croches lues dans les MIDI.
const DARK_HATS: &[Choice] = &[
    way(30, &[light(Hat, same(EIGHTHS))]),
    way(
        25,
        &[light(
            Hat,
            two(plus(EIGHTHS, &[13, 15], 90), plus(EIGHTHS, &[5, 7, 13, 15], 90)),
        )],
    ),
    way(25, &[light(Hat, two(EIGHTHS, plus(EIGHTHS, &[13], 80)))]),
    way(20, &[light(Hat, two(EIGHTHS, plus(EIGHTHS, &[5, 7], 90)))]),
];

/// L'ouverte en fin de mesure, un accent ; absente trois fois sur cinq.
const DARK_OPENS: &[Choice] = &[
    way(60, &[]),
    way(25, &[light(OpenHat, two([0; 16], at(&[14], 100)))]),
    way(15, &[light(OpenHat, two(at(&[6], 100), [0; 16]))]),
];

/// La cloche : les cinq sources n'en ont pas, le reste du genre en est plein ; une boucle sur cinq.
const DARK_BELLS: &[Choice] = &[
    way(80, &[]),
    way(10, &[light(Cowbell, two(at(&[0, 6, 12], 100), at(&[2, 8], 100)))]),
    way(10, &[light(Cowbell, two(at(&[0, 4, 7], 100), at(&[0, 4, 6, 14], 100)))]),
];

/// La recette de la phonk sombre ; aucune source ne finit par un roulement.
pub const DARK_RECIPE: Recipe = Recipe {
    tracks: DARK,
    ingredients: &[
        DARK_KICKS,
        &[way(100, &[CLAP_ON_THREE])],
        DARK_HATS,
        DARK_OPENS,
        DARK_BELLS,
    ],
    basses: &[(100, phonkus::LULLABY.bass)],
    endings: &[ending(100, Clap, Fill::None)],
};

/// La fiche de la phonk sombre.
pub const DARK_BASE: Spec = Spec {
    tracks: DARK,
    parts: &[
        phonkus::LULLABY.parts[0],
        phonkus::LULLABY.parts[1],
        phonkus::LULLABY.parts[2],
        off(OpenHat),
        off(Cowbell),
    ],
    ..phonkus::LULLABY
};

/// Le grave du phonk brésilien : sur chaque temps avec ses levées, ou une grosse 808 sur le 1.
const BR_KICKS: &[Choice] = &[
    way(20, &[kick(two(plus(FOUR, &[3], 99), plus(FOUR, &[3, 10, 11], 45)))]),
    way(20, &[kick(two(FOUR, plus(FOUR, &[14], 75)))]),
    way(15, &[kick(same(plus(FOUR, &[6, 14], 45)))]),
    way(15, &[kick(same(plus(at(&[0], 100), &[4, 8, 12, 14], 55)))]),
    way(15, &[kick(same(plus(at(&[0], 100), &[3, 6], 55)))]),
    way(15, &[kick(two(plus(at(&[0], 100), &[4, 9], 40), at(&[0], 100)))]),
];

/// La cloche, la mélodie du genre : la clave 0, 3, 6, 10 et ses voisines, ou les croches.
const BR_BELLS: &[Choice] = &[
    way(25, &[bell(same(plus(at(&[0, 3, 6, 10], 100), &[14], 50)))]),
    way(
        15,
        &[bell(two(
            at(&[0, 3, 6, 10, 12, 14], 100),
            at(&[0, 3, 6, 8, 10, 12, 14], 100),
        ))],
    ),
    way(
        15,
        &[bell(two(
            plus(at(&[0, 3, 6], 100), &[2, 8, 14], 60),
            plus(at(&[3, 6, 10, 12], 100), &[14], 60),
        ))],
    ),
    way(15, &[bell(two(at(&[0, 10, 12], 100), at(&[0, 3, 6, 8, 10, 12], 100)))]),
    way(
        15,
        &[bell(two(
            plus(at(&[0, 2, 4, 8], 100), &[15], 60),
            plus(at(&[0, 2, 4, 6], 100), &[13], 60),
        ))],
    ),
    way(15, &[bell(same(plus(at(&[0, 4, 6, 8, 10, 12], 100), &[5, 13], 60)))]),
];

/// Le clap, à part une fois sur trois ; les petites frappes, plus rares encore.
const BR_CLAPS: &[Choice] = &[
    way(65, &[]),
    way(15, &[light(Clap, same(at(&[10], 100)))]),
    way(10, &[light(Clap, same(at(&[11, 15], 99)))]),
    way(10, &[light(Clap, same(at(&[2, 12], 100)))]),
];
const BR_PERCS: &[Choice] = &[
    way(65, &[]),
    way(20, &[light(Perc, two(at(&[15], 99), at(&[7], 99)))]),
    way(15, &[light(Perc, two([0; 16], at(&[15], 99)))]),
];

/// La 808 saturée sur les kicks.
const SATURATED: Bass = phonk2::XONADA.bass;
const BR_ENDINGS: &[Ending] = &[ending(50, Cowbell, Fill::PhraseEnd), ending(50, Clap, Fill::None)];

/// La recette du phonk brésilien.
pub const BR_RECIPE: Recipe = Recipe {
    tracks: phonk2::XONADA.tracks,
    ingredients: &[BR_KICKS, BR_CLAPS, BR_BELLS, BR_PERCS],
    basses: &[(100, SATURATED)],
    endings: BR_ENDINGS,
};
