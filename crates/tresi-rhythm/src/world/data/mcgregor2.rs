//! Le dancehall de la génération `McGregor`, version 2 : la grille du projet `TrackStar` en recette, avec une forme
//! (`world/form.rs`). La version 1 gardait la même charleston d'un bout à l'autre, et une percussion qu'aucune source ne
//! donnait. Voir `docs/rythmes/DANCEHALL.md`.

use crate::note::TrackKey::{self, Bass808, Hat, Kick, Snare};
use crate::world::data::brasil2::same;
use crate::world::data::dancehall2;
use crate::world::data::grid::{GHOST, LOUD, MID, at, plus};
use crate::world::recipe::{Choice, Ending, Recipe, ending, hard, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Snare, Hat, Bass808];

/// Le kick du projet (0, 3, 10), avec les levées de la version validée.
const KICK: [u8; 16] = at(&[0, 3, 10], 100);
const KICKS: &[Choice] = &[
    way(40, &[hard(Kick, two(KICK, plus(KICK, &[14], 30)))]),
    way(25, &[hard(Kick, two(KICK, plus(KICK, &[8], 75)))]),
    way(20, &[hard(Kick, two(KICK, plus(KICK, &[14], 75)))]),
    way(15, &[hard(Kick, two(plus(KICK, &[6], 75), KICK))]),
];

/// La caisse claire du projet : 6 et 12, puis 6 et 14, avec parfois un coup doux sur le 3 ou le 11.
const SNARE_1: [u8; 16] = at(&[6, 12], 100);
const SNARE_2: [u8; 16] = at(&[6, 14], 100);
const fn snare(steps: [u8; 32]) -> Part {
    cell(Snare, steps, LOUD, MID)
}
const SNARES: &[Choice] = &[
    way(45, &[snare(two(SNARE_1, SNARE_2))]),
    way(20, &[snare(two(SNARE_1, plus(SNARE_2, &[11], 65)))]),
    way(20, &[snare(two(plus(SNARE_1, &[3], 65), SNARE_2))]),
    way(15, &[snare(two(SNARE_1, plus(SNARE_2, &[3], 65)))]),
];

/// La charleston en doubles croches, appuyée sur les temps ; elle s'ouvre de quelques trous pour respirer.
const fn hat(steps: [u8; 32]) -> Part {
    cell(Hat, steps, MID, GHOST)
}
const RUN: [u8; 16] = plus([99; 16], &[0, 4, 8, 12], 100);
/// Les doubles croches sans celles que la caisse claire prend.
const AROUND: [u8; 16] = plus(RUN, &[6, 7, 14, 15], 0);
/// Les doubles croches en deux et un : 0, 2, 3 de chaque temps.
const GALLOP: [u8; 16] = plus(RUN, &[1, 5, 9, 13], 0);
const HATS: &[Choice] = &[
    way(40, &[hat(same(RUN))]),
    way(25, &[hat(two(RUN, AROUND))]),
    way(20, &[hat(same(GALLOP))]),
    way(15, &[hat(two(GALLOP, RUN))]),
];

/// La basse sur le kick.
const SHORT: Bass = Bass::OnKicks { most: 4, glide: 10 };

/// La fin de phrase.
const ENDINGS: &[Ending] = &[ending(50, Snare, Fill::PhraseEnd), ending(50, Snare, Fill::None)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, SNARES, HATS],
    basses: &[(100, SHORT)],
    endings: ENDINGS,
};

/// La fiche de la version.
pub const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[hard(Kick, same(KICK)), snare(two(SNARE_1, SNARE_2)), hat(same(RUN))],
    ..dancehall2::STEPHEN
};

#[cfg(test)]
mod tests {
    use super::{KICKS, SNARES, hat, snare};
    use crate::note::TrackKey::{Hat, Snare};

    /// Ce que le projet lu joue à chaque mesure ne dépend d'aucun tirage.
    #[test]
    fn every_way_keeps_the_grid_of_the_project() {
        assert!(snare([0; 32]).key == Snare && hat([0; 32]).key == Hat);
        let on = |ways: &[super::Choice], steps: &[usize]| {
            ways.iter()
                .all(|c| steps.iter().all(|&i| c.parts.iter().any(|p| p.steps[i] == 100)))
        };
        assert!(on(KICKS, &[0, 3, 10, 16, 19, 26]));
        assert!(on(SNARES, &[6, 12, 22, 30]));
    }
}
