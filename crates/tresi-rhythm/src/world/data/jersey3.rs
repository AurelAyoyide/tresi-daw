//! Le jersey club et le jersey drill, version 3 : les modèles de la version 2 (`jersey2`), plus un modèle lu dans le
//! son d'un morceau (Lay Bankz) et un tuto de plus (Sdot) ; les tempos par défaut viennent de huit mesures de tempo
//! (jersey club : 128, 135, 150 ; jersey drill : 124, 140, 142, 145, 145). Voir `docs/rythmes/CLUB.md`.

use crate::note::TrackKey::{Clap, Hat, Kick, OpenHat, Perc, Snare};
use crate::world::data::grid::{LOUD, MID, SOFT, at, plus};
use crate::world::data::jersey2::{
    BANDMAN, COLDFISH, GUIDE, JAYCLUB, JAYDRILL, JAYJERSEY, bounce, club, drill, light, off,
};
use crate::world::spec::{Fill, Part, Spec, cell, two};

/// Lay Bankz, « Tell Ur Girlfriend » (instrumentale `nlidC8KY6gk`, 143 k, 135 BPM, très net), grille lue dans le son :
/// kick du jersey (plus doux dans la deuxième mesure) ; un clap clair sur 12 ; un coup sur 6 ; peu de charleston.
const LAYBANKZ: Spec = club(&[
    bounce(),
    light(Clap, two(at(&[12], 100), plus(at(&[12], 60), &[11], 40)), 100),
    light(Hat, two(at(&[2, 10], 50), at(&[2, 10, 14], 40)), 70),
    off(OpenHat),
    light(Perc, two(at(&[6], 90), plus(at(&[6], 50), &[14], 30)), 100),
]);

/// Les modèles du jersey club, version 3 : ceux de la version 2 et Lay Bankz ; tempo par défaut 140 (morceaux
/// mesurés : 128, 135, 150 ; tutos à 165).
pub const CLUB_MODELS_3: &[&Spec] = &[&COLDFISH, &JAYCLUB, &GUIDE, &LAYBANKZ];

/// Jay Cactus, « Dark Jersey Drill Beats For Sdot » (`6_Oa2fiCfD4`, 101 k, 145 BPM, séquenceur lu dans les pixels) :
/// kick 0, 3, 6, 8, 12 doublé d'un second son, c'est-à-dire le rebond du jersey commencé à la moitié de la mesure
/// (« No More Excuses », Kyle Richh et Sdot Go, montre le même cycle) ; charleston très serrée, doubles croches et
/// triolets ; caisse claire de la drill sur le 3.
const SDOT: Spec = drill(&[
    Part {
        vary: 20,
        ..cell(
            Kick,
            two(at(&[0, 3, 6, 8, 12], 100), plus(at(&[0, 3, 6, 8, 12], 100), &[14], 35)),
            LOUD,
            MID,
        )
    },
    light(Snare, two(at(&[8], 100), plus(at(&[8], 100), &[15], 30)), 100),
    Part {
        vary: 45,
        fill: Fill::Rolls { most: 3, triplet: true },
        ..cell(
            Hat,
            two(
                plus(at(&[0, 1, 3, 4, 7, 8, 9, 11, 12, 15], 100), &[5, 13], 45),
                plus(at(&[0, 1, 3, 4, 7, 8, 9, 11, 12, 15], 100), &[2, 6, 14], 45),
            ),
            MID,
            SOFT,
        )
    },
    off(OpenHat),
    light(Perc, two(at(&[10], 40), at(&[6, 14], 35)), 70),
]);

/// Les modèles du jersey drill, version 3 : ceux de la version 2 et Sdot ; tempo par défaut 145 (morceaux mesurés :
/// 124, 140, 142, 145, 145 ; tuto Sdot à 145).
pub const DRILL_MODELS_3: &[&Spec] = &[&JAYJERSEY, &JAYDRILL, &BANDMAN, &SDOT];

#[cfg(test)]
mod tests {
    use super::{CLUB_MODELS_3, DRILL_MODELS_3};

    #[test]
    fn version_three_keeps_the_tracks_of_version_two() {
        assert!(
            CLUB_MODELS_3
                .iter()
                .all(|m| m.tracks == CLUB_MODELS_3[0].tracks && m.parts.len() == 5)
        );
        assert!(
            DRILL_MODELS_3
                .iter()
                .all(|m| m.tracks == DRILL_MODELS_3[0].tracks && m.parts.len() == 5)
        );
    }
}
