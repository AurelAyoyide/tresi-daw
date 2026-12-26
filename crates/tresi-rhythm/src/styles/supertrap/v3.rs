//! Super trap 3 (`docs/rythmes/SUPER-TRAP.md`) : la super trap 2 avec deux ou trois roulements de charleston par
//! boucle, répartis sur les 8 mesures. À l'écoute du moteur 2 (un roulement possible par mesure, jusqu'à 8 par
//! boucle) : « hihat trop, au pire on aura 2,5 roll bien spread sur les 8 mesures ». Les autres pistes sont celles
//! de la super trap 2.

use tresi_core::convert::small;
use tresi_core::rng::Rng;
use tresi_core::time::ONE_SHOT_NOTE;

use super::hat::roll;
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, chance, index};

/// Où part un roulement dans sa mesure : sur la croche avant le clap du 3 (il retombe sur le clap), avant le temps
/// suivant de la mesure, ou en fin de mesure (il retombe sur le premier temps de la mesure d'après).
const STARTS: [i32; 6] = [6, 14, 14, 10, 2, 6];
/// L'écart des coups d'un roulement, en pas : triples croches, triolets de triples croches ou de doubles croches.
const EVERY: [f64; 4] = [0.5, 0.5, 1.0 / 3.0, 2.0 / 3.0];

/// Les cellules de deux mesures qui reçoivent un roulement : deux cellules sur quatre, un écart de deux mesures, ou
/// trois sur quatre (plus souvent avec l'Énergie).
fn cells(rng: &mut Rng, e: f64) -> Vec<i32> {
    if chance(rng, 0.3 + 0.4 * e) {
        let skip = small(index(rng, 4));
        (0..4).filter(|&c| c != skip).collect()
    } else {
        let first = small(index(rng, 2));
        vec![first, first + 2]
    }
}

/// Les charlestons de la boucle avec leurs roulements refaits : les roulements du moteur 2 sont retirés, puis deux
/// ou trois roulements d'une croche sont posés, un par cellule choisie, le plus souvent dans sa seconde mesure. Le
/// roulement prend la hauteur du coup qu'il remplace et glisse d'un demi-ton par coup ; il retombe toujours sur une
/// croche jouée.
pub fn spread_rolls(rng: &mut Rng, e: f64, notes: &mut Vec<Draft>) {
    notes.retain(|n| n.step.fract() == 0.0);
    for c in cells(rng, e) {
        let bar = 2 * c + i32::from(chance(rng, 0.7));
        let start = f64::from(bar * 16 + STARTS[index(rng, STARTS.len())]);
        let every = EVERY[index(rng, EVERY.len())];
        let at = |n: &Draft, s: f64| (n.step - s).abs() < 1e-9;
        let midi = notes.iter().find(|n| at(n, start)).map_or(ONE_SHOT_NOTE, |n| n.midi);
        notes.retain(|n| n.step < start || n.step >= start + 2.0);
        let slide = [0, 1, -1][index(rng, 3)];
        let mut hits = roll(rng, start, 2.0, every);
        for (k, h) in (0..).zip(hits.iter_mut()) {
            h.midi = (midi + slide * k).clamp(ONE_SHOT_NOTE - 12, ONE_SHOT_NOTE + 12);
        }
        let land = start + 2.0;
        if land < f64::from(4 * CELL) && !notes.iter().any(|n| at(n, land)) {
            hits.push(Draft {
                midi,
                ..Draft::hit(land, 104)
            });
        }
        notes.extend(hits);
    }
    sort_by_step(notes);
}
