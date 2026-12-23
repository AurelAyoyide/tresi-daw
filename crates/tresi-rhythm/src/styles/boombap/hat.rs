//! Charleston du boom bap : des croches appuyées sur les temps, quelques doubles croches, une ouverte parfois.

use tresi_core::collections::OrderedMap;
use tresi_core::convert::position;
use tresi_core::rng::Rng;

use super::weights::HAT_SIXTEENTHS;
use crate::draft::Draft;
use crate::styles::common::{CELL_ORDER, CELLS, chance, vel};
use crate::ticks::LOOP_STEPS;

/// Une mesure de charleston : pas et force (dans l'ordre d'insertion).
type Bar = OrderedMap<i32, i32>;

/// Les notes de charleston, ouvertes comprises.
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut bar_of = || bar(rng, e);
    let cells: [[Bar; 2]; 3] = [[bar_of(), bar_of()], [bar_of(), bar_of()], [bar_of(), bar_of()]];
    let open_at = if chance(rng, 0.5) {
        Some(if chance(rng, 0.7) { 14 } else { 6 })
    } else {
        None
    };
    let mut notes = Vec::new();
    for c in 0..CELLS {
        for m in 0..2 {
            let base = (c * 2 + m) * 16;
            for (s, &v) in cells[CELL_ORDER[position(c)]][position(m)].iter() {
                let open = m == 1 && open_at == Some(s);
                let mut note = Draft::hit(f64::from(base + s), if open { vel(rng, 80, 94) } else { v });
                if open {
                    open_hat(&mut note);
                }
                notes.push(note);
            }
        }
    }
    change_last(rng, &mut notes);
    notes
}

fn bar(rng: &mut Rng, e: f64) -> Bar {
    let mut steps = Bar::new();
    for s in (0..16).step_by(2) {
        let v = if s % 4 == 0 {
            vel(rng, 84, 100)
        } else {
            vel(rng, 58, 76)
        };
        steps.insert(s, v);
    }
    for &(s, w) in HAT_SIXTEENTHS {
        if chance(rng, w * (0.35 + 0.9 * e)) {
            steps.insert(s, vel(rng, 38, 54));
        }
    }
    steps
}

fn open_hat(note: &mut Draft) {
    note.open = true;
    note.len = Some(2.0);
}

/// Fin de boucle : la dernière charleston change (enlevée, ou ouverte).
fn change_last(rng: &mut Rng, notes: &mut Vec<Draft>) {
    let mut last: Option<usize> = None;
    for (i, n) in notes.iter().enumerate() {
        if n.step >= LOOP_STEPS - 2.0 && last.is_none_or(|j| n.step > notes[j].step) {
            last = Some(i);
        }
    }
    let Some(i) = last else { return };
    if chance(rng, 0.5) {
        if chance(rng, 0.5) {
            notes.remove(i);
        } else {
            open_hat(&mut notes[i]);
        }
    }
}
