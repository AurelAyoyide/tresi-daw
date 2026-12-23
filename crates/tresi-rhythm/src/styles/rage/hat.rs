//! Charleston de la rage, en trois manières (0 clairsemée, 1 croches avec frisés, 2 croches avec rafales) ; la 1re et
//! la 2e mesure d'une cellule diffèrent, la 8e a sa variante. Les ouvertes remplacent le coup fermé de leur pas.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::position;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::open::OpenCells;
use super::weights::BURST_STARTS;
use crate::draft::Draft;
use crate::styles::common::{CELL_ORDER, CELLS, chance, sorted, vel};

/// Une mesure de charleston : pas joués (doubles croches) et frisés (4 coups dans une double croche).
pub struct Bar {
    steps: Vec<i32>,
    flicks: Vec<i32>,
}

/// La manière de la boucle, et ses trois mesures types (1re mesure, 2e mesure, 8e mesure).
pub fn bars(rng: &mut Rng, e: f64) -> (i32, [Bar; 3]) {
    let mode = pick(
        rng,
        &[(0, 0.08_f64.max(0.45 - 0.35 * e)), (1, 0.3), (2, 0.25 + 0.35 * e)],
    );
    let mut bars = [
        bar(rng, e, mode, false),
        bar(rng, e, mode, true),
        bar(rng, e, mode, true),
    ];
    if chance(rng, e) && !bars[2].flicks.contains(&14) {
        bars[2].steps.retain(|&s| s != 14);
        bars[2].flicks.push(14);
    }
    (mode, bars)
}

/// Les trois manières (la valeur est écrite dans la boucle, `hatMode`).
const SPARSE: i32 = 0;
const FLICKS: i32 = 1;

/// Les notes de charleston fermée et de charleston ouverte.
pub fn notes(rh: &mut Rng, ro: &mut Rng, bars: &[Bar; 3], opens: &OpenCells) -> (Vec<Draft>, Vec<Draft>) {
    let (mut hats, mut open_notes) = (Vec::new(), Vec::new());
    for c in 0..CELLS {
        let cell_opens = &opens[CELL_ORDER[position(c)]];
        for half in 0..2 {
            let bar = c * 2 + half;
            let t = &bars[if bar == 7 { 2 } else { position(half) }];
            let open_here = opens_in_bar(cell_opens, half, t);
            let base = bar * 16;
            closed(rh, &mut hats, base, t, &open_here);
            open_notes.extend(
                open_here
                    .iter()
                    .map(|&s| Draft::hit(f64::from(base + s), vel(ro, 90, 104))),
            );
        }
    }
    (hats, open_notes)
}

/// Les ouvertes de cette mesure de la cellule, sauf sur un frisé.
fn opens_in_bar(cell_opens: &[i32], half: i32, t: &Bar) -> Vec<i32> {
    cell_opens
        .iter()
        .filter(|&&s| s.div_euclid(16) == half)
        .map(|&s| s % 16)
        .filter(|s| !t.flicks.contains(s))
        .collect()
}

/// Les coups fermés (sauf sous une ouverte), puis les frisés de quatre coups.
fn closed(rh: &mut Rng, hats: &mut Vec<Draft>, base: i32, t: &Bar, open_here: &[i32]) {
    for &s in t.steps.iter().filter(|s| !open_here.contains(s)) {
        let v = if s % 4 == 0 {
            vel(rh, 96, 110)
        } else if s % 2 == 0 {
            vel(rh, 86, 100)
        } else {
            vel(rh, 76, 92)
        };
        hats.push(Draft::hit(f64::from(base + s), v));
    }
    for &s in &t.flicks {
        for i in 0..4 {
            hats.push(Draft::hit(f64::from(base + s) + f64::from(i) / 4.0, vel(rh, 48, 78)));
        }
    }
}

fn bar(rng: &mut Rng, e: f64, mode: i32, second: bool) -> Bar {
    if mode == SPARSE {
        return Bar {
            steps: sparse(rng, e, second),
            flicks: Vec::new(),
        };
    }
    let mut steps = eighths(rng, mode);
    let mut flicks = Vec::new();
    if mode == FLICKS {
        if chance(rng, if second { 0.8 } else { 0.2 * e }) {
            for s in [4, 12] {
                steps.remove(s);
                flicks.push(s);
            }
        }
    } else if chance(rng, 0.75 + 0.2 * e) {
        let k = pick(rng, BURST_STARTS);
        for s in [k, k + 1, k + 2] {
            steps.insert(s);
        }
    }
    Bar {
        steps: sorted(steps.as_slice()),
        flicks,
    }
}

/// Clairsemée : la rafale de trois doubles croches sur le 1, puis une à trois croches.
fn sparse(rng: &mut Rng, e: f64, second: bool) -> Vec<i32> {
    let mut steps = OrderedSet::new();
    for s in [0, 1, 2] {
        steps.insert(s);
    }
    let tail: &[i32] = if second { &[8, 10, 12] } else { &[6] };
    for &s in tail {
        if chance(rng, 0.8) {
            steps.insert(s);
        }
    }
    if chance(rng, 0.3 * e) {
        steps.insert(14);
    }
    sorted(steps.as_slice())
}

/// Les croches, presque toutes sur les temps, plus ou moins tenues entre eux selon la manière.
fn eighths(rng: &mut Rng, mode: i32) -> OrderedSet<i32> {
    let mut steps = OrderedSet::new();
    for s in (0..16).step_by(2) {
        let p = if s % 4 == 0 {
            0.97
        } else if mode == FLICKS {
            0.7
        } else {
            0.95
        };
        if chance(rng, p) {
            steps.insert(s);
        }
    }
    steps
}
