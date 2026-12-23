//! Kick de la trap 2 : sur la grille des croches, jamais sur le clap ni collé à un autre kick.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::super::shared::BarPair;
use super::super::weights::KICK_V2;
use crate::styles::common::{CLAP, chance, index, sorted};

/// Les cellules A, B, B' ; le 1 de chaque cellule est tenu.
pub fn cells(rng: &mut Rng, e: f64) -> [BarPair; 3] {
    let a = [bar(rng, e, true), bar(rng, e, false)];
    let b = [a[0].clone(), mutate(rng, &a[1])];
    let b2 = [b[0].clone(), mutate(rng, &b[1])];
    [a, b, b2]
}

fn bar(rng: &mut Rng, e: f64, first: bool) -> Vec<i32> {
    let mut steps = OrderedSet::new();
    if first {
        steps.insert(0);
    }
    let extra = count(clamp(round(0.4 + 1.15 * e + rng.next_f64() * 1.05), 0.0, 3.0));
    let target = (usize::from(steps.contains(0)) + extra).max(1);
    for _ in 0..50 {
        if steps.len() >= target {
            break;
        }
        let s = pick(rng, KICK_V2);
        if s == CLAP || steps.contains(s) || steps.contains(s - 1) || steps.contains(s + 1) {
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
    for _ in 0..30 {
        let s = pick(rng, KICK_V2);
        if s != CLAP && !out.contains(s) && !out.contains(s - 1) && !out.contains(s + 1) {
            out.insert(s);
            break;
        }
    }
    sorted(out.as_slice())
}
