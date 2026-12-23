//! Clap de la rage : le 3 de chaque mesure ; des coups en plus dans la 2e mesure d'une cellule.

use tresi_core::convert::position;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::CLAP_EXTRA;
use crate::draft::Draft;
use crate::styles::common::{BARS, CELL, CELL_ORDER, CELLS, CLAP, chance, vel};

/// Les notes de clap.
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut extra = || {
        if chance(rng, 0.25 + 0.45 * e) {
            vec![16 + pick(rng, CLAP_EXTRA)]
        } else {
            Vec::new()
        }
    };
    let cells = [extra(), extra(), extra()];
    let mut notes = Vec::new();
    for bar in 0..BARS {
        notes.push(Draft::hit(f64::from(bar * 16 + CLAP), vel(rng, 110, 120)));
    }
    for c in 0..CELLS {
        for &s in &cells[CELL_ORDER[position(c)]] {
            notes.push(Draft::hit(f64::from(c * CELL + s), vel(rng, 98, 110)));
        }
    }
    notes
}
