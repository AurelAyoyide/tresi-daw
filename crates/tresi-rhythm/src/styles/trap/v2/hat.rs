//! Charleston de la trap 2 : les croches, des doubles croches aux pas mesurés, des roulements, des ouvertes.

use tresi_core::convert::{position, small};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::super::rolls;
use super::super::shared::open_at;
use super::super::weights::{HAT_16TH_V2, HAT_EIGHTH_PROB_V2, OPEN_V2};
use crate::draft::Draft;
use crate::styles::common::{BARS, chance, vel};

/// Les notes de charleston (les ouvertes portent `open`).
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let bars = [bar(rng, e), bar(rng, e)];
    let variant = bar(rng, e);
    let mut hats = Vec::new();
    for b in 0..BARS {
        for &s in if b == 7 { &variant } else { &bars[position(b % 2)] } {
            let v = if s % 2 == 0 {
                vel(rng, 86, 104)
            } else {
                vel(rng, 60, 80)
            };
            hats.push(Draft::hit(f64::from(b * 16 + s), v));
        }
    }
    let rate = 0.1 + 0.3 * e;
    let cells = [rolls::cell(rng, rate), rolls::cell(rng, rate), rolls::cell(rng, rate)];
    rolls::apply(&mut hats, &cells);
    // Charleston ouverte : surtout sur le 2 ou le 4, dans beaucoup de mesures.
    for b in 0..BARS {
        let mut places = Vec::new();
        if chance(rng, 0.75 + 0.2 * e) {
            places.push(pick(rng, OPEN_V2));
        }
        if chance(rng, 0.3 + 0.2 * e) {
            let second = pick(rng, OPEN_V2);
            if !places.contains(&second) {
                places.push(second);
            }
        }
        for at in places {
            open_at(rng, &mut hats, f64::from(b * 16 + at));
        }
    }
    hats
}

fn bar(rng: &mut Rng, e: f64) -> Vec<i32> {
    let mut steps = Vec::new();
    for (i, &p) in HAT_EIGHTH_PROB_V2.iter().enumerate() {
        if chance(rng, p) {
            steps.push(small(i) * 2);
        }
    }
    for &(step, w) in HAT_16TH_V2 {
        if chance(rng, w * (0.32 + 0.62 * e)) {
            steps.push(step);
        }
    }
    steps.sort_unstable();
    steps
}
