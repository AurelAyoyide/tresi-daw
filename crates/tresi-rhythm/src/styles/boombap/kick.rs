//! Kick du boom bap : sur le 1, souvent sur le 3, des coups qui varient autour de la snare.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, position, small};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::{Weights, pick};

use super::weights::SNARE;
use crate::draft::Draft;
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance, index, sorted, vel};

/// Les notes de kick : une cellule de deux mesures, sa variante, la variante de la variante.
pub fn notes(rng: &mut Rng, e: f64, weights: &Weights) -> Vec<Draft> {
    let a = [bar(rng, e, true, weights), bar(rng, e, false, weights)];
    let b = [a[0].clone(), mutate(rng, &a[1], weights)];
    let b2 = [b[0].clone(), mutate(rng, &b[1], weights)];
    let cells = [a, b, b2];
    let mut notes = Vec::new();
    for c in 0..CELLS {
        for (m, bar) in cells[CELL_ORDER[position(c)]].iter().enumerate() {
            for &s in bar {
                // Deux kicks collés : le premier est un coup doux juste avant le kick (le « ba-boom »).
                let soft = bar.contains(&(s + 1)) && s != 0;
                let v = if soft {
                    vel(rng, 62, 80)
                } else if s == 0 {
                    vel(rng, 110, 122)
                } else {
                    vel(rng, 96, 112)
                };
                notes.push(Draft::hit(f64::from(c * CELL + small(m) * 16 + s), v));
            }
        }
    }
    notes
}

fn bar(rng: &mut Rng, e: f64, first: bool, weights: &Weights) -> Vec<i32> {
    let mut steps = OrderedSet::new();
    if first || chance(rng, 0.75) {
        steps.insert(0);
    }
    let extra = count(clamp(round(1.0 + 1.6 * e + rng.next_f64() * 1.2 - 0.4), 1.0, 4.0));
    for _ in 0..40 {
        if steps.len() > extra {
            break;
        }
        let s = pick(rng, weights);
        if SNARE.contains(&s) || steps.contains(s) {
            continue;
        }
        if (steps.contains(s - 1) || steps.contains(s + 1)) && rng.next_f64() > 0.2 + 0.4 * e {
            continue;
        }
        steps.insert(s);
    }
    sorted(steps.as_slice())
}

/// Cellule B : la même mesure 1, la mesure 2 change un kick (un kick enlevé, un coup doux avant le 4…).
fn mutate(rng: &mut Rng, bar: &[i32], weights: &Weights) -> Vec<i32> {
    let mut out: OrderedSet<i32> = bar.iter().copied().collect();
    let movable: Vec<i32> = bar.iter().copied().filter(|&s| s != 0).collect();
    if !movable.is_empty() && chance(rng, 0.7) {
        out.remove(movable[index(rng, movable.len())]);
    }
    for _ in 0..20 {
        let s = pick(rng, weights);
        if !SNARE.contains(&s) && !out.contains(s) && !out.contains(s - 1) && !out.contains(s + 1) {
            out.insert(s);
            break;
        }
    }
    sorted(out.as_slice())
}
