//! Roulements de charleston des versions 1 et 2 : triples croches, triolets de doubles, triolets de triples.

use tresi_core::convert::{int, position};
use tresi_core::num::round_half_up as round;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::{ROLL_END, ROLL_TYPE};
use crate::draft::Draft;
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance};

/// Un roulement : départ dans la cellule, pas entre deux coups, pas couverts, force qui descend.
#[derive(Clone, Copy, Debug)]
pub struct Roll {
    start: f64,
    every: f64,
    span: f64,
    down: bool,
}

/// Pas par coup et pas couverts de chaque type (l'ordre compte pour le tirage).
const TYPES: [(f64, f64); 3] = [(1.0 / 2.0, 2.0), (2.0 / 3.0, 2.0), (1.0 / 3.0, 1.0)];

/// Les roulements d'une cellule : une ou deux places, à la fin d'un temps ou de la mesure (`rollsOf`).
pub fn cell(rng: &mut Rng, rate: f64) -> Vec<Roll> {
    let mut out = Vec::new();
    for m in [0, 1] {
        if !chance(rng, rate) {
            continue;
        }
        let (every, span) = TYPES[position(pick(rng, ROLL_TYPE))];
        let end = pick(rng, ROLL_END);
        let start = f64::from(m * 16 + end) - span;
        out.push(Roll {
            start,
            every,
            span,
            down: chance(rng, 0.25),
        });
    }
    out
}

/// Place les roulements des cellules A, B, B' dans la boucle : ils remplacent les coups qu'ils couvrent.
pub fn apply(hats: &mut Vec<Draft>, cells: &[Vec<Roll>; 3]) {
    for c in 0..CELLS {
        for roll in &cells[CELL_ORDER[position(c)]] {
            let start = f64::from(c * CELL) + roll.start;
            let end = start + roll.span;
            hats.retain(|n| n.step < start || n.step >= end);
            let count = int(round(roll.span / roll.every));
            for i in 0..count {
                let x = f64::from(i) / f64::from(count);
                let ramp = if roll.down { 1.0 - x } else { x };
                hats.push(Draft::hit(
                    start + f64::from(i) * roll.every,
                    int(round(45.0 + 55.0 * ramp)),
                ));
            }
        }
    }
}
