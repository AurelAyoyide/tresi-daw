//! Charleston de la drill : groupes de 3, 3 et 2, des coups en plus, des roulements.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{int, position};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::{HAT_BASE, HAT_EXTRA, HAT_ROLL_AT, HAT_ROLL_K};
use crate::draft::Draft;
use crate::styles::common::{BARS, chance, sorted, vel};

/// Deux mesures types répétées, une variante en 8e mesure, des roulements.
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let bars = [bar(rng, e), bar(rng, e)];
    let variant = bar(rng, e);
    let mut notes = Vec::new();
    for b in 0..BARS {
        let steps = if b == 7 { &variant } else { &bars[position(b % 2)] };
        for &s in steps {
            let v = if s % 4 == 1 {
                vel(rng, 48, 66)
            } else {
                vel(rng, 84, 102)
            };
            notes.push(Draft::hit(f64::from(b * 16 + s), v));
        }
    }
    for phrase in [0, 1] {
        for at in roll_places(rng, e) {
            add_roll(rng, e, &mut notes, f64::from(phrase * 64 + at));
        }
    }
    notes
}

fn bar(rng: &mut Rng, e: f64) -> Vec<i32> {
    let mut steps: OrderedSet<i32> = HAT_BASE.into_iter().collect();
    for &(s, w) in HAT_EXTRA {
        if chance(rng, clamp(w * (0.3 + 0.75 * e), 0.0, 0.8)) {
            steps.insert(s);
        }
    }
    sorted(steps.as_slice())
}

/// Fin de la mesure 1, fin de la mesure 3 ou début de la mesure 4 de chaque phrase (positions du kit).
fn roll_places(rng: &mut Rng, e: f64) -> Vec<i32> {
    let count = usize::from(chance(rng, 0.12 + 0.4 * e)) + usize::from(chance(rng, 0.25 * e));
    let mut places = Vec::new();
    for _ in 0..count {
        let at = pick(rng, HAT_ROLL_AT);
        if !places.contains(&at) {
            places.push(at);
        }
    }
    places
}

fn add_roll(rng: &mut Rng, e: f64, notes: &mut Vec<Draft>, start: f64) {
    let k = pick(rng, HAT_ROLL_K);
    let span = if chance(rng, 0.25 + 0.4 * e) { 4 } else { 2 };
    let down = chance(rng, 0.3);
    let end = start + f64::from(span);
    notes.retain(|n| !(n.step >= start && n.step < end));
    let total = span * k;
    for i in 0..total {
        let x = f64::from(i) / f64::from(total);
        let ramp = if down { 1.0 - x } else { x };
        notes.push(Draft::hit(
            start + f64::from(i) / f64::from(k),
            int(round(38.0 + 58.0 * ramp)),
        ));
    }
}
