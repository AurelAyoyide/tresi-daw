//! Charleston du hood trap : chaque temps de la cellule tire une figure de quatre doubles croches mesurée dans le kit
//! (80 temps), dont certaines portent un roulement, surtout en quadruples croches. Les ouvertes jouent à part.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::{pick, pick_index};

use super::roll;
use super::weights::{HAT_ROLL_EVERY, OPEN};
use crate::draft::Draft;
use crate::styles::common::{CELL, sorted, vel};

/// Comment l'Énergie pèse sur une figure.
#[derive(Clone, Copy)]
enum Density {
    /// Moins souvent avec de l'Énergie.
    Sparse,
    /// Sans changement.
    Plain,
    /// Plus souvent avec de l'Énergie (figures pleines et roulements).
    Dense,
}

/// Une figure d'un temps : les doubles croches jouées, le roulement (premier pas, longueur), et combien de temps du
/// kit la jouent.
struct Figure {
    hits: &'static [i32],
    roll: Option<(i32, i32)>,
    weight: f64,
    density: Density,
}

const fn fig(hits: &'static [i32], roll: Option<(i32, i32)>, weight: f64, density: Density) -> Figure {
    Figure {
        hits,
        roll,
        weight,
        density,
    }
}

/// Les figures du kit, de la plus jouée à la moins jouée (quatre temps rares de roulements longs sont laissés).
const FIGURES: [Figure; 14] = [
    fig(&[0, 2], None, 13.0, Density::Plain),
    fig(&[0], None, 8.0, Density::Sparse),
    fig(&[0, 1, 2], None, 8.0, Density::Dense),
    fig(&[0, 2, 3], None, 7.0, Density::Dense),
    fig(&[0, 1, 2, 3], None, 7.0, Density::Dense),
    fig(&[], None, 6.0, Density::Sparse),
    fig(&[], Some((0, 2)), 6.0, Density::Dense),
    fig(&[2], None, 5.0, Density::Sparse),
    fig(&[0], Some((2, 2)), 5.0, Density::Dense),
    fig(&[2, 3], None, 3.0, Density::Plain),
    fig(&[0, 1], None, 3.0, Density::Plain),
    fig(&[0, 1, 3], None, 2.0, Density::Dense),
    fig(&[], Some((2, 2)), 2.0, Density::Dense),
    fig(&[0, 3], None, 1.0, Density::Sparse),
];

/// Les poids des figures à cette Énergie : ceux du kit à 50.
fn weights(e: f64) -> Vec<f64> {
    FIGURES
        .iter()
        .map(|f| match f.density {
            Density::Sparse => f.weight * (1.5 - e),
            Density::Plain => f.weight,
            Density::Dense => f.weight * (0.5 + e),
        })
        .collect()
}

/// Les coups d'un temps qui commence au pas `at`.
fn beat(rng: &mut Rng, figure: &Figure, at: i32) -> Vec<Draft> {
    let mut out: Vec<Draft> = figure
        .hits
        .iter()
        .map(|&k| {
            let v = if k % 2 == 0 {
                vel(rng, 108, 124)
            } else {
                vel(rng, 88, 110)
            };
            Draft::hit(f64::from(at + k), v)
        })
        .collect();
    if let Some((from, span)) = figure.roll {
        let every = f64::from(pick(rng, HAT_ROLL_EVERY)) / 24.0;
        out.extend(roll::hits(rng, f64::from(at + from), f64::from(span), every));
    }
    out
}

/// Les charlestons fermées d'une cellule, en pas de la cellule.
fn closed(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let table = weights(e);
    let mut out = Vec::new();
    for at in (0..CELL).step_by(4) {
        let i = pick_index(rng, &table).unwrap_or_default();
        out.extend(beat(rng, &FIGURES[i], at));
    }
    out
}

/// Les charlestons d'une cellule : les fermées, puis les ouvertes (de 1 à 6), à part. Une ouverte ne retire pas la
/// fermée de son pas : dans le kit, 24 ouvertes sur 35 sonnent avec une fermée.
pub fn cell(rng: &mut Rng, e: f64) -> (Vec<Draft>, Vec<Draft>) {
    let hats = closed(rng, e);
    let n = count(clamp(round(1.0 + 3.0 * e + 2.0 * rng.next_f64()), 1.0, 6.0));
    let mut steps = OrderedSet::new();
    for _ in 0..50 {
        if steps.len() >= n {
            break;
        }
        steps.insert(pick(rng, OPEN));
    }
    let opens: Vec<Draft> = sorted(steps.as_slice())
        .into_iter()
        .map(|s| Draft {
            open: true,
            ..Draft::hit(f64::from(s), vel(rng, 96, 116))
        })
        .collect();
    (hats, opens)
}
