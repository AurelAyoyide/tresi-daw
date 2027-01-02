//! Ce qui interdit une fiche : son sans source, preuve vide, dimension impossible. Une fiche fautive n'entre pas
//! (`tests/maker_barrieres.rs`).

use tresi_core::convert::narrow;

use crate::maker::dimension::Dimension;
use crate::maker::form::{Echo, Ending, Touch};
use crate::maker::pattern::{CELL, STEP};
use crate::maker::sheet::{Chances, Colour, Proof, Sheet};
use crate::note::TrackKey::{self, Hat, Kick};

/// Les fautes d'une fiche, en clair ; aucune si elle peut entrer.
#[must_use]
pub fn faults(sheet: &Sheet) -> Vec<String> {
    let mut out = proofs(sheet);
    out.extend(grid(sheet));
    out.extend(sounds(sheet));
    out.extend(drums(sheet));
    out.extend(bass(sheet));
    out.extend(hats(sheet));
    out.extend(colours(sheet));
    out.extend(story(sheet));
    out
}

/// Ajoute `why` si la condition est fausse.
fn need(out: &mut Vec<String>, holds: bool, why: impl Into<String>) {
    if !holds {
        out.push(why.into());
    }
}

/// Chaque dimension dit d'où elle vient, ou pourquoi on ne sait pas.
fn proofs(sheet: &Sheet) -> Vec<String> {
    let empty = |p: Proof| match p {
        Proof::Measured { source, songs } => source.trim().is_empty() || songs == 0,
        Proof::Read(x) | Proof::Heard(x) | Proof::Unverified(x) => x.trim().is_empty(),
    };
    let unproved = Dimension::ALL.into_iter().filter(|d| empty(sheet.proof(*d)));
    unproved.map(|d| format!("{} : preuve vide", d.label())).collect()
}

/// Chaque piste a un son prouvé, des forces et une densité ; aucun son n'est en trop.
fn sounds(sheet: &Sheet) -> Vec<String> {
    let mut out = Vec::new();
    for &key in sheet.tracks {
        let id = key.id();
        let sound = sheet.sounds.iter().find(|s| s.key == key);
        let proved = sound.is_some_and(|s| !matches!(s.proof, Proof::Unverified(_)));
        need(&mut out, proved, format!("{id} : instrument sans source"));
        let forces = sheet.forces.value.iter().find(|f| f.key == key);
        let ranged = forces.is_some_and(|f| f.levels.iter().all(|l| 1 <= l.0 && l.0 < l.1 && l.1 <= 127));
        need(&mut out, ranged, format!("{id} : vélocités absentes ou impossibles"));
        let band = sheet.density.value.iter().find(|b| b.key == key);
        let dense = band.is_some_and(|b| b.hits.0 <= b.hits.1);
        need(&mut out, dense, format!("{id} : densité absente"));
    }
    for s in sheet.sounds.iter().filter(|s| !sheet.tracks.contains(&s.key)) {
        out.push(format!("{} : son sans piste", s.key.id()));
    }
    let tempo = sheet.tempo.value;
    need(
        &mut out,
        tempo.min <= tempo.default && tempo.default <= tempo.max,
        "tempo impossible",
    );
    need(
        &mut out,
        (50..=75).contains(&sheet.swing.value),
        "swing hors de 50 à 75",
    );
    out
}

/// La mesure tient dans une cellule de deux mesures à 4/4, et aucune table ne joue après sa fin.
fn grid(sheet: &Sheet) -> Vec<String> {
    let (mut out, cell) = (Vec::new(), 2 * sheet.bar());
    need(&mut out, cell <= CELL, "mesure plus longue que 4/4");
    let drums = sheet.skeleton.value.families.iter().map(|f| &f.kick);
    let low = sheet.low.value.lines.iter().flat_map(|l| [&l.with, &l.alone]);
    let tables = drums.chain(low).chain(sheet.hats.value.iter().map(|m| &m.steps));
    let grooves = sheet.colours.value.iter().filter_map(|c| match c {
        Colour::Groove { ways, .. } => Some(ways.iter().map(|w| &w.1)),
        _ => None,
    });
    let tables = tables.chain(grooves.flatten());
    let late = |t: &Chances| (0_u32..).zip(t).any(|(s, &p)| s * STEP >= cell && p > 0);
    need(
        &mut out,
        !tables.into_iter().any(late),
        "une table joue après la fin de la cellule",
    );
    out
}

