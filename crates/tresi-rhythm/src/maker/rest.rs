//! Le contretemps, ses coups d'appel et les sons de couleur : ils lisent ce qui est déjà posé et prennent les trous.

use tresi_core::convert::narrow;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::maker::pattern::{CELL, Hit, Pattern, STEP, on};
use crate::maker::sheet::{Colour, Sheet};
use crate::note::TrackKey::{self, Hat, Kick, OpenHat};
use crate::styles::common::chance;

/// Le contretemps des deux mesures.
pub fn backbeat(sheet: &Sheet, cell: &mut Pattern) {
    let beat = &sheet.backbeat.value;
    cell.set(beat.key, vec![on(beat.step), on(16 + beat.step)]);
}

/// Les coups d'appel : un groupe mesuré, parmi ceux qui ne tombent sur aucun kick.
pub fn calls(rng: &mut Rng, sheet: &Sheet, cell: &mut Pattern) {
    let beat = &sheet.backbeat.value;
    let Some(key) = beat.calls_on else { return };
    let weights: Vec<f64> = beat
        .calls
        .iter()
        .map(|(w, steps)| {
            let clash = steps.iter().any(|&s| cell.plays(Kick, u32::from(s) * STEP));
            if clash { 0.0 } else { *w }
        })
        .collect();
    let steps = pick_index(rng, &weights).map_or(&[][..], |i| beat.calls[i].1);
    cell.set(key, steps.iter().map(|&s| on(s.into())).collect());
}

/// Les phrases de couleur d'une cellule (une cloche).
pub fn motifs(rng: &mut Rng, sheet: &Sheet, cell: &mut Pattern) {
    for colour in sheet.colours.value {
        if let Colour::Motif { key, ways } = colour {
            let weights: Vec<f64> = ways.iter().map(|w| w.0).collect();
            let steps = pick_index(rng, &weights).map_or(&[][..], |i| ways[i].1);
            cell.set(*key, steps.iter().map(|&s| on(s.into())).collect());
        }
    }
}

/// Les coups rares de la boucle : une place unique, là où les pistes à éviter se taisent dans toutes ses mesures.
pub fn spots(rng: &mut Rng, sheet: &Sheet, cells: &mut [Pattern; 4]) {
    for colour in sheet.colours.value {
        let Colour::Spot {
            key,
            presence,
            places,
            figures,
            avoid,
        } = colour
        else {
            continue;
        };
        if !chance(rng, f64::from(*presence) / 100.0) {
            continue;
        }
        let figure = pick_index(rng, &figures.iter().map(|f| f.0).collect::<Vec<_>>()).unwrap_or_default();
        let bars = figures[figure].1;
        let ticks = |step: i32| {
            bars.iter()
                .map(move |&b| (u32::from(b) * 16 + narrow::<u32, _>(step)) * STEP)
        };
        let weights: Vec<f64> = places
            .iter()
            .map(|&(step, w)| {
                if ticks(step).all(|t| is_hole(cells, avoid, t)) {
                    w
                } else {
                    0.0
                }
            })
            .collect();
        let Some(place) = pick_index(rng, &weights) else {
            continue;
        };
        for t in ticks(places[place].0) {
            put(cells, *key, t);
        }
    }
}

/// Vrai si aucune de ces pistes ne joue à ce tick de la boucle, ni ne roule dans la croche qui suit.
fn is_hole(cells: &[Pattern; 4], avoid: &[TrackKey], tick: u32) -> bool {
    let cell = &cells[narrow::<usize, _>(tick / CELL)];
    let at = tick % CELL;
    let rolls = |h: &Hit| h.force.is_some() && (at..at + 2 * STEP).contains(&h.at);
    avoid.iter().all(|&k| !cell.plays(k, at)) && !cell.hits(Hat).iter().any(rolls)
}

/// Pose un coup ; une ouverte fait taire la fermée.
fn put(cells: &mut [Pattern; 4], key: TrackKey, tick: u32) {
    let cell = &mut cells[narrow::<usize, _>(tick / CELL)];
    let at = tick % CELL;
    if key == OpenHat {
        cell.keep(Hat, |h| h.at != at);
    }
    cell.add(key, on(at / STEP));
}
