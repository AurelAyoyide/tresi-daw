//! La perc en ornement (« ear candy »), dans les transitions : la trap 7 et la super trap 4.
//!
//! À l'écoute de la trap 6 et de son premier correctif : « 1,3 par mesure, c'est insensé… les percs sont là comme des
//! ear candies ». Les guides de production placent ces ornements dans les silences et les transitions, sans charger la
//! batterie (Audient, Soundtrap, eMastered, 2026-12-26). Ces moteurs jouent donc la perc dans 6 boucles sur 10, et
//! seulement à la fin d'une mesure de transition : la 2e de chaque cellule, la 4e et la 8e, ou la 8e seule.

use tresi_core::rng::Rng;
use tresi_core::weights::{Weights, pick};

use crate::draft::Draft;
use crate::styles::common::{chance, vel};

/// La place de l'ornement dans sa mesure : en fin de mesure, sur des croches (la perc de la trap 4 et suivantes).
const STEPS: &Weights = &[(10, 1.0), (12, 2.0), (14, 3.0)];
/// Les mesures (0 à 7) qui jouent l'ornement.
const FIGURES: [&[i32]; 3] = [&[7], &[3, 7], &[1, 3, 5, 7]];
const FIGURE_WEIGHTS: &Weights = &[(0, 1.0), (1, 2.0), (2, 1.5)];

/// Les ornements de perc de la boucle ; aucun dans 4 boucles sur 10.
pub fn ear_candy(rng: &mut Rng) -> Vec<Draft> {
    if chance(rng, 0.4) {
        return Vec::new();
    }
    let step = pick(rng, STEPS);
    let figure = FIGURES[usize::try_from(pick(rng, FIGURE_WEIGHTS)).unwrap_or_default()];
    figure
        .iter()
        .map(|&bar| Draft::hit(f64::from(bar * 16 + step), vel(rng, 80, 98)))
        .collect()
}
