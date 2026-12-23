//! 808 de la drill 2 : part avec le kick, tient la note, et en fin de phrase une rafale de croches qui glisse vers l'aigu.

use tresi_core::collections::OrderedMap;
use tresi_core::convert::int;
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::{BASS_FREE, BASS_INTERVALS, BASS_LAST_CELL, BURST_START, GLIDE_STEPS};
use crate::draft::Draft;
use crate::styles::common::{CELL, CELLS, chance, vel};
use crate::ticks::LOOP_STEPS;

/// Ce qui lance la 808 sur un pas : un kick, une rafale (avec sa hauteur), ou un départ libre.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Start {
    /// La 808 part avec un kick.
    pub(super) kick: bool,
    /// Une note de rafale, avec sa hauteur au-dessus de la phrase (drill 2).
    pub(super) glide: Option<i32>,
}

/// Les notes de 808.
pub fn notes(rng: &mut Rng, e: f64, root: i32, kicks: &[Draft]) -> Vec<Draft> {
    let starts = candidate_starts(rng, e, kicks);
    let kept = keep_starts(&starts);
    let mut notes = pitches(rng, root, &starts, &kept);
    add_glides(&mut notes);
    notes.into_iter().map(|(note, _)| note).collect()
}

pub(super) fn candidate_starts(rng: &mut Rng, e: f64, kicks: &[Draft]) -> OrderedMap<i32, Start> {
    let mut starts = OrderedMap::new();
    for n in kicks.iter().filter(|n| n.step.fract() == 0.0) {
        starts.insert(
            int(n.step),
            Start {
                kick: true,
                glide: None,
            },
        );
    }
    for c in 0..CELLS {
        for &(s, w) in BASS_FREE {
            let at = c * CELL + s;
            if chance(rng, w * (0.5 + 0.6 * e)) && !starts.contains_key(at) {
                starts.insert(at, Start::default());
            }
        }
    }
    let mut bursts: Vec<i32> = [1, 3].into_iter().filter(|_| chance(rng, 0.55 + 0.35 * e)).collect();
    if chance(rng, 0.3 * e) {
        bursts.push(2);
    }
    for c in bursts {
        let from = c * CELL + pick(rng, BURST_START);
        for (i, s) in (from..(c + 1) * CELL).step_by(2).enumerate() {
            let kick = starts.get(s).is_some_and(|x| x.kick);
            starts.insert(
                s,
                Start {
                    kick,
                    glide: Some(GLIDE_STEPS[i.min(GLIDE_STEPS.len() - 1)]),
                },
            );
        }
    }
    starts
}

/// Un départ libre trop près d'un autre (moins de 2 pas) s'efface : la 808 part avec le kick. Le deuxième coup d'un
/// kick doublé (un pas après) ne relance pas la 808.
pub(super) fn keep_starts(starts: &OrderedMap<i32, Start>) -> Vec<i32> {
    let mut all: Vec<i32> = starts.keys().collect();
    all.sort_unstable();
    let info = |s: i32| starts.get(s).copied().unwrap_or_default();
    let near = |s: i32, test: &dyn Fn(Start, i32) -> bool| {
        all.iter().any(|&o| o != s && (o - s).abs() < 2 && test(info(o), o))
    };
    all.iter()
        .copied()
        .filter(|&s| {
            let here = info(s);
            if here.kick {
                !near(s, &|o, at| o.kick && at < s)
            } else {
                here.glide.is_some() || !near(s, &|_, _| true)
            }
        })
        .collect()
}

/// Hauteur et longueur de chaque note ; le booléen dit si la note fait partie d'une rafale.
fn pitches(rng: &mut Rng, root: i32, starts: &OrderedMap<i32, Start>, kept: &[i32]) -> Vec<(Draft, bool)> {
    let mut pitch = root;
    let mut out = Vec::new();
    for (i, &s) in kept.iter().enumerate() {
        let next = kept.get(i + 1).map_or(LOOP_STEPS, |&n| f64::from(n));
        let glide = starts.get(s).and_then(|x| x.glide);
        if s % CELL == 0 {
            let last_cell = s / CELL == 3 && chance(rng, 0.4);
            pitch = root + if last_cell { pick(rng, BASS_LAST_CELL) } else { 0 };
        } else if glide.is_none() && chance(rng, 0.3) {
            pitch = root + pick(rng, BASS_INTERVALS);
        }
        // Rafale : chaque croche a sa propre hauteur (l'octave, puis on redescend par degrés).
        let midi = glide.map_or(pitch, |g| pitch + g);
        let len = (next - f64::from(s)).min(16.0);
        out.push((
            Draft::held(f64::from(s), len, midi, vel(rng, 100, 112)),
            glide.is_some(),
        ));
    }
    out
}

/// Une note de rafale, et celle qui la suit, glissent depuis la hauteur d'avant.
fn add_glides(notes: &mut [(Draft, bool)]) {
    for i in 1..notes.len() {
        let (prev, prev_slide) = notes[i - 1];
        let (n, slide) = notes[i];
        if (slide || prev_slide) && prev.midi != n.midi && (prev.midi - n.midi).abs() <= 12 {
            notes[i].0.glide_from = Some(prev.midi);
        }
    }
}
