//! La house, la tech house, le UK garage et la drum and bass, versions 4 : les versions 3 avec leurs percussions. La
//! « percussion vague » des versions 2 devient un instrument nommé : des congas pour la house, la tech house et le
//! garage ; un rim et un shaker très doux pour la drum and bass. Voir `docs/rythmes/INSTRUMENTS.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{GHOST, SOFT, at, plus};
use crate::world::data::{house3, uk3, ukgarage2};
use crate::world::recipe::{Choice, Recipe, way};
use crate::world::spec::{Part, Spec, cell, two};

/// Des congas sous la batterie, sur les pas que le kick et le clap laissent libres.
const fn skins(steps: [u8; 32]) -> Part {
    cell(Conga, steps, SOFT, GHOST)
}

/// Les congas de la house : un appel de deux mesures, absentes une fois sur deux.
const CONGAS: &[Choice] = &[
    way(50, &[]),
    way(20, &[skins(two(at(&[3, 6, 11], 100), at(&[3, 6, 11, 14, 15], 100)))]),
    way(
        15,
        &[skins(two(
            plus(at(&[6, 14], 100), &[7], 99),
            plus(at(&[3, 6, 14], 100), &[7, 15], 99),
        ))],
    ),
    way(15, &[skins(two([0; 16], at(&[10, 11, 14], 100)))]),
];

/// Les pistes de la house.
const HOUSE: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Shaker, Conga, Bass808];

/// La recette de la house.
pub const HOUSE_RECIPE: Recipe = Recipe {
    tracks: HOUSE,
    ingredients: &[
        house3::RECIPE.ingredients[0],
        house3::RECIPE.ingredients[1],
        house3::RECIPE.ingredients[2],
        house3::RECIPE.ingredients[3],
        house3::RECIPE.ingredients[4],
        CONGAS,
    ],
    ..house3::RECIPE
};

/// La fiche de la house.
pub const HOUSE_BASE: Spec = Spec {
    tracks: HOUSE,
    parts: &[
        house3::BASE.parts[0],
        house3::BASE.parts[1],
        off(Snare),
        off(Hat),
        house3::BASE.parts[4],
        off(Shaker),
        off(Conga),
    ],
    ..house3::BASE
};

/// Les pistes de la tech house.
const TECH: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Rim, Shaker, Conga, Bass808];

/// La recette de la tech house.
pub const TECH_RECIPE: Recipe = Recipe {
    tracks: TECH,
    ingredients: &[
        house3::TECH_RECIPE.ingredients[0],
        house3::TECH_RECIPE.ingredients[1],
        house3::TECH_RECIPE.ingredients[2],
        house3::TECH_RECIPE.ingredients[3],
        house3::TECH_RECIPE.ingredients[4],
        CONGAS,
    ],
    ..house3::TECH_RECIPE
};

/// La fiche de la tech house.
pub const TECH_BASE: Spec = Spec {
    tracks: TECH,
    parts: &[
        house3::TECH_BASE.parts[0],
        house3::TECH_BASE.parts[1],
        off(Snare),
        off(Hat),
        house3::TECH_BASE.parts[4],
        house3::TECH_BASE.parts[5],
        off(Shaker),
        off(Conga),
    ],
    ..house3::TECH_BASE
};

/// Les pistes du garage.
const GARAGE: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Rim, Shaker, Conga, Bass808];

/// Les congas du garage, au swing du 2-step : le coup du « et » du 4, qui ramène au 1, ou une réponse courte.
const SKIPS: &[Choice] = &[
    way(55, &[]),
    way(
        25,
        &[ukgarage2::swung(skins(two([0; 16], plus(at(&[14], 100), &[13], 60))))],
    ),
    way(20, &[ukgarage2::swung(skins(two(at(&[7], 100), at(&[7, 14], 100))))]),
];

/// La recette du garage.
pub const GARAGE_RECIPE: Recipe = Recipe {
    tracks: GARAGE,
    ingredients: &[
        uk3::GARAGE_RECIPE.ingredients[0],
        uk3::GARAGE_RECIPE.ingredients[1],
        uk3::GARAGE_RECIPE.ingredients[2],
        uk3::GARAGE_RECIPE.ingredients[3],
        uk3::GARAGE_RECIPE.ingredients[4],
        SKIPS,
    ],
    ..uk3::GARAGE_RECIPE
};

/// La fiche du garage.
pub const GARAGE_BASE: Spec = Spec {
    tracks: GARAGE,
    parts: &[
        uk3::GARAGE_BASE.parts[0],
        uk3::GARAGE_BASE.parts[1],
        off(Hat),
        uk3::GARAGE_BASE.parts[3],
        off(Rim),
        off(Shaker),
        off(Conga),
    ],
    ..uk3::GARAGE_BASE
};

/// Les pistes de la drum and bass.
const DNB: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Rim, Shaker, Bass808];

/// Le rim de la drum and bass, doux, sur des pas que la caisse claire et ses fantômes laissent ; une fois sur trois.
const RIMS: &[Choice] = &[
    way(65, &[]),
    way(20, &[cell(Rim, two(at(&[3], 100), at(&[3, 14], 100)), SOFT, GHOST)]),
    way(15, &[cell(Rim, two([0; 16], at(&[6, 11], 100)), SOFT, GHOST)]),
];

/// Le shaker de la drum and bass, entre les coups de la charleston, à peine audible.
const SHAKERS: &[Choice] = &[
    way(60, &[]),
    way(
        25,
        &[cell(
            Shaker,
            same(at(&[1, 3, 5, 7, 9, 11, 13, 15], 99)),
            GHOST,
            (22, 38),
        )],
    ),
    way(15, &[cell(Shaker, same(at(&[3, 7, 11, 15], 99)), GHOST, (22, 38))]),
];

/// La recette de la drum and bass.
pub const DNB_RECIPE: Recipe = Recipe {
    tracks: DNB,
    ingredients: &[
        uk3::DNB_RECIPE.ingredients[0],
        uk3::DNB_RECIPE.ingredients[1],
        uk3::DNB_RECIPE.ingredients[2],
        uk3::DNB_RECIPE.ingredients[3],
        RIMS,
        SHAKERS,
    ],
    ..uk3::DNB_RECIPE
};

/// La fiche de la drum and bass.
pub const DNB_BASE: Spec = Spec {
    tracks: DNB,
    parts: &[
        uk3::DNB_BASE.parts[0],
        off(Clap),
        uk3::DNB_BASE.parts[2],
        uk3::DNB_BASE.parts[3],
        off(OpenHat),
        off(Rim),
        off(Shaker),
    ],
    ..uk3::DNB_BASE
};

#[cfg(test)]
mod tests {
    use super::{CONGAS, skins};
    use crate::note::TrackKey::Conga;

    #[test]
    fn the_congas_leave_the_kick_and_the_clap_alone() {
        assert_eq!(skins([0; 32]).key, Conga);
        for part in CONGAS.iter().flat_map(|c| c.parts) {
            assert!((0..32).step_by(4).all(|i| part.steps[i] == 0));
        }
    }
}
