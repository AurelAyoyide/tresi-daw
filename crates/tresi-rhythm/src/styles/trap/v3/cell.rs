//! 808 et kick de la trap 3 : écrits ensemble par cellule de deux mesures (A, sa variante B, la variante de B).

use tresi_core::collections::{OrderedMap, OrderedSet};
use tresi_core::js::{clamp, round};
use tresi_core::rng::Rng;
use tresi_core::weights::{Weights, pick};

use super::super::weights::{BASS_CELL_V3, BASS_INTERVALS_V3, BASS_WITH_KICK_V3, KICK_CELL_V3};
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, CELL_ORDER, CELLS, CLAP, chance, index, sorted, vel};
use crate::ticks::LOOP_STEPS;

/// Une cellule : départs de 808 (avec hauteurs) et kicks, en pas de la cellule (0 à 31).
struct Cell {
    bass: Vec<i32>,
    pitches: Vec<i32>,
    kicks: Vec<i32>,
}

/// Les notes de kick et de 808.
pub fn notes(rk: &mut Rng, rb: &mut Rng, e: f64, root: i32) -> (Vec<Draft>, Vec<Draft>) {
    let a = cell(rk, rb, e);
    let b = mutate(rk, rb, e, &a);
    let b2 = mutate(rk, rb, e, &b);
    let cells = [a, b, b2];
    let (mut kicks, mut bass) = (Vec::new(), Vec::new());
    for c in 0..CELLS {
        let cell = &cells[CELL_ORDER[c as usize]];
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
    sort_by_step(&mut bass);
    // Glissés : rares (une note sur huit à l'énergie 50), toujours depuis la note précédente.
    for i in 1..bass.len() {
        let (prev, midi) = (bass[i - 1].midi, bass[i].midi);
        if prev != midi && (prev - midi).abs() <= 12 && chance(rb, 0.04 + 0.16 * e) {
            bass[i].glide_from = Some(prev);
        }
    }
    for i in 0..bass.len() {
        let next = bass.get(i + 1).map_or(LOOP_STEPS, |n| n.step);
        let step = bass[i].step;
        bass[i].len = Some(1.0_f64.max((next - step).min(16.0).min(LOOP_STEPS - step)));
    }
    (kicks, bass)
}

/// Aucun pas de `set` à moins d'un pas de `s` (`farFrom`).
fn far_from(set: &[i32], s: i32) -> bool {
    !set.iter().any(|t| (t - s).abs() <= 1)
}

/// Jusqu'à `count` pas tirés, hors de `taken`, chacun accepté par `ok` (`pickSteps`).
fn pick_steps(
    rng: &mut Rng,
    weights: &Weights,
    count: usize,
    taken: &[i32],
    ok: impl Fn(i32, &OrderedSet<i32>) -> bool,
) -> OrderedSet<i32> {
    let mut out = OrderedSet::new();
    for _ in 0..80 {
        if out.len() >= count {
            break;
        }
        let s = pick(rng, weights);
        if taken.contains(&s) || out.contains(s) || !ok(s, &out) {
            continue;
        }
        out.insert(s);
    }
    out
}

fn cell(rk: &mut Rng, rb: &mut Rng, e: f64) -> Cell {
    let mut bass: OrderedSet<i32> = [0].into_iter().collect();
    let n_bass = clamp(round(0.3 + 1.6 * e + 0.9 * rb.next_f64()), 0.0, 4.0) as usize;
    let first = bass.as_slice().to_vec();
    for &s in pick_steps(rb, BASS_CELL_V3, n_bass, &first, |s, _| far_from(&first, s)).as_slice() {
        bass.insert(s);
    }
    let mut kicks: OrderedSet<i32> = [0].into_iter().collect();
    for &s in bass.as_slice() {
        if s != 0 && s % 16 != CLAP && chance(rk, BASS_WITH_KICK_V3) {
            kicks.insert(s);
        }
    }
    let n_kick = clamp(round(0.9 + 2.6 * e + 0.8 * rk.next_f64()), 0.0, 5.0) as usize;
    let taken = kicks.as_slice().to_vec();
    let ok = |s: i32, out: &OrderedSet<i32>| s % 16 != CLAP && far_from(&taken, s) && far_from(out.as_slice(), s);
    for &s in pick_steps(rk, KICK_CELL_V3, n_kick, &taken, ok).as_slice() {
        kicks.insert(s);
    }
    let starts = sorted(bass.as_slice());
    let pitches = (0..starts.len())
        .map(|i| if i == 0 { 0 } else { pick(rb, BASS_INTERVALS_V3) })
        .collect();
    Cell {
        bass: starts,
        pitches,
        kicks: sorted(kicks.as_slice()),
    }
}

/// La variante : on déplace ou on retire une note de 808, on change un kick, parfois une hauteur.
fn mutate(rk: &mut Rng, rb: &mut Rng, e: f64, cell: &Cell) -> Cell {
    let mut bass: OrderedMap<i32, i32> = OrderedMap::new();
    for (&s, &p) in cell.bass.iter().zip(&cell.pitches) {
        bass.insert(s, p);
    }
    let mut kicks: OrderedSet<i32> = cell.kicks.iter().copied().collect();
    let movable: Vec<i32> = cell.bass.iter().copied().filter(|&s| s != 0).collect();
    if !movable.is_empty() && chance(rb, 0.55) {
        let gone = movable[index(rb, movable.len())];
        bass.remove(gone);
        if chance(rk, 0.5) {
            kicks.remove(gone);
        }
    }
    if chance(rb, 0.7) {
        let keys: Vec<i32> = bass.keys().collect();
        for &s in pick_steps(rb, BASS_CELL_V3, 1, &keys, |s, _| far_from(&keys, s)).as_slice() {
            bass.insert(s, pick(rb, BASS_INTERVALS_V3));
            if s % 16 != CLAP && chance(rk, BASS_WITH_KICK_V3) {
                kicks.insert(s);
            }
        }
    }
    if chance(rk, 0.6) {
        change_kick(rk, &bass, &mut kicks);
    }
    if bass.len() > 1 && chance(rb, 0.3 + 0.3 * e) {
        let keys: Vec<i32> = bass.keys().filter(|&s| s != 0).collect();
        let s = keys[index(rb, keys.len())];
        bass.insert(s, pick(rb, BASS_INTERVALS_V3));
    }
    let mut starts: Vec<i32> = bass.keys().collect();
    starts.sort_unstable();
    let pitches = starts
        .iter()
        .map(|&s| bass.get(s).copied().unwrap_or_default())
        .collect();
    Cell {
        bass: starts,
        pitches,
        kicks: sorted(kicks.as_slice()),
    }
}

/// Un kick sans 808 s'en va, un autre arrive.
fn change_kick(rk: &mut Rng, bass: &OrderedMap<i32, i32>, kicks: &mut OrderedSet<i32>) {
    let extra: Vec<i32> = kicks
        .as_slice()
        .iter()
        .copied()
        .filter(|&s| s != 0 && !bass.contains_key(s))
        .collect();
    if !extra.is_empty() {
        kicks.remove(extra[index(rk, extra.len())]);
    }
    let taken = kicks.as_slice().to_vec();
    for &s in pick_steps(rk, KICK_CELL_V3, 1, &taken, |s, _| {
        s % 16 != CLAP && far_from(&taken, s)
    })
    .as_slice()
    {
        kicks.insert(s);
    }
}
