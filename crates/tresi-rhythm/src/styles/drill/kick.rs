//! Kick de la drill : rare, décalé, jamais sur la snare ; une cellule A, sa variante B, la variante de B.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, position};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::snare::Snare;
use super::weights::KICK;
use crate::draft::Draft;
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance, index, sorted, vel};

/// Les trois cellules de kick (A, B, B').
pub struct Kicks {
    pub cells: [Vec<i32>; 3],
}

impl Kicks {
    /// `kickCell` puis deux `mutateKicks`.
    pub fn draw(rng: &mut Rng, e: f64, snare: &Snare) -> Self {
        let a = cell(rng, e, &snare.strong_in(0));
        let b = mutate(rng, &a, &snare.strong_in(1));
        let b2 = mutate(rng, &b, &snare.strong_in(2));
        Self { cells: [a, b, b2] }
    }

    /// Les notes de kick, avec le roulement de kick des fortes énergies.
    pub fn notes(&self, rng: &mut Rng, e: f64, snare_notes: &[Draft]) -> Vec<Draft> {
        let mut notes = Vec::new();
        for c in 0..CELLS {
            for &s in &self.cells[CELL_ORDER[position(c)]] {
                let v = if s == 0 { vel(rng, 112, 122) } else { vel(rng, 98, 112) };
                notes.push(Draft::hit(f64::from(c * CELL + s), v));
            }
        }
        // Roulement de kick (forte énergie seulement), juste avant un kick de la dernière cellule.
        if chance(rng, (e - 0.6).max(0.0) * 1.5) {
            let target = self.cells[2].iter().copied().find(|&s| s >= 20);
            if let Some(target) = target {
                for i in 1..=3 {
                    let step = f64::from(3 * CELL + target) - f64::from(i) * 0.5;
                    if !snare_notes.iter().any(|n| (n.step - step).abs() < 0.5) {
                        notes.push(Draft::hit(step, vel(rng, 70, 90)));
                    }
                }
            }
        }
        notes
    }
}

fn cell(rng: &mut Rng, e: f64, snare: &OrderedSet<i32>) -> Vec<i32> {
    let mut steps: OrderedSet<i32> = [0].into_iter().collect();
    let extra = count(clamp(round(0.8 + 1.8 * e + rng.next_f64() * 1.2), 1.0, 4.0));
    for _ in 0..40 {
        if steps.len() > extra {
            break;
        }
        let s = pick(rng, KICK);
        if snare.contains(s) {
            continue; // jamais sur la snare
        }
        if snare.contains(s + 1) && chance(rng, 0.8) {
            continue; // rarement collé juste avant
        }
        let touching = steps.contains(s - 1) || steps.contains(s + 1);
        if touching && rng.next_f64() > 0.25 * e {
            continue; // doublé de kick, seulement avec de l'énergie
        }
        steps.insert(s);
    }
    sorted(steps.as_slice())
}

fn mutate(rng: &mut Rng, kicks: &[i32], snare: &OrderedSet<i32>) -> Vec<i32> {
    // Un kick hérité ne tombe pas sur la snare de cette cellule.
    let mut out: OrderedSet<i32> = kicks.iter().copied().filter(|&s| !snare.contains(s)).collect();
    let movable: Vec<i32> = kicks.iter().copied().filter(|&s| s != 0).collect();
    if !movable.is_empty() && chance(rng, 0.7) {
        out.remove(movable[index(rng, movable.len())]);
    }
    for _ in 0..20 {
        let s = pick(rng, KICK);
        if !snare.contains(s) && !out.contains(s - 1) && !out.contains(s + 1) && !snare.contains(s + 1) {
            out.insert(s);
            break;
        }
    }
    sorted(out.as_slice())
}
