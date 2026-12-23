//! 808 de la trap 1 : une note sur chaque kick, tenue jusqu'au kick suivant ; en fin de cellule B et B', parfois un
//! glissé vers l'octave ou la quinte.

use tresi_core::convert::int;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::super::weights::{BASS_INTERVALS_V1, BASS_TURN_V1};
use crate::draft::Draft;
use crate::styles::common::{CELL, chance, vel};
use crate::ticks::LOOP_STEPS;

/// Les notes de 808.
pub fn notes(rng: &mut Rng, e: f64, root: i32, kicks: &[Draft]) -> Vec<Draft> {
    let mut starts: Vec<i32> = kicks.iter().map(|n| int(n.step)).collect();
    starts.sort_unstable();
    starts.dedup();
    let mut pitch = root;
    let mut notes = Vec::new();
    for (i, &s) in starts.iter().enumerate() {
        let next = starts.get(i + 1).map_or(LOOP_STEPS, |&n| f64::from(n));
        if s % CELL == 0 {
            pitch = root;
        } else if chance(rng, 0.3) {
            pitch = root + pick(rng, BASS_INTERVALS_V1);
        }
        let len = (next - f64::from(s)).min(16.0);
        notes.push(Draft::held(f64::from(s), len, pitch, vel(rng, 100, 114)));
    }
    for c in [1, 3] {
        if !chance(rng, 0.15 + 0.5 * e) {
            continue;
        }
        turn(rng, root, c, &mut notes);
    }
    notes
}

/// Depuis la fondamentale : on monte à l'octave ou à la quinte, ou on descend à la quarte ; sinon on y revient.
fn turn(rng: &mut Rng, root: i32, c: i32, notes: &mut [Draft]) {
    let (lo, hi) = (f64::from(c * CELL), f64::from((c + 1) * CELL));
    let in_cell: Vec<usize> = (0..notes.len())
        .filter(|&i| notes[i].step >= lo && notes[i].step < hi)
        .collect();
    let [.., before, last] = in_cell.as_slice() else { return };
    if notes[*last].step < lo + 16.0 {
        return;
    }
    let before_midi = notes[*before].midi;
    let midi = if before_midi == root {
        root + pick(rng, BASS_TURN_V1)
    } else {
        root
    };
    notes[*last].midi = midi;
    if midi != before_midi && (midi - before_midi).abs() <= 12 {
        notes[*last].glide_from = Some(before_midi);
    }
}
