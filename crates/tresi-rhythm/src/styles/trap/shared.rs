//! Ce que partagent les versions de la trap : les cellules de kick en deux mesures, le clap du 3, le roulement de
//! snare de fin de boucle, la perc qui suit un motif par cellule.

use tresi_core::convert::{int, position, small};
use tresi_core::num::round_half_up as round;
use tresi_core::rng::Rng;
use tresi_core::time::same_step;
use tresi_core::weights::pick;

use super::weights::SNARE_ROLL_FROM;
use crate::draft::Draft;
use crate::styles::common::{BARS, CELL, CELL_ORDER, CELLS, CLAP, vel};

/// Une cellule de deux mesures (pas de chaque mesure, 0 à 15).
pub type BarPair = [Vec<i32>; 2];

/// Les kicks des cellules A, B, B' joués dans l'ordre A B A B'.
pub fn kick_notes(rng: &mut Rng, cells: &[BarPair; 3]) -> Vec<Draft> {
    let mut notes = Vec::new();
    for c in 0..CELLS {
        for (m, bar) in cells[CELL_ORDER[position(c)]].iter().enumerate() {
            for &s in bar {
                let v = if s == 0 { vel(rng, 112, 124) } else { vel(rng, 100, 114) };
                notes.push(Draft::hit(f64::from(c * CELL + small(m) * 16 + s), v));
            }
        }
    }
    notes
}

/// Le clap sur le 3 de chaque mesure.
pub fn claps(rng: &mut Rng) -> Vec<Draft> {
    (0..BARS)
        .map(|bar| Draft::hit(f64::from(bar * 16 + CLAP), vel(rng, 104, 116)))
        .collect()
}

/// Le roulement de snare de la 8e mesure, `k` coups par pas, qui monte.
pub fn snare_roll(rng: &mut Rng, k_of: impl FnOnce(&mut Rng) -> i32) -> Vec<Draft> {
    let from = pick(rng, SNARE_ROLL_FROM);
    let start = 7 * 16 + from;
    let k = k_of(rng);
    let total = (16 - from) * k;
    (0..total)
        .map(|i| {
            let v = int(round(40.0 + (60.0 * f64::from(i)) / f64::from(total)));
            Draft::hit(f64::from(start) + f64::from(i) / f64::from(k), v)
        })
        .collect()
}

/// Un motif de perc par cellule (A, B, B') joué dans l'ordre A B A B'.
pub fn cell_notes(rng: &mut Rng, cells: &[Vec<i32>; 3], lo: i32, hi: i32) -> Vec<Draft> {
    let mut notes = Vec::new();
    for c in 0..CELLS {
        for &s in &cells[CELL_ORDER[position(c)]] {
            notes.push(Draft::hit(f64::from(c * CELL + s), vel(rng, lo, hi)));
        }
    }
    notes
}

/// Une ouverte sur `step`, sauf si un roulement passe juste après.
pub fn open_at(rng: &mut Rng, hats: &mut Vec<Draft>, step: f64) -> bool {
    if hats
        .iter()
        .any(|n| n.step > step && n.step < step + 2.0 && n.step.fract() != 0.0)
    {
        return false;
    }
    hats.retain(|n| !same_step(n.step, step));
    let mut note = Draft::hit(step, vel(rng, 84, 98));
    note.open = true;
    hats.push(note);
    true
}
