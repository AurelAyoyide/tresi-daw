//! Charleston de la trap 1 : deux mesures types, une variante en mesure 8, des roulements, une ouverte.

use tresi_core::convert::position;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::super::rolls;
use super::super::shared::open_at;
use super::super::weights::OPEN_AT_V1;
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
    let rate = 0.2 + 0.6 * e;
    let cells = [rolls::cell(rng, rate), rolls::cell(rng, rate), rolls::cell(rng, rate)];
    rolls::apply(&mut hats, &cells);
    // Charleston ouverte : à la fin de la mesure 4 et de la mesure 8, parfois (elle remplace le coup fermé).
    if chance(rng, 0.25 + 0.4 * e) {
        let at = pick(rng, OPEN_AT_V1);
        for b in [3, 7] {
            open_at(rng, &mut hats, f64::from(b * 16 + at));
        }
    }
    hats
}

fn bar(rng: &mut Rng, e: f64) -> Vec<i32> {
    let mut steps = Vec::new();
    for half in [0, 8] {
        let sixteenths = chance(rng, 0.25 + 0.5 * e);
        steps.extend((half..half + 8).step_by(if sixteenths { 1 } else { 2 }));
    }
    steps
}
