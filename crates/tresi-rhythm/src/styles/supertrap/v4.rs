//! Super trap 4 (`docs/rythmes/SUPER-TRAP.md`) : la super trap 3 avec les leçons de l'écoute de la trap 7, avant toute
//! écoute de la super trap 3.
//!
//! - **La perc en ornement** : le motif de perc du kit revenait à chaque cellule (de 8 à 12 coups par boucle, dans
//!   deux boucles sur trois). À l'écoute de la trap : « les percs sont là comme des ear candies ». Elle suit
//!   maintenant `styles/ornament.rs`.
//! - **Une ouverte au plus par cellule** : deux des figures de la super trap 2 en jouaient deux par cellule (une par
//!   mesure). Seule la dernière reste, jamais dans un roulement, et la charleston fermée ne joue plus
//!   sous une ouverte.

use crate::draft::Draft;

/// Ne garde que la dernière ouverte de la figure de la cellule.
pub fn one_open(mut opens: Vec<Draft>) -> Vec<Draft> {
    let last = opens.pop();
    last.into_iter().collect()
}

/// Pose les ouvertes dans la charleston : une ouverte qui tomberait dans un roulement (ou juste avant) est retirée,
/// et la charleston fermée ne joue plus sous les autres.
pub fn settle(hats: &mut Vec<Draft>, opens: Vec<Draft>) -> Vec<Draft> {
    let kept: Vec<Draft> = opens
        .into_iter()
        .filter(|o| {
            !hats
                .iter()
                .any(|h| h.step.fract() != 0.0 && h.step >= o.step - 0.01 && h.step < o.step + 2.0)
        })
        .collect();
    hats.retain(|h| !kept.iter().any(|o| (h.step - o.step).abs() < 0.01));
    kept
}
