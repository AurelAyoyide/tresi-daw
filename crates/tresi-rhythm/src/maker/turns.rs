//! Les retouches d'une section qui revient et la fin de la phrase.

use tresi_core::convert::narrow;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::maker::form::{Ending, Touch};
use crate::maker::pattern::{CELL, Hit, Pattern, STEP, distance, on};
use crate::maker::sheet::Sheet;
use crate::maker::{low, rest};
use crate::note::TrackKey::{self, Kick};
use crate::styles::common::index;

/// Combien de fois on retire une réponse, une retouche ou une fin qui ne change rien.
pub const TRIES: u32 = 24;

/// Une section qui revient : une retouche, qui change toujours quelque chose.
pub fn touch(rng: &mut Rng, sheet: &Sheet, family: usize, cell: &Pattern) -> Pattern {
    let touches = sheet.touches.value;
    let weights: Vec<f64> = touches.iter().map(|t| t.1).collect();
    let mut out = cell.clone();
    for _ in 0..TRIES {
        match touches[pick_index(rng, &weights).unwrap_or_default()].0 {
            Touch::Less(key) => less(rng, sheet, key, &mut out),
            Touch::Low => more_low(rng, sheet, family, &mut out),
            Touch::Call => rest::calls(rng, sheet, &mut out),
        }
        rest::bind(sheet, &mut out);
        if distance(cell, &out, 0..CELL) > 0 {
            break;
        }
    }
    out
}

/// Retire un coup hors des temps, jamais dans un roulement.
fn less(rng: &mut Rng, sheet: &Sheet, key: TrackKey, cell: &mut Pattern) {
    let weak: Vec<u32> = cell
        .hits(key)
        .iter()
        .filter(|h| h.force.is_none() && h.at % sheet.beat() != 0)
        .map(|h| h.at)
        .collect();
    if !weak.is_empty() {
        let gone = weak[index(rng, weak.len())];
        cell.keep(key, |h| h.at != gone);
    }
}

/// Une note de basse de plus, à une place permise et libre.
fn more_low(rng: &mut Rng, sheet: &Sheet, family: usize, cell: &mut Pattern) {
    let line = sheet.skeleton.value.families[family].line;
    let alone = sheet.low.value.lines.get(line).map_or([0; 32], |l| l.alone);
    let weights: Vec<f64> = (0_u32..)
        .zip(&alone)
        .map(|(s, &p)| {
            let free = cell.free(sheet.low_key(), s * STEP) && !near_kick(sheet, cell, s * STEP);
            if free { f64::from(p) } else { 0.0 }
        })
        .collect();
    if let Some(s) = pick_index(rng, &weights) {
        let note = low::note(rng, sheet, narrow::<u32, _>(s) * STEP);
        cell.add(sheet.low_key(), note);
    }
}

/// Vrai si un kick joue à moins de deux pas de ce tick, et que la basse doit s'en écarter.
fn near_kick(sheet: &Sheet, cell: &Pattern, at: u32) -> bool {
    !sheet.low.value.near && !cell.free(Kick, at)
}

/// La fin de la phrase : elle change toujours la seconde mesure, et elle seule.
pub fn end(rng: &mut Rng, sheet: &Sheet, cell: &Pattern) -> Pattern {
    let endings = sheet.endings.value;
    let weights: Vec<f64> = endings.iter().map(|t| t.1).collect();
    let mut out = cell.clone();
    for _ in 0..TRIES {
        match endings[pick_index(rng, &weights).unwrap_or_default()].0 {
            Ending::Fill(key, ticks) => fill(sheet, key, ticks, &mut out),
            Ending::Lead(key, span, every) => lead(sheet, key, span * STEP, every, &mut out),
            Ending::LowRun(steps) => low_run(rng, sheet, steps, &mut out),
            Ending::Kick(steps) => turn_kick(rng, sheet, steps, &mut out),
            Ending::Mute(keys, from) => {
                for &key in keys {
                    out.keep(key, |h| h.at < sheet.bar() + from * STEP);
                }
            }
        }
        rest::bind(sheet, &mut out);
        if distance(cell, &out, 0..CELL) > 0 {
            break;
        }
    }
    out
}

/// Un remplissage qui monte ; il remplace ce que la piste jouait dans le dernier temps.
fn fill(sheet: &Sheet, key: TrackKey, ticks: &[u32], cell: &mut Pattern) {
    let last = 2 * sheet.bar() - sheet.beat();
    let many: u32 = narrow(ticks.len());
    cell.keep(key, |h| h.at < last);
    for (i, &t) in (1_u32..).zip(ticks) {
        cell.add(
            key,
            Hit {
                at: last + t,
                force: Some(narrow(62 + 46 * i / many)),
                degree: 0,
            },
        );
    }
}

/// Un roulement qui mène au dernier coup de la piste posé sur un temps, et prend la place des coups qu'il couvre.
fn lead(sheet: &Sheet, key: TrackKey, span: u32, every: u32, cell: &mut Pattern) {
    let goal = |h: &&Hit| h.at.is_multiple_of(sheet.beat()) && h.at >= sheet.bar() + span;
    let Some(to) = cell.hits(key).iter().filter(goal).map(|h| h.at).max() else {
        return;
    };
    cell.keep(key, |h| !(to - span..to).contains(&h.at));
    for i in 0..span / every {
        let force = Some(narrow(28 + 62 * i * every / span));
        let at = to - span + i * every;
        cell.add(key, Hit { at, force, degree: 0 });
    }
}

/// Une ou deux notes de basse en plus dans la dernière mesure.
fn low_run(rng: &mut Rng, sheet: &Sheet, steps: &[u8], cell: &mut Pattern) {
    for &s in steps {
        let at = sheet.bar() + u32::from(s) * STEP;
        if cell.free(sheet.low_key(), at) && !near_kick(sheet, cell, at) {
            let note = low::note(rng, sheet, at);
            cell.add(sheet.low_key(), note);
        }
    }
}

/// Un kick de la dernière mesure part ou arrive, avec sa basse.
fn turn_kick(rng: &mut Rng, sheet: &Sheet, steps: &[u8], cell: &mut Pattern) {
    let at = sheet.bar() + u32::from(steps[index(rng, steps.len())]) * STEP;
    if cell.hits(Kick).is_empty() {
        return;
    }
    let beat = &sheet.backbeat.value;
    let taken = |c: &Pattern| c.plays(beat.key, at) || beat.calls_on.is_some_and(|k| c.plays(k, at));
    if cell.plays(Kick, at) {
        cell.keep(Kick, |h| h.at != at);
        cell.keep(sheet.low_key(), |h| h.at != at);
    } else if cell.free(Kick, at) && (beat.over_kick || !taken(cell)) {
        cell.add(Kick, on(at / STEP));
        let low = &sheet.low.value;
        let room = if low.near { STEP } else { 2 * STEP };
        cell.keep(sheet.low_key(), |h| h.at.abs_diff(at) >= room);
        if !low.lines.is_empty() {
            let note = low::note(rng, sheet, at);
            cell.add(sheet.low_key(), note);
        }
    }
}
