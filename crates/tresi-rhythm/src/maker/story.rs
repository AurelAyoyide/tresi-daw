//! L'histoire sur 8 mesures : la boucle pose A, répond avec B et C, reprend en retouchant, et finit sa phrase.

use tresi_core::convert::narrow;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::maker::form::{Echo, Ending, Form, Touch};
use crate::maker::pattern::{CELL, Hit, Pattern, STEP, distance, on};
#[cfg(doc)]
use crate::maker::sheet::Colour;
use crate::maker::sheet::Sheet;
use crate::maker::{hats, low, rest};
use crate::note::TrackKey::{self, Kick};
use crate::styles::common::{chance, index};

/// Combien de fois on retire une réponse, une retouche ou une fin qui ne change rien.
const TRIES: u32 = 24;

/// L'idée de la boucle, décidée avant la première note : tout le reste la suit.
#[derive(Clone, Debug)]
pub struct Idea {
    /// La forme.
    pub form: Form,
    /// La famille de grosses caisses de A.
    pub family: usize,
    /// La manière de la charleston.
    pub manner: usize,
    /// La manière de chaque percussion de la fiche ([`Colour::Groove`]) ; rien si la boucle n'en joue pas.
    pub grooves: Vec<Option<usize>>,
    /// L'énergie, de 0 à 1.
    pub energy: f64,
}

/// Tire l'idée.
pub fn idea(rng: &mut Rng, sheet: &Sheet, energy: f64) -> Idea {
    let forms = sheet.forms.value;
    let weights: Vec<f64> = forms.iter().map(|f| f.1).collect();
    Idea {
        form: forms[pick_index(rng, &weights).unwrap_or_default()].0,
        family: low::family(rng, sheet),
        manner: hats::manner(rng, sheet, energy),
        grooves: rest::grooves(rng, sheet),
        energy,
    }
}

/// La section A : kick et basse, contretemps, appels, charleston, couleurs, dans cet ordre.
fn pose(rng: &mut Rng, sheet: &Sheet, idea: &Idea) -> Pattern {
    let mut cell = Pattern::default();
    low::write(rng, sheet, idea.family, idea.energy, &mut cell);
    rest::backbeat(rng, sheet, &mut cell);
    rest::calls(rng, sheet, &mut cell);
    hats::write(rng, sheet, idea.manner, idea.energy, &mut cell);
    rest::motifs(rng, sheet, &mut cell);
    rest::percussion(rng, sheet, idea, &mut cell);
    cell
}

/// Une section, et la famille de grosses caisses qu'elle joue.
type Section = (Pattern, usize);

/// Une section qui répond à A et qui diffère de toutes celles déjà écrites.
fn reply(rng: &mut Rng, sheet: &Sheet, idea: &Idea, written: &[Section]) -> Section {
    let plan = &sheet.answer.value;
    let (mut cell, mut family) = written[0].clone();
    for _ in 0..TRIES {
        cell.clone_from(&written[0].0);
        family = low::answer(rng, sheet, idea.family, idea.energy, &mut cell);
        let beat = &sheet.backbeat.value;
        let clash = |c: &Pattern, k: TrackKey| !beat.over_kick && c.hits(k).iter().any(|h| c.plays(Kick, h.at));
        if chance(rng, f64::from(plan.calls) / 100.0) || beat.calls_on.is_some_and(|k| clash(&cell, k)) {
            if beat.ways.len() > 1 {
                rest::backbeat(rng, sheet, &mut cell);
            }
            rest::calls(rng, sheet, &mut cell);
        }
        if chance(rng, f64::from(plan.hats) / 100.0) {
            hats::write(rng, sheet, idea.manner, idea.energy, &mut cell);
            rest::choke(sheet, &mut cell);
        }
        if chance(rng, f64::from(plan.motif) / 100.0) {
            rest::motifs(rng, sheet, &mut cell);
            // L'ouverte change de places : la fermée qu'elle faisait taire revient.
            if rest::opens(sheet) {
                hats::write(rng, sheet, idea.manner, idea.energy, &mut cell);
            }
            rest::percussion(rng, sheet, idea, &mut cell);
        }
        if written.iter().all(|w| distance(&w.0, &cell, 0..CELL) > 0) {
            break;
        }
    }
    (cell, family)
}

/// Les quatre cellules de la boucle.
pub fn tell(rng: &mut Rng, sheet: &Sheet, idea: &Idea) -> [Pattern; 4] {
    let mut sections = vec![(pose(rng, sheet, idea), idea.family)];
    for _ in 0..2 {
        let next = reply(rng, sheet, idea, &sections);
        sections.push(next);
    }
    let mut touched: Vec<Pattern> = Vec::new();
    idea.form.places.map(|place| {
        let (cell, family) = &sections[place.section];
        match place.echo {
            Echo::Same => cell.clone(),
            Echo::Ending => end(rng, sheet, cell),
            Echo::Touched => {
                let mut out = touch(rng, sheet, *family, cell);
                for _ in 0..TRIES {
                    if touched.iter().all(|t| distance(t, &out, 0..CELL) > 0) {
                        break;
                    }
                    out = touch(rng, sheet, *family, cell);
                }
                touched.push(out.clone());
                out
            }
        }
    })
}

/// Une section qui revient : une retouche, qui change toujours quelque chose.
fn touch(rng: &mut Rng, sheet: &Sheet, family: usize, cell: &Pattern) -> Pattern {
    let touches = sheet.touches.value;
    let weights: Vec<f64> = touches.iter().map(|t| t.1).collect();
    let mut out = cell.clone();
    for _ in 0..TRIES {
        match touches[pick_index(rng, &weights).unwrap_or_default()].0 {
            Touch::Less(key) => less(rng, sheet, key, &mut out),
            Touch::Low => more_low(rng, sheet, family, &mut out),
            Touch::Call => rest::calls(rng, sheet, &mut out),
        }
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
fn end(rng: &mut Rng, sheet: &Sheet, cell: &Pattern) -> Pattern {
    let endings = sheet.endings.value;
    let weights: Vec<f64> = endings.iter().map(|t| t.1).collect();
    let mut out = cell.clone();
    for _ in 0..TRIES {
        match endings[pick_index(rng, &weights).unwrap_or_default()].0 {
            Ending::Fill(key, ticks) => fill(sheet, key, ticks, &mut out),
            Ending::LowRun(steps) => low_run(rng, sheet, steps, &mut out),
            Ending::Kick(steps) => turn_kick(rng, sheet, steps, &mut out),
            Ending::Mute(keys, from) => {
                for &key in keys {
                    out.keep(key, |h| h.at < sheet.bar() + from * STEP);
                }
            }
        }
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
