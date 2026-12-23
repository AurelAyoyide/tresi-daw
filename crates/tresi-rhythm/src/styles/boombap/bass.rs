//! Basse du boom bap : part avec les kicks forts, tient jusqu'au départ suivant (une noire et demie au plus), sans
//! glissé ; parfois une note d'approche un demi-ton sous la fondamentale avant le retour de la cellule.

use tresi_core::convert::int;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::{BASS_INTERVALS, BASS_LAST_CELL};
use crate::draft::Draft;
use crate::styles::common::{CELL, chance, vel};
use crate::ticks::LOOP_STEPS;

/// Les notes de basse.
pub fn notes(rng: &mut Rng, e: f64, root: i32, kicks: &[Draft]) -> Vec<Draft> {
    let mut strong: Vec<i32> = kicks.iter().filter(|n| n.v >= 90).map(|n| int(n.step)).collect();
    strong.sort_unstable();
    let starts: Vec<i32> = strong
        .into_iter()
        .filter(|&s| s % CELL == 0 || chance(rng, 0.8 + 0.15 * e))
        .collect();
    let mut notes = Vec::new();
    for (i, &s) in starts.iter().enumerate() {
        let next = starts.get(i + 1).map_or(int(LOOP_STEPS), |&n| n);
        let pitch = if s % CELL == 0 {
            root + if s / CELL == 3 && chance(rng, 0.35) {
                pick(rng, BASS_LAST_CELL)
            } else {
                0
            }
        } else {
            root + pick(rng, BASS_INTERVALS)
        };
        let approach = next % CELL == 0 && next - s >= 4 && chance(rng, 0.3);
        let len = (next - s).min(6);
        let held = if approach { len.min(next - s - 2) } else { len };
        notes.push(Draft::held(f64::from(s), f64::from(held), pitch, vel(rng, 92, 108)));
        if approach {
            notes.push(Draft::held(f64::from(next - 2), 2.0, root - 1, vel(rng, 78, 92)));
        }
    }
    notes
}
