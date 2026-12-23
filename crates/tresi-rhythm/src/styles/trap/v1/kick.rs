//! Kick de la trap 1 : une cellule de deux mesures, sa variante, la variante de la variante.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::super::shared::BarPair;
use super::super::weights::KICK_V1;
use crate::styles::common::{chance, index, sorted};

/// Les cellules A, B, B'.
pub fn cells(rng: &mut Rng, e: f64) -> [BarPair; 3] {
    let a = [bar(rng, e, true), bar(rng, e, false)];
    let b = [a[0].clone(), mutate(rng, &a[1])];
    let b2 = [b[0].clone(), mutate(rng, &b[1])];
    [a, b, b2]
}

fn bar(rng: &mut Rng, e: f64, first: bool) -> Vec<i32> {
    let mut steps = OrderedSet::new();
    if first || chance(rng, 0.6) {
        steps.insert(0);
    }
    let extra = count(clamp(round(0.8 + 1.6 * e + rng.next_f64() * 1.1), 1.0, 4.0));
    for _ in 0..40 {
        if steps.len() >= extra + usize::from(steps.contains(0)) {
            break;
        }
        let s = pick(rng, KICK_V1);
        if steps.contains(s) {
            continue;
        }
        // Deux kicks collés : le doublé de la trap, seulement avec de l'énergie.
        if (steps.contains(s - 1) || steps.contains(s + 1)) && rng.next_f64() > 0.15 + 0.4 * e {
            continue;
        }
        steps.insert(s);
    }
    sorted(steps.as_slice())
}

fn mutate(rng: &mut Rng, bar: &[i32]) -> Vec<i32> {
    let mut out: OrderedSet<i32> = bar.iter().copied().collect();
    let movable: Vec<i32> = bar.iter().copied().filter(|&s| s != 0).collect();
    if !movable.is_empty() && chance(rng, 0.7) {
        out.remove(movable[index(rng, movable.len())]);
    }
    for _ in 0..20 {
        let s = pick(rng, KICK_V1);
        if !out.contains(s) && !out.contains(s - 1) && !out.contains(s + 1) {
            out.insert(s);
            break;
        }
    }
    sorted(out.as_slice())
}
