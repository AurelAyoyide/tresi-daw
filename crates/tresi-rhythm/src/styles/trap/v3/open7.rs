//! Trap 7 : la charleston ouverte rare, à une seule place pour toute la boucle.
//!
//! À l'écoute de la trap 6 : « l'open hat… très très récurrent… je ne pense pas qu'on utilise des open hats comme
//! ça, peu importe le genre ». Les trap 3 à 6 suivaient les stems `AngelicVibes` : 1,2 à 1,9 ouverte par mesure,
//! sur 12, 4 et 0, dans presque chaque mesure. Les autres sources de Tresi en jouent bien moins : une toutes les deux
//! à quatre mesures dans les vidéos de super trap, 0,6 à 1,2 par mesure dans le kit de rage, et l'écoute a déjà
//! fait baisser les ouvertes du hood trap et de la rage. La trap 7 garde les places mesurées et en tire une pour la
//! boucle, répétée à intervalle fixe.

use tresi_core::rng::Rng;
use tresi_core::weights::{Weights, pick};

use crate::draft::Draft;
use crate::styles::common::vel;

/// La place de l'ouverte dans sa mesure, avec les poids mesurés dans les stems (12 le plus souvent, puis 4, puis 0).
const STEPS: &Weights = &[(0, 0.25), (4, 0.35), (12, 0.45)];
/// Les mesures (0 à 7) qui jouent l'ouverte : aucune, une fois par phrase de quatre mesures, une mesure sur deux.
const FIGURES: [&[i32]; 4] = [&[], &[3, 7], &[1, 5], &[1, 3, 5, 7]];
const FIGURE_WEIGHTS: &Weights = &[(0, 1.0), (1, 2.0), (2, 1.5), (3, 1.5)];

/// Remet en charleston fermée les ouvertes du moteur, puis pose celles de la figure, sauf dans un roulement.
pub fn opens(rng: &mut Rng, hats: &mut Vec<Draft>) {
    for h in hats.iter_mut() {
        h.open = false;
    }
    let step = pick(rng, STEPS);
    let figure = FIGURES[usize::try_from(pick(rng, FIGURE_WEIGHTS)).unwrap_or_default()];
    for &bar in figure {
        let at = f64::from(bar * 16 + step);
        let rolled = hats
            .iter()
            .any(|h| h.step.fract() != 0.0 && h.step >= at - 0.01 && h.step < at + 2.0);
        if rolled {
            continue;
        }
        hats.retain(|h| (h.step - at).abs() > 0.01);
        let mut open = Draft::hit(at, vel(rng, 84, 98));
        open.open = true;
        hats.push(open);
    }
    hats.sort_by(|a, b| a.step.total_cmp(&b.step));
}
