//! Perc de la drill : une ponctuation, pas une boucle ; un motif dans les cellules 1 et 3, un écho en fin de boucle.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::kick::Kicks;
use super::snare::Snare;
use super::weights::PERC;
use crate::draft::Draft;
use crate::styles::common::{CELL, chance, sorted, vel};

/// Les notes de perc.
pub fn notes(rng: &mut Rng, e: f64, snare: &Snare, kicks: &Kicks) -> Vec<Draft> {
    let avoid = union(&snare.strong_in(0), &kicks.cells[0]);
    let main = motif(rng, e, &avoid);
    let mut notes = Vec::new();
    for c in [0, 2] {
        for &s in &main {
            notes.push(Draft::hit(f64::from(c * CELL + s), vel(rng, 82, 100)));
        }
    }
    if chance(rng, 0.25 + 0.5 * e) {
        let tail = motif(rng, e, &union(&snare.strong_in(2), &kicks.cells[2]));
        for &s in tail.iter().take(2) {
            notes.push(Draft::hit(f64::from(3 * CELL + s), vel(rng, 78, 96)));
        }
    }
    notes
}

fn union(a: &OrderedSet<i32>, b: &[i32]) -> OrderedSet<i32> {
    a.as_slice().iter().chain(b).copied().collect()
}

fn motif(rng: &mut Rng, e: f64, avoid: &OrderedSet<i32>) -> Vec<i32> {
    let first = 2.0 * e * rng.next_f64();
    let n = count(clamp(2.0 + round(first + rng.next_f64()), 2.0, 4.0));
    let mut steps = OrderedSet::new();
    for _ in 0..40 {
        if steps.len() >= n {
            break;
        }
        let s = pick(rng, PERC);
        if !avoid.contains(s) {
            steps.insert(s);
        }
    }
    sorted(steps.as_slice())
}
