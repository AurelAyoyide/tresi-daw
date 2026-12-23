//! Snare du boom bap : le 2 et le 4 partout, des coups doux propres à chaque cellule, un remplissage en fin de boucle.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, position};
use tresi_core::num::round_half_up as round;
use tresi_core::rng::Rng;
use tresi_core::time::same_step;
use tresi_core::weights::pick;

use super::weights::{GHOST, SNARE};
use crate::draft::Draft;
use crate::styles::common::{CELL_ORDER, CELLS, chance, vel};

/// Les notes de snare ; un coup doux ne tombe jamais sur un kick de sa mesure.
pub fn notes(rng: &mut Rng, e: f64, kicks: &[Draft]) -> Vec<Draft> {
    let mut ghost_bar = || ghosts(rng, e);
    let ghost_cells: [[Vec<i32>; 2]; 3] = [
        [ghost_bar(), ghost_bar()],
        [ghost_bar(), ghost_bar()],
        [ghost_bar(), ghost_bar()],
    ];
    let mut notes = Vec::new();
    for c in 0..CELLS {
        for m in 0..2 {
            let base = f64::from((c * 2 + m) * 16);
            for s in SNARE {
                notes.push(Draft::hit(base + f64::from(s), vel(rng, 104, 118)));
            }
            let kick_steps: Vec<f64> = kicks
                .iter()
                .filter(|n| n.step >= base && n.step < base + 16.0)
                .map(|n| n.step - base)
                .collect();
            for &s in &ghost_cells[CELL_ORDER[position(c)]][position(m)] {
                if !kick_steps.contains(&f64::from(s)) {
                    notes.push(Draft::hit(base + f64::from(s), vel(rng, 24, 44)));
                }
            }
        }
    }
    if chance(rng, 0.3 + 0.45 * e) {
        add_fill(rng, &mut notes);
    }
    notes
}

fn ghosts(rng: &mut Rng, e: f64) -> Vec<i32> {
    let n = count(round((0.4 + 1.8 * e) * (0.5 + rng.next_f64())));
    let mut out = OrderedSet::new();
    for _ in 0..30 {
        if out.len() >= n {
            break;
        }
        out.insert(pick(rng, GHOST));
    }
    out.as_slice().to_vec()
}

/// Le remplissage de la 8e mesure : trois ou deux doubles croches à la fin.
fn add_fill(rng: &mut Rng, notes: &mut Vec<Draft>) {
    let base = 7.0 * 16.0;
    let steps: &[i32] = if chance(rng, 0.5) { &[13, 14, 15] } else { &[14, 15] };
    for &s in steps {
        let at = base + f64::from(s);
        if !notes.iter().any(|n| same_step(n.step, at)) {
            notes.push(Draft::hit(at, vel(rng, 58, 84)));
        }
    }
}
