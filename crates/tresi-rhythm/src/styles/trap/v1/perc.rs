//! Perc de la trap 1 : un motif rejoué en cellule A, un écho en fin de boucle ; jamais sur un kick ni sur le clap.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, small};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::super::shared::BarPair;
use super::super::weights::PERC_V1;
use crate::draft::Draft;
use crate::styles::common::{CELL, CLAP, chance, vel};

/// Les notes de perc.
pub fn notes(rng: &mut Rng, e: f64, kicks: &[BarPair; 3]) -> Vec<Draft> {
    let main = motif(rng, e, &kick_set(&kicks[0]));
    let mut notes = Vec::new();
    for c in [0, 2] {
        for &s in &main {
            notes.push(Draft::hit(f64::from(c * CELL + s), vel(rng, 80, 98)));
        }
    }
    if chance(rng, 0.2 + 0.5 * e) {
        for s in motif(rng, e, &kick_set(&kicks[2])) {
            notes.push(Draft::hit(f64::from(3 * CELL + s), vel(rng, 76, 94)));
        }
    }
    notes
}

fn kick_set(cell: &BarPair) -> OrderedSet<i32> {
    cell.iter()
        .enumerate()
        .flat_map(|(m, bar)| bar.iter().map(move |&s| small(m) * 16 + s))
        .collect()
}

fn motif(rng: &mut Rng, e: f64, avoid: &OrderedSet<i32>) -> Vec<i32> {
    let first = 2.0 * e * rng.next_f64();
    let n = count(clamp(1.0 + round(first + rng.next_f64()), 1.0, 3.0));
    let mut steps = OrderedSet::new();
    for _ in 0..40 {
        if steps.len() >= n {
            break;
        }
        let s = pick(rng, PERC_V1);
        if !avoid.contains(s) && s % 16 != CLAP {
            steps.insert(s);
        }
    }
    steps.as_slice().to_vec()
}
