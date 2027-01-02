//! Le pluggnb, version 4 : les ingrédients des six modèles de la version 2, assemblés en recette avec une forme
//! (`world/form.rs`). La version 3 mélangeait les mêmes modèles, mais répétait souvent ses deux mesures quatre fois.
//! Voir `docs/rythmes/PLUGGNB.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Perc, Snare};
use crate::world::data::brasil2::{kick, same};
use crate::world::data::grid::{CLAP_ON_THREE, EIGHTHS, at, plus};
use crate::world::data::pluggnb2;
use crate::world::recipe::{Choice, Ending, Recipe, ending, light, way};
use crate::world::spec::{Bass, Fill, Spec, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Perc, Bass808];

/// Les six grosses caisses lues.
const KICKS: &[Choice] = &[
    way(18, &[kick(two(at(&[0, 6], 100), plus(at(&[4], 100), &[14], 40)))]),
    way(17, &[kick(two(plus(at(&[0, 12], 100), &[6], 70), at(&[6, 10], 100)))]),
    way(17, &[kick(two(plus(at(&[0], 100), &[12], 35), at(&[4, 10], 100)))]),
    way(
        16,
        &[kick(two(
            plus(at(&[0], 100), &[12], 70),
            plus(at(&[10], 100), &[6], 60),
        ))],
    ),
    way(16, &[kick(two(plus(at(&[0, 12], 100), &[10], 60), at(&[4, 14], 100)))]),
    way(16, &[kick(two(at(&[0, 8], 100), plus(at(&[4, 10], 100), &[14], 55)))]),
];

const CLAPS: &[Choice] = &[way(100, &[CLAP_ON_THREE])];

/// La caisse claire en petites figures (les modèles), absente quatre fois sur dix.
const SNARES: &[Choice] = &[
    way(40, &[]),
    way(15, &[light(Snare, two(at(&[14, 15], 90), at(&[0, 2], 90)))]),
    way(15, &[light(Snare, two(at(&[10], 90), at(&[0, 2, 10, 12, 14], 75)))]),
    way(15, &[light(Snare, two(at(&[10, 12], 90), at(&[2, 6, 10, 12], 80)))]),
    way(15, &[light(Snare, two(at(&[10, 12], 90), at(&[2, 6], 90)))]),
];

/// La charleston des modèles : trouée, en rafales de doubles, ou en croches.
const HATS: &[Choice] = &[
    way(
        18,
        &[light(
            Hat,
            two(at(&[0, 2, 6, 8, 12, 14], 100), at(&[2, 6, 8, 12, 14], 100)),
        )],
    ),
    way(
        16,
        &[light(
            Hat,
            two(at(&[0, 1, 2, 3, 4, 5, 14, 15], 100), at(&[0, 1, 2, 3, 13, 14, 15], 100)),
        )],
    ),
    way(
        18,
        &[light(
            Hat,
            two(at(&[0, 4, 6, 10, 12, 14], 100), at(&[2, 4, 6, 10, 12, 14], 100)),
        )],
    ),
    way(
        18,
        &[light(
            Hat,
            two(at(&[0, 2, 4, 6, 10, 12], 100), at(&[2, 4, 6, 10, 14], 100)),
        )],
    ),
    way(30, &[light(Hat, same(EIGHTHS))]),
];

/// La percussion ou le rim des modèles, absent une fois sur deux.
const PERCS: &[Choice] = &[
    way(50, &[]),
    way(15, &[light(Perc, two(at(&[10], 90), at(&[14], 90)))]),
    way(10, &[light(Perc, two(at(&[2, 3, 4, 6], 80), at(&[14, 15], 80)))]),
    way(13, &[light(Perc, two(at(&[2, 10], 100), at(&[14], 100)))]),
    way(12, &[light(Perc, two(at(&[2, 10], 100), at(&[6], 100)))]),
];

/// La 808 longue, qui fait le grave.
const LONG: Bass = Bass::OnKicks { most: 16, glide: 25 };

/// La fin de phrase : un petit remplissage de caisse claire ou de charleston quand elles jouent.
const ENDINGS: &[Ending] = &[
    ending(50, Snare, Fill::PhraseEnd),
    ending(
        50,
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
    ingredients: &[KICKS, CLAPS, SNARES, HATS, PERCS],
    basses: &[(100, LONG)],
    endings: ENDINGS,
};

/// La fiche de la version, celle de la version 2.
pub const BASE: Spec = pluggnb2::YNGKANE;
