//! Charleston ouverte de la rage : une par cellule, une seconde avec l'énergie, dans l'autre mesure de la cellule.

use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::OPEN_STEPS;
use crate::styles::common::chance;

/// Les ouvertes des trois cellules (A, B, B'), en pas de la cellule (0 à 31).
pub type OpenCells = [Vec<i32>; 3];

/// `openCell()` trois fois.
pub fn cells(rng: &mut Rng, e: f64) -> OpenCells {
    [cell(rng, e), cell(rng, e), cell(rng, e)]
}

fn cell(rng: &mut Rng, e: f64) -> Vec<i32> {
    let mut out = Vec::new();
    if chance(rng, 0.7 + 0.25 * e) {
        let half = if chance(rng, 0.5) { 16 } else { 0 };
        out.push(half + pick(rng, OPEN_STEPS));
    }
    if chance(rng, 0.15 + 0.35 * e) {
        // L'autre mesure que la première ouverte ; sans première ouverte, la 2e mesure (`undefined >= 16` est faux).
        let half = if out.first().is_some_and(|&s| s >= 16) { 0 } else { 16 };
        out.push(half + pick(rng, OPEN_STEPS));
    }
    out
}
