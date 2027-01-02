//! La charleston : une manière pour la boucle, ses doubles croches et ses roulements. Les vrais morceaux ne lient pas la
//! charleston au kick (`docs/mesures/FORMES-ET-LIENS.md`) : elle ne lit donc que le contretemps et ses propres roulements.

use tresi_core::convert::narrow;
use tresi_core::rng::Rng;
use tresi_core::weights::{pick, pick_index};

use crate::maker::low::draw;
use crate::maker::pattern::{Hit, Pattern, STEP, on};
use crate::maker::sheet::Sheet;
use crate::note::TrackKey::Hat;
use crate::styles::common::{chance, vel};

/// La manière de la boucle.
pub fn manner(rng: &mut Rng, sheet: &Sheet, e: f64) -> usize {
    let weights: Vec<f64> = sheet
        .hats
        .value
        .iter()
        .map(|m| m.weight.0 + (m.weight.1 - m.weight.0) * e)
        .collect();
    pick_index(rng, &weights).unwrap_or_default()
}

/// Écrit la charleston d'une cellule : la grille, puis au plus un roulement.
pub fn write(rng: &mut Rng, sheet: &Sheet, manner: usize, e: f64, cell: &mut Pattern) {
    let Some(manner) = sheet.hats.value.get(manner) else {
        return;
    };
    let mut hits: Vec<Hit> = draw(rng, sheet, &manner.steps, e).into_iter().map(on).collect();
    if chance(rng, manner.roll) {
        roll(rng, sheet, &mut hits);
    }
    cell.set(Hat, hits);
}

/// Un roulement : il part d'une croche, finit sur une croche et remplace les coups qu'il couvre.
fn roll(rng: &mut Rng, sheet: &Sheet, hits: &mut Vec<Hit>) {
    let rolls = &sheet.rolls.value;
    let weights: Vec<f64> = rolls.kinds.iter().map(|k| k.2).collect();
    let Some(kind) = pick_index(rng, &weights) else { return };
    let (every, span, _) = rolls.kinds[kind];
    let bar = if chance(rng, 0.5) { 0 } else { sheet.bar() };
    let start = bar + narrow::<u32, _>(pick(rng, rolls.starts)) * STEP;
    let end = (start + span * STEP).min(2 * sheet.bar());
    hits.retain(|h| h.at < start || h.at >= end);
    let down = chance(rng, 0.25);
    let many = (end - start) / every;
    for i in 0..many {
        // Plat le plus souvent, sinon il descend : les pentes mesurées pour la trap 3.
        let force = if down {
            96 - narrow::<i32, _>(40 * i / many)
        } else {
            vel(rng, 72, 86)
        };
        hits.push(Hit {
            at: start + i * every,
            force: Some(narrow(force)),
            degree: 0,
        });
    }
}
