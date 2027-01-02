//! Ce qui interdit les couleurs et l'histoire d'une fiche.

use tresi_core::convert::narrow;

use super::need;
use crate::maker::form::{Echo, Ending, Touch};
use crate::maker::pattern::STEP;
use crate::maker::sheet::{Colour, Sheet};
use crate::note::TrackKey::{self, Kick};

/// Les couleurs ont une piste, et jamais la place du contretemps pour une ouverte.
pub fn colours(sheet: &Sheet) -> Vec<String> {
    let mut out = Vec::new();
    for colour in sheet.colours.value {
        let (key, fits) = match colour {
            Colour::Motif { key, ways } => (
                key,
                !ways.is_empty()
                    && ways
                        .iter()
                        .all(|w| w.1.iter().all(|s| u32::from(*s) * STEP < 2 * sheet.bar())),
            ),
            Colour::Groove { key, ways, .. } => (key, !ways.is_empty()),
            Colour::Spot {
                key, places, figures, ..
            } => {
                let bars = figures.iter().all(|f| !f.1.is_empty() && f.1.iter().all(|b| *b < 8));
                let inside = places.iter().all(|p| (0..narrow(sheet.bar() / STEP)).contains(&p.0));
                (key, bars && inside && !figures.is_empty() && !places.is_empty())
            }
        };
        need(&mut out, fits, format!("{} : places impossibles", key.id()));
        need(
            &mut out,
            sheet.tracks.contains(key),
            format!("{} : couleur sans piste", key.id()),
        );
    }
    out
}

/// Les formes commencent par A, une au moins se tire, et l'histoire ne touche que des pistes du style.
pub fn story(sheet: &Sheet) -> Vec<String> {
    let mut out = Vec::new();
    let forms = sheet.forms.value;
    need(&mut out, forms.iter().any(|f| f.1 > 0.0), "aucune forme à tirer");
    let begins = |f: &crate::maker::form::Form| f.places[0].section == 0 && f.places[0].echo == Echo::Same;
    let sections = |f: &crate::maker::form::Form| f.places.iter().all(|p| p.section < 3);
    need(
        &mut out,
        forms.iter().all(|f| begins(&f.0) && sections(&f.0)),
        "une forme ne part pas de A",
    );
    let (touches, endings) = (sheet.touches.value, sheet.endings.value);
    need(&mut out, !touches.is_empty(), "aucune retouche");
    need(&mut out, !endings.is_empty(), "aucune fin de phrase");
    for key in foreign(sheet) {
        out.push(format!("{} : l'histoire joue une piste absente", key.id()));
    }
    need(&mut out, inside(sheet), "une fin de phrase sort de la mesure");
    let (low, high) = sheet.energy.value;
    need(&mut out, 0.0 < low && low <= high, "énergie impossible");
    need(
        &mut out,
        (0.0..=1.0).contains(&sheet.variety.value),
        "variété impossible",
    );
    out
}

/// Les pistes que l'histoire joue, et qui ne sont pas de la fiche.
fn foreign(sheet: &Sheet) -> Vec<TrackKey> {
    let retouched = sheet.touches.value.iter().map(|t| match t.0 {
        Touch::Less(key) => key,
        Touch::Low => sheet.low_key(),
        Touch::Call => sheet.backbeat.value.calls_on.unwrap_or(Kick),
    });
    let ended = sheet.endings.value.iter().flat_map(|e| match e.0 {
        Ending::Fill(key, _) | Ending::Lead(key, ..) => vec![key],
        Ending::LowRun(_) => vec![sheet.low_key()],
        Ending::Kick(_) => vec![Kick],
        Ending::Mute(keys, _) => keys.to_vec(),
    });
    let moving = sheet.answer.value.moving.iter().copied();
    let all = retouched.chain(ended).chain(moving);
    all.filter(|k| !sheet.tracks.contains(k)).collect()
}

/// Vrai si chaque fin de phrase joue quelque chose et reste dans la dernière mesure.
fn inside(sheet: &Sheet) -> bool {
    let (bar, beat) = (sheet.bar(), sheet.beat());
    sheet.endings.value.iter().all(|e| match e.0 {
        Ending::Fill(_, ticks) => !ticks.is_empty() && ticks.iter().all(|t| *t < beat),
        Ending::Lead(_, span, every) => {
            every >= STEP / 2 && matches!(span, 2 | 4) && (span * STEP).is_multiple_of(every)
        }
        Ending::LowRun(steps) | Ending::Kick(steps) => {
            !steps.is_empty() && steps.iter().all(|s| u32::from(*s) * STEP < bar)
        }
        Ending::Mute(_, from) => from * STEP < bar,
    })
}
