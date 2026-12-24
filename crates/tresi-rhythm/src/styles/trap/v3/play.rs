//! 808 et kick de la trap 3 : la cellule A, sa variante B, la variante de B, jouées A, B, A, B'.

use tresi_core::convert::position;
use tresi_core::rng::Rng;

use super::cell::{Cell, cell, mutate};
use super::profile::Bass808;
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance, vel};
use crate::ticks::LOOP_STEPS;

/// Les notes de kick et de 808.
pub fn notes(rk: &mut Rng, rb: &mut Rng, e: f64, root: i32, profile: &Bass808) -> (Vec<Draft>, Vec<Draft>) {
    let a = cell(rk, rb, e, profile);
    let b = mutate(rk, rb, e, &a, profile);
    let b2 = mutate(rk, rb, e, &b, profile);
    let (kicks, mut bass) = play(rk, rb, &[a, b, b2], root);
    sort_by_step(&mut bass);
    add_glides(rb, e, &mut bass);
    hold_until_next(&mut bass);
    (kicks, bass)
}

fn play(rk: &mut Rng, rb: &mut Rng, cells: &[Cell; 3], root: i32) -> (Vec<Draft>, Vec<Draft>) {
    let (mut kicks, mut bass) = (Vec::new(), Vec::new());
    for c in 0..CELLS {
        let cell = &cells[CELL_ORDER[position(c)]];
        for &s in &cell.kicks {
            let v = if s % 16 == 0 {
                vel(rk, 112, 124)
            } else {
                vel(rk, 100, 114)
            };
            kicks.push(Draft::hit(f64::from(c * CELL + s), v));
        }
        for (&s, &p) in cell.bass.iter().zip(&cell.pitches) {
            let v = if s % 16 == 0 {
                vel(rb, 106, 118)
            } else {
                vel(rb, 98, 112)
            };
            bass.push(Draft::pitched(f64::from(c * CELL + s), root + p, v));
        }
    }
    (kicks, bass)
}

/// Glissés : rares (une note sur huit à l'énergie 50), toujours depuis la note précédente, à une octave au plus.
fn add_glides(rb: &mut Rng, e: f64, bass: &mut [Draft]) {
    for i in 1..bass.len() {
        let (prev, midi) = (bass[i - 1].midi, bass[i].midi);
        if prev != midi && (prev - midi).abs() <= 12 && chance(rb, 0.04 + 0.16 * e) {
            bass[i].glide_from = Some(prev);
        }
    }
}

/// Chaque note de 808 tient jusqu'à la suivante, d'un pas à une mesure, sans dépasser la boucle.
fn hold_until_next(bass: &mut [Draft]) {
    for i in 0..bass.len() {
        let next = bass.get(i + 1).map_or(LOOP_STEPS, |n| n.step);
        let step = bass[i].step;
        bass[i].len = Some(1.0_f64.max((next - step).min(16.0).min(LOOP_STEPS - step)));
    }
}
