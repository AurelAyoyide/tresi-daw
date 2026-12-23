//! Shaker du boom bap : une mesure type en doubles croches, appuyée sur les croches, une variante en fin de phrase.

use tresi_core::collections::OrderedMap;
use tresi_core::convert::int;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;

use crate::draft::Draft;
use crate::styles::common::{BARS, chance, vel};

/// Les notes de shaker (la piste `perc` du boom bap).
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let main = bar(rng, e);
    let variant = bar(rng, e);
    let mut notes = Vec::new();
    for b in 0..BARS {
        let steps = if b == 3 || b == 7 { &variant } else { &main };
        for (s, &v) in steps.iter() {
            let v = int(clamp(f64::from(v) + round(rng.next_f64() * 8.0 - 4.0), 1.0, 127.0));
            notes.push(Draft::hit(f64::from(b * 16 + s), v));
        }
    }
    notes
}

fn bar(rng: &mut Rng, e: f64) -> OrderedMap<i32, i32> {
    let mut steps = OrderedMap::new();
    for s in 0..16 {
        let eighth = s % 2 == 0;
        let keep = if eighth {
            chance(rng, 0.8 + 0.15 * e)
        } else {
            chance(rng, 0.05 + 0.35 * e)
        };
        if keep {
            let v = if !eighth {
                vel(rng, 30, 46)
            } else if s % 4 == 2 {
                vel(rng, 62, 76)
            } else {
                vel(rng, 50, 64)
            };
            steps.insert(s, v);
        }
    }
    steps
}
