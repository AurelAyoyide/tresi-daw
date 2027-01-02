//! Le coupé-décalé, version 2 : les deux projets lus (SKT KOSMO, Baris Beats), séparés en ingrédients et assemblés en
//! recette avec une forme (`world/form.rs`). La version 1 gardait le même kick, le même rim et le même shaker d'un bout à
//! l'autre. Voir `docs/rythmes/AFRO.md`.

use crate::note::TrackKey::{self, Bass808, Conga, Kick, Perc, Rim, Shaker, Snare};
use crate::world::data::afro8;
use crate::world::data::brasil2::same;
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Rim, Snare, Conga, Perc, Shaker, Bass808];

/// La clave doublée, aux deux sources.
const CLAVE: [u8; 16] = at(&[0, 3, 6, 7, 10, 12], 100);

/// « Un kick tous les temps ».
const KICKS: &[Choice] = &[way(100, &[hard(Kick, same(FOUR))])];

/// Le rim sur la clave.
const RIMS: &[Choice] = &[way(100, &[cell(Rim, same(CLAVE), MID, SOFT)])];

/// Une caisse claire : les coups sûrs forts, les notes douces entre.
const fn snare(steps: [u8; 32]) -> Part {
    cell(Snare, steps, LOUD, GHOST)
}
/// La caisse « Rachel » : 3, 6, 7, 10, et le 12 une mesure sur deux.
const RACHEL: [u8; 16] = at(&[3, 6, 7, 10], 100);
const SNARES: &[Choice] = &[
    way(30, &[snare(two(RACHEL, plus(RACHEL, &[12], 100)))]),
    way(25, &[snare(same(CLAVE))]),
    way(
        25,
        &[snare(two(
            plus(CLAVE, &[9, 13], 99),
            plus(CLAVE, &[8, 9, 11, 13, 15], 99),
        ))],
    ),
    way(20, &[snare(two(RACHEL, plus(CLAVE, &[13, 14, 15], 99)))]),
];

/// Les congas de Baris Beats, en croches pointées : 0, 1½, 3, 5½, 8, 9½, 11, 13½.
const fn conga(steps: [u8; 32]) -> Part {
    Part {
        push: [0, 50, 0, 0],
        ..cell(Conga, steps, MID, SOFT)
    }
}
const ROLLING: [u8; 16] = at(&[0, 1, 3, 5, 8, 9, 11, 13], 100);
const CONGAS: &[Choice] = &[
    way(15, &[]),
    way(40, &[conga(same(ROLLING))]),
    way(25, &[conga(two(at(&[0, 1, 3, 8, 9, 11], 100), ROLLING))]),
    way(20, &[conga(two(ROLLING, at(&[0, 1, 3, 5, 8], 100)))]),
];

/// Le claquement de Baris Beats : 0, 1¾, 3, 9¾, 12.
const fn snap(steps: [u8; 32]) -> Part {
    Part {
        push: [0, 75, 0, 0],
        ..cell(Perc, steps, MID, SOFT)
    }
}
const SNAPS: &[Choice] = &[
    way(40, &[]),
    way(35, &[snap(same(at(&[0, 1, 3, 9, 12], 100)))]),
    way(25, &[snap(two(at(&[0, 1, 3], 100), at(&[0, 1, 3, 9, 12], 100)))]),
];

/// Le shaker de SKT KOSMO.
const SHAKERS: &[Choice] = &[
    way(45, &[]),
    way(35, &[cell(Shaker, same(SHAKER), SOFT, GHOST)]),
    way(
        20,
        &[cell(
            Shaker,
            same([99, 0, 99, 99, 99, 0, 99, 99, 99, 0, 99, 99, 99, 0, 99, 99]),
            SOFT,
            GHOST,
        )],
    ),
];

/// « Des roulades » toutes les huit mesures : la caisse claire, ou les congas.
const ENDINGS: &[Ending] = &[ending(65, Snare, Fill::PhraseEnd), ending(35, Conga, Fill::PhraseEnd)];

/// La basse de la version 1 : sa place n'est donnée par aucune source.
const LOW: Bass = afro8::COUPE_DECALE.bass;

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, RIMS, SNARES, CONGAS, SNAPS, SHAKERS],
    basses: &[(100, LOW)],
    endings: ENDINGS,
};

/// La fiche de la version, celle de la version 1.
pub const BASE: Spec = afro8::COUPE_DECALE;

#[cfg(test)]
mod tests {
    use super::{BASE, CLAVE, RIMS, TRACKS, conga, snap, snare};
    use crate::note::TrackKey::{Conga, Perc, Snare};

    #[test]
    fn the_clave_never_moves() {
        assert_eq!(snare([0; 32]).key, Snare);
        assert_eq!((conga([0; 32]).key, snap([0; 32]).key), (Conga, Perc));
        assert!(RIMS.iter().all(|c| c.parts[0].steps[..16] == CLAVE));
        assert_eq!(BASE.tracks, TRACKS);
    }
}
