//! L'histoire sur 8 mesures : la boucle pose A, répond avec B et C, reprend en retouchant, et finit sa phrase.

use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::maker::form::{Echo, Form};
use crate::maker::pattern::{CELL, Pattern, distance};
#[cfg(doc)]
use crate::maker::sheet::Colour;
use crate::maker::sheet::Sheet;
use crate::maker::turns::{TRIES, end, touch};
use crate::maker::{hats, low, rest};
use crate::note::TrackKey::{self, Hat, Kick};
use crate::styles::common::chance;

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
    rest::bind(sheet, &mut cell);
    cell
}

/// Une section, et la famille de grosses caisses qu'elle joue.
type Section = (Pattern, usize);

/// Les couleurs d'une section qui répond : elles changent parfois, et le relais du contretemps le suit toujours.
fn recolour(rng: &mut Rng, sheet: &Sheet, idea: &mut Idea, cell: &mut Pattern) {
    let moves = chance(rng, f64::from(sheet.answer.value.motif) / 100.0);
    if moves {
        rest::move_on(rng, sheet, idea);
        rest::motifs(rng, sheet, cell);
        // L'ouverte change de places : la fermée qu'elle faisait taire revient.
        if rest::opens(sheet) {
            hats::write(rng, sheet, idea.manner, idea.energy, cell);
        }
        rest::percussion(rng, sheet, idea, cell);
    } else {
        rest::relay(rng, sheet, idea, cell);
    }
}

/// Une section qui répond à A et qui diffère de toutes celles déjà écrites.
fn reply(rng: &mut Rng, sheet: &Sheet, idea: &Idea, written: &[Section]) -> Section {
    let plan = &sheet.answer.value;
    let (mut cell, mut family) = written[0].clone();
    for _ in 0..TRIES {
        cell.clone_from(&written[0].0);
        family = low::answer(rng, sheet, idea.family, idea.energy, &mut cell);
        let mut idea = idea.clone();
        let beat = &sheet.backbeat.value;
        let clash = |c: &Pattern, k: TrackKey| !beat.over_kick && c.hits(k).iter().any(|h| c.plays(Kick, h.at));
        if chance(rng, f64::from(plan.calls) / 100.0) || beat.calls_on.is_some_and(|k| clash(&cell, k)) {
            if beat.ways.len() > 1 {
                rest::backbeat(rng, sheet, &mut cell);
            }
            rest::calls(rng, sheet, &mut cell);
        }
        if chance(rng, f64::from(plan.hats) / 100.0) {
            if plan.moving.contains(&Hat) {
                idea.manner = hats::manner(rng, sheet, idea.energy);
            }
            hats::write(rng, sheet, idea.manner, idea.energy, &mut cell);
            rest::choke(sheet, &mut cell);
        }
        recolour(rng, sheet, &mut idea, &mut cell);
        rest::bind(sheet, &mut cell);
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
