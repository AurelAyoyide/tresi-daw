//! Le tirage pondéré du moteur.
//!
//! Une table est une liste `(valeur, poids)` dans un ordre fixé :
//! d'abord les valeurs entières positives ou nulles en ordre croissant, puis les négatives dans l'ordre de la
//! table d'origine. Cet ordre change le résultat du tirage : [`pick`] le vérifie en mode débogage.

use crate::rng::Rng;

/// Une table de poids, dans l'ordre fixé (voir le module).
pub type Weights = [(i32, f64)];

/// Vrai si la table suit l'ordre fixé : positives croissantes, puis négatives.
#[must_use]
pub fn is_js_ordered(table: &Weights) -> bool {
    let split = table.iter().position(|&(v, _)| v < 0).unwrap_or(table.len());
    let (positives, negatives) = table.split_at(split);
    positives.windows(2).all(|w| w[0].0 < w[1].0) && negatives.iter().all(|&(v, _)| v < 0)
}

/// Tire une valeur de la table, chaque valeur selon son poids ; les poids nuls ou négatifs ne comptent pas.
///
/// # Panics
///
/// Si la table n'a aucun poids positif (une erreur du programme, jamais une entrée de l'utilisateur).
pub fn pick(rng: &mut Rng, table: &Weights) -> i32 {
    debug_assert!(is_js_ordered(table), "table de poids hors de l'ordre fixé : {table:?}");
    let total = table.iter().filter(|e| e.1 > 0.0).fold(0.0, |sum, e| sum + e.1);
    let mut r = rng.next_f64() * total;
    let mut last = None;
    for &(value, weight) in table.iter().filter(|e| e.1 > 0.0) {
        r -= weight;
        if r < 0.0 {
            return value;
        }
        last = Some(value);
    }
    last.expect("table de poids sans poids positif")
}

/// L'indice tiré dans une liste de poids, chacun selon son poids ; les poids nuls, négatifs ou non finis ne comptent
/// pas. Rien si aucun poids ne compte.
#[must_use]
pub fn pick_index(rng: &mut Rng, weights: &[f64]) -> Option<usize> {
    let counts = |w: f64| w.is_finite() && w > 0.0;
    let total: f64 = weights.iter().copied().filter(|&w| counts(w)).sum();
    if total <= 0.0 {
        return None;
    }
    let mut r = rng.next_f64() * total;
    let mut last = None;
    for (index, &weight) in weights.iter().enumerate().filter(|&(_, &w)| counts(w)) {
        r -= weight;
        if r < 0.0 {
            return Some(index);
        }
        last = Some(index);
    }
    last
}

#[cfg(test)]
mod tests {
    use super::{is_js_ordered, pick, pick_index};
    use crate::rng::{Rng, Seed};

    #[test]
    fn fixed_order() {
        assert!(is_js_ordered(&[(0, 1.0), (3, 1.0), (12, 1.0), (-2, 1.0), (-5, 1.0)]));
        assert!(!is_js_ordered(&[(3, 1.0), (0, 1.0)]));
        assert!(!is_js_ordered(&[(-2, 1.0), (0, 1.0)]));
    }

    #[test]
    fn zero_weights_are_never_drawn() {
        let mut rng = Rng::new(Seed::new(3).unwrap_or_else(|| unreachable!()));
        for _ in 0..500 {
            assert_ne!(pick(&mut rng, &[(0, 0.0), (1, 2.0), (2, 1.0)]), 0);
        }
    }

    #[test]
    fn pick_index_follows_the_weights() {
        let mut rng = Rng::new(Seed::new(9).unwrap_or_else(|| unreachable!()));
        let mut counts = [0_u32; 3];
        for _ in 0..3000 {
            if let Some(i) = pick_index(&mut rng, &[1.0, 0.0, 3.0]) {
                counts[i] += 1;
            }
        }
        assert_eq!(counts[1], 0);
        assert!(counts[2] > 2 * counts[0], "{counts:?}");
        assert_eq!(pick_index(&mut rng, &[0.0, -1.0, f64::NAN]), None);
    }
}
