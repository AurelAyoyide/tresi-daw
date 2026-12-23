//! Perc de la rage (rim, perc) : rare, surtout sur le pas 12 de la 2e mesure.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, position};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::PERC_STEPS;
use crate::draft::Draft;
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance, vel};

/// Les notes de perc.
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let cells = [cell(rng, e), cell(rng, e), cell(rng, e)];
    let mut notes = Vec::new();
    for c in 0..CELLS {
        for &s in &cells[CELL_ORDER[position(c)]] {
            notes.push(Draft::hit(f64::from(c * CELL + s), vel(rng, 84, 100)));
        }
    }
    notes
}

fn cell(rng: &mut Rng, e: f64) -> Vec<i32> {
    let first = 1.6 * e * rng.next_f64();
    let n = count(clamp(round(0.3 + first + 0.8 * rng.next_f64()), 0.0, 3.0));
    let mut out = OrderedSet::new();
    for _ in 0..30 {
        if out.len() >= n {
            break;
        }
        let half = if chance(rng, 0.65) { 16 } else { 0 };
        out.insert(half + pick(rng, PERC_STEPS));
    }
    out.as_slice().to_vec()
}
