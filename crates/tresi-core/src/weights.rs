//! Le tirage pondéré du moteur (`pick(rng, weights)` des moteurs de rythme).
//!
//! Une table est une liste `(valeur, poids)` écrite dans l'ordre où `Object.entries` du JavaScript la parcourt :
//! d'abord les valeurs entières positives ou nulles en ordre croissant, puis les négatives dans l'ordre où le
//! JavaScript les écrit. Cet ordre change le résultat du tirage : [`pick`] le vérifie en mode débogage.

use crate::rng::Rng;

/// Une table de poids, dans l'ordre de `Object.entries`.
pub type Weights = [(i32, f64)];

/// Vrai si la table suit l'ordre de `Object.entries` : positives croissantes, puis négatives.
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
    debug_assert!(
        is_js_ordered(table),
        "table de poids hors de l'ordre du JavaScript : {table:?}"
    );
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

#[cfg(test)]
mod tests {
    use super::{is_js_ordered, pick};
    use crate::rng::{Rng, Seed};

    #[test]
    fn javascript_order() {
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
}
