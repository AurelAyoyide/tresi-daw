//! 808 de la trap 2 : une ligne indépendante du kick, longue, avec des glissés ; deux mesures types, puis B et B'.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, position, small};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::super::shared::BarPair;
use super::super::weights::{BASS_INTERVALS_V2, BASS_STEPS_V2, GLIDE_ALT_V2};
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance, index, sorted, vel};
use crate::ticks::LOOP_STEPS;

/// Les notes de 808 ; `kicks` donne les kicks de chaque cellule, vers lesquels la 808 se décale parfois.
pub fn notes(rng: &mut Rng, e: f64, root: i32, kicks: &[BarPair; 3]) -> Vec<Draft> {
    let a = [bar(rng, e, &kicks[0][0]), bar(rng, e, &kicks[0][1])];
    let b = [a[0].clone(), mutate(rng, &a[1], &kicks[1][1])];
    let b2 = [b[0].clone(), mutate(rng, &b[1], &kicks[2][1])];
    let cells = [a, b, b2];
    let mut notes: Vec<Draft> = Vec::new();
    let mut prev: Option<i32> = None;
    for c in 0..CELLS {
        for (m, bar) in cells[CELL_ORDER[position(c)]].iter().enumerate() {
            for &s in bar {
                let step = f64::from(c * CELL + small(m) * 16 + s);
                let midi = if notes.is_empty() || (s == 0 && m == 0) {
                    root
                } else {
                    root + pick(rng, BASS_INTERVALS_V2)
                };
                let glide_from = glide(rng, e, prev, midi);
                let v = if s == 0 || s == 12 {
                    vel(rng, 106, 118)
                } else {
                    vel(rng, 96, 110)
                };
                let mut note = Draft::pitched(step, midi, v);
                note.glide_from = glide_from;
                notes.push(note);
                prev = Some(midi);
            }
        }
    }
    // Chaque note tient jusqu'à la suivante (12 pas au plus) ; la dernière s'arrête à la fin de la boucle.
    sort_by_step(&mut notes);
    for i in 0..notes.len() {
        let next = notes.get(i + 1).map_or(LOOP_STEPS, |n| n.step);
        let step = notes[i].step;
        notes[i].len = Some(1.0_f64.max((next - step).min(12.0).min(LOOP_STEPS - step)));
    }
    notes
}

fn glide(rng: &mut Rng, e: f64, prev: Option<i32>, midi: i32) -> Option<i32> {
    let prev = prev?;
    if !chance(rng, 0.3 + 0.4 * e) {
        return None;
    }
    if prev != midi && (prev - midi).abs() <= 12 {
        Some(prev)
    } else {
        Some(midi + pick(rng, GLIDE_ALT_V2))
    }
}

/// Un pas de 808 tombe parfois sur un kick proche : la moitié des départs mesurés sont sur un kick.
fn step(rng: &mut Rng, kicks: &[i32]) -> i32 {
    let s = pick(rng, BASS_STEPS_V2);
    // Les départs sur un pas impair (contretemps) restent tels quels : les kicks, eux, sont sur les pas pairs.
    if s % 2 != 0 || kicks.is_empty() || !chance(rng, 0.75) {
        return s;
    }
    let even: Vec<i32> = kicks.iter().copied().filter(|k| k % 2 == 0).collect();
    let mut near: Vec<i32> = even.iter().copied().filter(|k| (k - s).abs() <= 2).collect();
    if near.is_empty() {
        near = even.iter().copied().filter(|k| (k - s).abs() <= 4).collect();
    }
    if near.is_empty() {
        s
    } else {
        near[index(rng, near.len())]
    }
}

fn bar(rng: &mut Rng, e: f64, kicks: &[i32]) -> Vec<i32> {
    let n = count(clamp(round(0.9 + 1.5 * e + rng.next_f64() * 1.1), 1.0, 4.0));
    let mut steps = OrderedSet::new();
    for _ in 0..60 {
        if steps.len() >= n {
            break;
        }
        steps.insert(step(rng, kicks));
    }
    sorted(steps.as_slice())
}

fn mutate(rng: &mut Rng, bar: &[i32], kicks: &[i32]) -> Vec<i32> {
    let mut out: OrderedSet<i32> = bar.iter().copied().collect();
    let movable: Vec<i32> = bar.iter().copied().filter(|&s| s != 0).collect();
    if !movable.is_empty() && chance(rng, 0.6) {
        out.remove(movable[index(rng, movable.len())]);
    }
    for _ in 0..40 {
        let s = step(rng, kicks);
        if !out.contains(s) {
            out.insert(s);
            break;
        }
    }
    sorted(out.as_slice())
}
