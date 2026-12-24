//! Un roulement du hood trap : des coups rapprochés sur un ou deux pas, dont la force monte, descend ou reste plate.

use tresi_core::convert::int;
use tresi_core::num::round_half_up as round;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::RAMP;
use crate::draft::Draft;
use crate::styles::common::vel;

/// Les coups d'un roulement de `span` pas, un tous les `every` pas, à partir du pas `start`.
pub fn hits(rng: &mut Rng, start: f64, span: f64, every: f64) -> Vec<Draft> {
    let n = int(round(span / every));
    let ramp = pick(rng, RAMP);
    let flat = vel(rng, 92, 112);
    (0..n)
        .map(|i| {
            let x = f64::from(i) / f64::from((n - 1).max(1));
            let v = match ramp {
                0 => int(round(30.0 + 90.0 * x)),
                1 => int(round(124.0 - 80.0 * x)),
                _ => flat,
            };
            Draft::hit(start + f64::from(i) * every, v)
        })
        .collect()
}
