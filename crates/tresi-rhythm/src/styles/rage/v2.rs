//! Rage 2 (`docs/rythmes/RAGE.md`) : la charleston ouverte suit une figure fixe pour toute la boucle.
//!
//! À l'écoute de la rage 1 : « l'emplacement des open hats… comme si pas dans les temps » sur trois boucles sur
//! quatre, et « là où il y a le seul open hat, je kiffe » sur la quatrième (une seule ouverte, sur le 1). La rage 1
//! tirait la place de l'ouverte à chaque cellule (A, B, B'), parmi six pas, jusque sur le clap du 3 : elle changeait
//! de place toutes les deux mesures. La rage 2 tire une place pour la boucle, parmi les pas que le kit joue le plus
//! (le 1, puis le 2), et la répète à intervalle fixe.

use tresi_core::rng::Rng;
use tresi_core::weights::{Weights, pick};

use crate::draft::{Draft, sort_by_step};
use crate::styles::common::vel;

/// La place de l'ouverte dans sa mesure : le kit la joue surtout sur le pas 0, puis le 4 (`docs/rythmes/RAGE.md`) ;
/// le contretemps du 2 (pas 6) plus rarement. Plus jamais sur le clap du 3 (pas 8).
const STEPS: &Weights = &[(0, 6.0), (4, 3.0), (6, 1.0)];
/// Les mesures (0 à 7) qui jouent l'ouverte : une seule fois, sur la mesure 3 (le cas aimé à l'écoute) ; toutes les
/// quatre mesures ; toutes les deux mesures.
const FIGURES: [&[i32]; 3] = [&[2], &[2, 6], &[0, 2, 4, 6]];
const FIGURE_WEIGHTS: &Weights = &[(0, 2.0), (1, 2.0), (2, 1.0)];

/// Pose les ouvertes de la boucle et retire les coups fermés qui tombent sous elles (pendant une double croche).
pub fn opens(rng: &mut Rng, hats: &mut Vec<Draft>) -> Vec<Draft> {
    let step = pick(rng, STEPS);
    let figure = FIGURES[usize::try_from(pick(rng, FIGURE_WEIGHTS)).unwrap_or_default()];
    let out: Vec<Draft> = figure
        .iter()
        .map(|&bar| Draft::hit(f64::from(bar * 16 + step), vel(rng, 90, 104)))
        .collect();
    hats.retain(|h| !out.iter().any(|o| h.step >= o.step && h.step < o.step + 1.0));
    sort_by_step(hats);
    out
}
