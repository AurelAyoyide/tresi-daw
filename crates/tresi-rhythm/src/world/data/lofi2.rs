//! Le lo-fi, version 2 : une recette (`world/recipe.rs`). La caisse claire sur le 2 et le 4, un kick paresseux, une
//! charleston en croches ou en noires, le tout swingué. Mesuré sur sept morceaux de 67 à 90 BPM et lu dans un tuto FL
//! Studio (kick 0 et 8, puis 0, 6, 10 ; bouton de swing). Voir `docs/rythmes/RAP-SUD.md`.

use crate::note::TrackKey::{self, Bass808, Hat, Kick, OpenHat, Perc, Rim, Snare};
use crate::world::data::brasil2::{off, same};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, light, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Snare, Rim, Hat, OpenHat, Perc, Bass808];

/// Les doubles croches impaires retardées : le swing mou du genre.
const LAZY: [i8; 4] = [0, 25, 0, 25];
pub(super) const fn lazy(part: Part) -> Part {
    Part { push: LAZY, ..part }
}

/// Le kick, paresseux : le 1 puis le 8, le 6 et le 10, ou le 7.
const KICKS: &[Choice] = &[
    way(
        30,
        &[lazy(hard(
            Kick,
            two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[14], 20)),
        ))],
    ),
    way(
        30,
        &[lazy(hard(
            Kick,
            two(at(&[0, 6, 10], 100), plus(at(&[0, 6, 10], 100), &[14], 20)),
        ))],
    ),
    way(
        25,
        &[lazy(hard(
            Kick,
            two(at(&[0, 10], 100), plus(at(&[0, 7, 10], 100), &[14], 20)),
        ))],
    ),
    way(
        15,
        &[lazy(hard(
            Kick,
            two(at(&[0, 6, 10], 100), plus(at(&[0, 9, 10], 100), &[14], 20)),
        ))],
    ),
];

/// La caisse claire sur le 2 et le 4, ou le rim à sa place.
const BACKBONE: &[Choice] = &[
    way(70, &[hard(Snare, same(BACKBEAT))]),
    way(30, &[hard(Rim, same(BACKBEAT))]),
];

/// La charleston : croches, noires, ou croches avec des fantômes.
const HATS: &[Choice] = &[
    way(45, &[light(Hat, same(EIGHTHS))]),
    way(30, &[light(Hat, same(at(&[0, 4, 8, 12], 100)))]),
    way(25, &[lazy(light(Hat, same(plus(EIGHTHS, &[7, 15], 60))))]),
];

/// L'ouverte, rare, une fois en fin de cellule.
const OPENS: &[Choice] = &[way(75, &[]), way(25, &[light(OpenHat, two([0; 16], at(&[14], 80)))])];

/// Les petits coups (bruits de vinyle, claves).
const PERCS: &[Choice] = &[
    way(55, &[]),
    way(25, &[lazy(cell(Perc, same(at(&[11], 70)), SOFT, GHOST))]),
    way(20, &[lazy(cell(Perc, two([0; 16], at(&[3, 14], 70)), SOFT, GHOST))]),
];

/// La basse ronde : tenue sur le 1 et le 10.
const ROUND_BASS: Bass = Bass::Own {
    steps: two(at(&[0, 10], 100), at(&[0, 10], 100)),
    len: 7,
    glide: 10,
};
const BASSES: &[(u8, Bass)] = &[
    (45, ROUND_BASS),
    (30, Bass::OnKicks { most: 8, glide: 10 }),
    (
        25,
        Bass::Own {
            steps: two(at(&[0, 7, 10], 100), plus(at(&[0, 10], 100), &[14], 40)),
            len: 4,
            glide: 20,
        },
    ),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(80, Snare, Fill::None), ending(20, Snare, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, BACKBONE, HATS, OPENS, PERCS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        lazy(hard(Kick, same(at(&[0, 8], 100)))),
        cell(Snare, same(BACKBEAT), LOUD, MID),
        off(Rim),
        cell(Hat, same(EIGHTHS), MID, SOFT),
        off(OpenHat),
        off(Perc),
    ],
    bass: ROUND_BASS,
    swing: 58,
    degrees: &[0, 0, 7, 3, 10, 5],
};

#[cfg(test)]
mod tests {
    use super::{BACKBONE, KICKS, LAZY, lazy};
    use crate::note::TrackKey::Kick;
    use crate::world::data::brasil2::off;

    #[test]
    fn the_backbeat_never_moves() {
        for choice in BACKBONE {
            assert!(choice.parts.iter().all(|p| p.steps[4] == 100 && p.steps[12] == 100));
        }
        for choice in KICKS {
            let kick = choice.parts.iter().find(|p| p.key == Kick).expect("un kick");
            assert_eq!((kick.steps[0], kick.push), (100, LAZY));
        }
        assert_eq!(lazy(off(Kick)).push, LAZY);
    }
}