/// La grosse caisse laisse le contretemps et part sur le 1, sauf si la fiche dit autre chose ; la basse et les appels ont
/// des places possibles.
fn drums(sheet: &Sheet) -> Vec<String> {
    let mut out = Vec::new();
    let (skeleton, beat) = (&sheet.skeleton.value, &sheet.backbeat.value);
    need(&mut out, !skeleton.families.is_empty(), "aucune grosse caisse");
    let inside = |s: &u8| u32::from(*s) * STEP < 2 * sheet.bar();
    let places: Vec<u8> = beat.ways.iter().flat_map(|w| w.1).copied().collect();
    need(&mut out, !places.is_empty(), "aucun contretemps");
    need(&mut out, places.iter().all(inside), "contretemps hors de la cellule");
    for f in skeleton.families.iter().filter(|f| !f.silent()) {
        let starts = !skeleton.downbeat || f.kick[0] == 100;
        need(&mut out, starts, "une grosse caisse ne part pas sur le 1");
        let clear = |s: &u8| f.kick.get(usize::from(*s)).is_none_or(|p| *p == 0);
        let clear = beat.over_kick || places.iter().all(clear);
        need(&mut out, clear, "une grosse caisse couvre le contretemps");
    }
    need(
        &mut out,
        skeleton.count.0 <= skeleton.count.1,
        "nombre de kicks impossible",
    );
    let calls = beat.calls.iter().flat_map(|c| c.1).all(inside);
    need(&mut out, calls, "un appel tombe hors de la cellule");
    let called = beat.calls_on.is_none_or(|k| sheet.tracks.contains(&k));
    need(
        &mut out,
        called && sheet.tracks.contains(&beat.key),
        "contretemps sans piste",
    );
    out
}

/// Une piste grave au plus, avec ses lignes et ses hauteurs.
fn bass(sheet: &Sheet) -> Vec<String> {
    let mut out = Vec::new();
    let lines = sheet.low.value.lines.len();
    let low = sheet.tracks.iter().filter(|k| k.is_low()).count();
    need(&mut out, low <= 1, "deux pistes graves");
    need(
        &mut out,
        (low == 0) == (lines == 0),
        "basse sans ligne, ou ligne sans basse",
    );
    let linked = lines == 0 || sheet.skeleton.value.families.iter().all(|f| f.line < lines);
    need(&mut out, linked, "une grosse caisse sans sa ligne de basse");
    let pitch = &sheet.pitch.value;
    let degrees = !pitch.degrees.is_empty() && pitch.degrees.iter().all(|d| (-12..=24).contains(&d.0));
    need(&mut out, degrees, "hauteurs de basse absentes ou impossibles");
    out
}

/// Une manière au moins si la fiche a une charleston, aucune sinon ; les roulements partent d'une croche et finissent sur une croche, en une noire au plus.
fn hats(sheet: &Sheet) -> Vec<String> {
    let mut out = Vec::new();
    let has = sheet.tracks.contains(&Hat);
    let fits = has != sheet.hats.value.is_empty();
    need(&mut out, fits, "charleston sans manière, ou manière sans charleston");
    let rolls = &sheet.rolls.value;
    for (every, span, _) in rolls.kinds {
        let fits = *every > 0 && matches!(span, 2 | 4) && (span * 120).is_multiple_of(*every);
        need(
            &mut out,
            fits,
            format!("roulement impossible : {every} ticks sur {span} pas"),
        );
    }
    let starts = rolls.starts.iter().all(|s| s.0 % 2 == 0 && (0..=14).contains(&s.0));
    need(&mut out, starts, "un roulement part hors d'une croche");
    let none = rolls.kinds.is_empty() || rolls.starts.is_empty();
    let asked = sheet.hats.value.iter().any(|m| m.roll > 0.0);
    need(
        &mut out,
        !(none && asked),
        "une manière demande un roulement que la fiche n'a pas",
    );
    out
}

/// Les couleurs ont une piste, et jamais la place du contretemps pour une ouverte.
fn colours(sheet: &Sheet) -> Vec<String> {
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
fn story(sheet: &Sheet) -> Vec<String> {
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
    let retouched = touches.iter().map(|t| match t.0 {
        Touch::Less(key) => key,
        Touch::Low => sheet.low_key(),
        Touch::Call => sheet.backbeat.value.calls_on.unwrap_or(Kick),
    });
    let ended = endings.iter().flat_map(|e| match e.0 {
        Ending::Fill(key, _) => vec![key],
        Ending::LowRun(_) => vec![sheet.low_key()],
        Ending::Kick(_) => vec![Kick],
        Ending::Mute(keys, _) => keys.to_vec(),
    });
    let foreign: Vec<TrackKey> = retouched.chain(ended).filter(|k| !sheet.tracks.contains(k)).collect();
    for key in foreign {
        out.push(format!("{} : l'histoire joue une piste absente", key.id()));
    }
    let (low, high) = sheet.energy.value;
    need(&mut out, 0.0 < low && low <= high, "énergie impossible");
    need(
        &mut out,
        (0.0..=1.0).contains(&sheet.variety.value),
        "variété impossible",
    );
    out
}
