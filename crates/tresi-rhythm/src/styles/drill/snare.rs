//! Snare de la drill : toujours sur le 3 de la 1re mesure de chaque cellule ; dans la 2e, sur le 4 (le décalage de la
//! drill, 2 fois sur 3 dans le kit) ou encore sur le 3 ; des roulements en fin de phrase.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{int, position};
use tresi_core::num::round_half_up as round;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::GHOST;
use crate::draft::Draft;
use crate::styles::common::{CELL, CELL_ORDER, CELLS, chance, vel};

/// Un coup de snare dans une cellule.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub step: i32,
    pub v: i32,
    pub ghost: bool,
}

/// Les trois cellules de snare (A, B, B') et le pas de la snare de la 2e mesure.
pub struct Snare {
    pub skip: bool,
    pub second: i32,
    pub cells: [Vec<Hit>; 3],
}

impl Snare {
    /// `snareTrack(rng, e)`.
    pub fn draw(rng: &mut Rng, e: f64) -> Self {
        let skip = chance(rng, 0.67);
        let second = if skip { 28 } else { 24 };
        let cells = [cell(rng, e, second), cell(rng, e, second), cell(rng, e, second)];
        Self { skip, second, cells }
    }

    /// Les pas forts d'une cellule, qu'aucun kick ne doit toucher.
    pub fn strong_in(&self, cell: usize) -> OrderedSet<i32> {
        self.cells[cell].iter().filter(|h| !h.ghost).map(|h| h.step).collect()
    }

    /// Les notes de snare de la boucle, roulements compris. Drill 4 (`on_eighth`) : le roulement part toujours d'une
    /// croche et aucun petit coup doux ne reste dans son passage (à l'écoute de la drill 3, le roulement parti du
    /// pas 9 ou du pas 5, et le coup doux qui en prenait la place, sonnaient « un peu en retard ou en avance »).
    pub fn notes(&self, rng: &mut Rng, e: f64, on_eighth: bool) -> Vec<Draft> {
        let mut notes = Vec::new();
        for c in 0..CELLS {
            for h in &self.cells[CELL_ORDER[position(c)]] {
                notes.push(Draft::hit(f64::from(c * CELL + h.step), h.v));
            }
        }
        // Roulements : fin de chaque phrase de 4 mesures, selon l'énergie.
        for c in [1, 3] {
            if chance(rng, 0.12 + 0.5 * e) {
                let hits = roll(rng, self.second, on_eighth);
                if on_eighth {
                    let (from, to) = (f64::from(c * CELL) + hits[0].0, f64::from(c * CELL + self.second));
                    notes.retain(|n| n.step < from || n.step >= to);
                }
                for (step, v) in hits {
                    let step = f64::from(c * CELL) + step;
                    if !notes.iter().any(|n| (n.step - step).abs() < 0.01) {
                        notes.push(Draft::hit(step, v));
                    }
                }
            }
        }
        notes
    }
}

fn cell(rng: &mut Rng, e: f64, second: i32) -> Vec<Hit> {
    let first = Hit {
        step: 8,
        v: vel(rng, 100, 110),
        ghost: false,
    };
    let mut hits = vec![
        first,
        Hit {
            step: second,
            v: vel(rng, 100, 110),
            ghost: false,
        },
    ];
    // Snare d'appel sur le dernier quart du temps 4 de la mesure 1 (14), parfois.
    if chance(rng, 0.12 + 0.25 * e) {
        hits.push(Hit {
            step: 14,
            v: vel(rng, 88, 100),
            ghost: false,
        });
    }
    // Petits coups doux juste après la snare, selon l'énergie.
    let ghosts = int(round((0.15 + 1.1 * e) * rng.next_f64() * 2.0));
    for _ in 0..ghosts {
        let base = pick(rng, GHOST) + if chance(rng, 0.5) { 0 } else { 16 };
        if !hits.iter().any(|h| (h.step - base).abs() < 1) {
            hits.push(Hit {
                step: base,
                v: vel(rng, 10, 38),
                ghost: true,
            });
        }
    }
    hits
}

/// Roulement qui mène à la snare de la 2e mesure, en triples croches ou en triolets : (pas dans la cellule, force).
/// Sur trois pas, il partait d'un contretemps de double croche ; `on_eighth` le fait partir de la croche d'avant
/// (quatre pas).
fn roll(rng: &mut Rng, second: i32, on_eighth: bool) -> Vec<(f64, i32)> {
    let k = if chance(rng, 0.55) { 2 } else { 3 };
    let long = if on_eighth { 4 } else { 3 };
    let span = if chance(rng, 0.6) { 2 } else { long };
    let start = f64::from(second - span);
    let total = span * k;
    (0..total)
        .map(|i| {
            let v = int(round(28.0 + (62.0 * f64::from(i)) / f64::from(total)));
            (start + f64::from(i) / f64::from(k), v)
        })
        .collect()
}
