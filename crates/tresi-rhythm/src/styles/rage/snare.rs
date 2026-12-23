//! Snare de la rage : un coup sur le 2 de la 1re mesure de chaque cellule (parfois), un roulement qui monte en fin de
//! boucle.

use tresi_core::convert::int;
use tresi_core::num::round_half_up as round;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::SNARE_ROLL_FROM;
use crate::draft::Draft;
use crate::styles::common::{CELL, CELLS, CLAP, chance, vel};

/// Les notes de snare.
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut notes = Vec::new();
    if chance(rng, 0.3 + 0.25 * e) {
        for c in 0..CELLS {
            notes.push(Draft::hit(f64::from(c * CELL + 4), vel(rng, 92, 104)));
        }
    }
    if chance(rng, 0.2 + 0.55 * e) {
        let from = pick(rng, SNARE_ROLL_FROM);
        let (start, total) = (7 * 16 + from, 16 - from);
        for i in 0..total {
            if start + i != 7 * 16 + CLAP {
                let v = int(round(52.0 + (62.0 * f64::from(i)) / f64::from(total)));
                notes.push(Draft::hit(f64::from(start + i), v));
            }
        }
    }
    notes
}
