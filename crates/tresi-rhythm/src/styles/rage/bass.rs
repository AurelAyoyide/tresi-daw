//! 808 et kick de la rage : une cellule A, sa variante B, la variante de la variante ; le kick double les départs de
//! la 808 (supposition, à vérifier avec le prochain kit).

use tresi_core::collections::{OrderedMap, OrderedSet};
use tresi_core::convert::{count, position};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::{BASS_INTERVALS, BASS_STEPS};
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, CELL_ORDER, CELLS, CLAP, chance, index, sorted, vel};
use crate::ticks::LOOP_STEPS;

/// Une cellule de deux mesures de 808 : départs (sur les croches) et hauteurs.
struct Cell {
    steps: Vec<i32>,
    pitches: Vec<i32>,
}

/// Les notes de kick et de 808.
pub fn notes(rb: &mut Rng, rk: &mut Rng, e: f64, root: i32) -> (Vec<Draft>, Vec<Draft>) {
    let a = cell(rb, e);
    let b = mutate(rb, e, &a);
    let b2 = mutate(rb, e, &b);
    let cells = [a, b, b2];
    let kick_with: Vec<Vec<i32>> = cells
        .iter()
        .map(|c| {
            c.steps
                .iter()
                .copied()
                .filter(|&s| s % 16 != CLAP && (s % 16 == 0 || chance(rk, 0.55 + 0.4 * e)))
                .collect()
        })
        .collect();
    let (mut bass, mut kicks) = (Vec::new(), Vec::new());
    for c in 0..CELLS {
        let cell = CELL_ORDER[position(c)];
        for (&s, &p) in cells[cell].steps.iter().zip(&cells[cell].pitches) {
            let v = if s % 16 == 0 {
                vel(rb, 110, 122)
            } else {
                vel(rb, 100, 116)
            };
            bass.push(Draft::pitched(f64::from(c * CELL + s), root + p, v));
        }
        for &s in &kick_with[cell] {
            let v = if s % 16 == 0 {
                vel(rk, 116, 127)
            } else {
                vel(rk, 104, 118)
            };
            kicks.push(Draft::hit(f64::from(c * CELL + s), v));
        }
    }
    sort_by_step(&mut bass);
    glides_and_lengths(rb, e, &mut bass);
    (kicks, bass)
}

fn glides_and_lengths(rb: &mut Rng, e: f64, bass: &mut [Draft]) {
    for i in 1..bass.len() {
        let prev = bass[i - 1].midi;
        let midi = bass[i].midi;
        if prev != midi && (prev - midi).abs() <= 12 && chance(rb, 0.04 + 0.12 * e) {
            bass[i].glide_from = Some(prev);
        }
    }
    for i in 0..bass.len() {
        let next = bass.get(i + 1).map_or(LOOP_STEPS, |n| n.step);
        let step = bass[i].step;
        bass[i].len = Some(1.0_f64.max((next - step).min(16.0).min(LOOP_STEPS - step)));
    }
}

fn cell(rng: &mut Rng, e: f64) -> Cell {
    let mut starts: OrderedSet<i32> = [0].into_iter().collect();
    if chance(rng, 0.55 + 0.35 * e) {
        starts.insert(16);
    }
    for bar in [0, 16] {
        let n = count(clamp(round(0.5 + 1.3 * e + 0.9 * rng.next_f64()), 0.0, 3.0));
        let mut added = 0;
        for _ in 0..30 {
            if added >= n {
                break;
            }
            let s = bar + pick(rng, BASS_STEPS);
            if starts.contains(s) {
                continue;
            }
            starts.insert(s);
            added += 1;
        }
    }
    let steps = sorted(starts.as_slice());
    let pitches = steps
        .iter()
        .map(|&s| if s % 16 == 0 { 0 } else { pick(rng, BASS_INTERVALS) })
        .collect();
    Cell { steps, pitches }
}

/// La variante : une relance déplacée ou une hauteur changée ; le 1 de la cellule reste.
fn mutate(rng: &mut Rng, e: f64, cell: &Cell) -> Cell {
    let mut map: OrderedMap<i32, i32> = OrderedMap::new();
    for (&s, &p) in cell.steps.iter().zip(&cell.pitches) {
        map.insert(s, p);
    }
    let movable: Vec<i32> = cell.steps.iter().copied().filter(|&s| s % 16 != 0).collect();
    if !movable.is_empty() && chance(rng, 0.6) {
        map.remove(movable[index(rng, movable.len())]);
    }
    if chance(rng, 0.75) {
        let s = (if chance(rng, 0.65) { 16 } else { 0 }) + pick(rng, BASS_STEPS);
        if !map.contains_key(s) {
            map.insert(s, pick(rng, BASS_INTERVALS));
        }
    }
    if chance(rng, 0.3 + 0.3 * e) {
        let keys: Vec<i32> = map.keys().filter(|&s| s % 16 != 0).collect();
        if !keys.is_empty() {
            let s = keys[index(rng, keys.len())];
            map.insert(s, pick(rng, BASS_INTERVALS));
        }
    }
    let mut steps: Vec<i32> = map.keys().collect();
    steps.sort_unstable();
    let pitches = steps.iter().map(|&s| map.get(s).copied().unwrap_or_default()).collect();
    Cell { steps, pitches }
}
