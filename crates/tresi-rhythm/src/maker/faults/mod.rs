//! Ce qui interdit une fiche : son sans source, preuve vide, dimension impossible. Une fiche fautive n'entre pas
//! (`tests/maker_barrieres.rs`).

mod story;

use tresi_core::convert::narrow;

use crate::maker::dimension::Dimension;
use crate::maker::form::Ending;
use crate::maker::pattern::{CELL, STEP};
use crate::maker::play::placed;
use crate::maker::rest::grooves_of;
use crate::maker::sheet::{Chances, Colour, Proof, Sheet};
use crate::note::TrackKey::{self, Hat};

/// Les fautes d'une fiche, en clair ; aucune si elle peut entrer.
#[must_use]
pub fn faults(sheet: &Sheet) -> Vec<String> {
    let mut out = proofs(sheet);
    out.extend(grid(sheet));
    out.extend(sounds(sheet));
    out.extend(drums(sheet));
    out.extend(bass(sheet));
    out.extend(hats(sheet));
    out.extend(story::colours(sheet));
    out.extend(story::story(sheet));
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
    out.extend(pushes(sheet));
    let straight = sheet.swing.value == 50 || (sheet.beat() == 4 * STEP && sheet.bar().is_multiple_of(4 * STEP));
    need(&mut out, straight, "swing sur une mesure sans croches égales");
    let late = |t: &Chances| (0_u32..).zip(t).any(|(s, &p)| s * STEP >= cell && p > 0);
    need(
        &mut out,
        !tables.into_iter().any(late),
        "une table joue après la fin de la cellule",
    );
    out
}

/// Un décalage reste petit, sur une piste de la fiche, et jamais avant le premier temps.
fn pushes(sheet: &Sheet) -> Vec<String> {
    let mut out = Vec::new();
    let cell = 2 * sheet.bar();
    for p in sheet.push.value {
        let small = p.ticks.iter().all(|t| (-60..=90).contains(t)) && p.ticks.first().is_none_or(|t| *t >= 0);
        let fits = small && sheet.tracks.contains(&p.key) && p.ticks.len() <= narrow(sheet.beat() / STEP);
        let fits = fits && sheet.bar().is_multiple_of(sheet.beat());
        // Swing compris, aucun coup ne passe devant le suivant ni après la fin.
        let at: Vec<u32> = (0..cell / STEP).map(|s| placed(sheet, p.key, s * STEP)).collect();
        let ordered = at.windows(2).all(|w| w[0] < w[1]) && at.last().is_none_or(|t| *t < cell);
        need(
            &mut out,
            fits && ordered,
            format!("{} : décalage impossible", p.key.id()),
        );
        let fine = |e: &Ending| match e {
            Ending::Fill(k, ticks) => *k == p.key && ticks.iter().any(|t| t % STEP != 0),
            Ending::Lead(k, _, every) => *k == p.key && every % STEP != 0,
            _ => false,
        };
        let rolled = p.key == Hat && !sheet.rolls.value.kinds.is_empty();
        let rolled = rolled || sheet.endings.value.iter().any(|e| fine(&e.0));
        need(
            &mut out,
            !rolled,
            format!("{} : décalage et roulement ensemble", p.key.id()),
        );
    }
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
    let plays = |k: TrackKey| k != beat.key && grooves_of(sheet).any(|g| g.0 == k);
    let relayed = beat
        .relay
        .is_none_or(|k| plays(k) && beat.ways.iter().any(|w| w.1.is_empty()));
    need(&mut out, relayed, "relais du contretemps sans piste ou sans emploi");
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
    let mut held = sheet.low.value.lines.iter().filter_map(|l| l.longest);
    need(
        &mut out,
        held.all(|n| (1..=sheet.low.value.longest).contains(&n)),
        "durée d'une ligne de basse impossible",
    );
    let linked = lines == 0 || sheet.skeleton.value.families.iter().all(|f| f.line < lines);
    need(&mut out, linked, "une grosse caisse sans sa ligne de basse");
    let pitch = &sheet.pitch.value;
    let degrees = !pitch.degrees.is_empty() && pitch.degrees.iter().all(|d| (-12..=24).contains(&d.0));
    need(&mut out, degrees, "hauteurs de basse absentes ou impossibles");
    let hats = pitch.hats.iter().all(|d| (-12..=12).contains(&d.0));
    need(&mut out, hats, "hauteurs de charleston impossibles");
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
    let starts = rolls
        .starts
        .iter()
        .all(|s| s.0 % 2 == 0 && (0..narrow(sheet.bar() / STEP)).contains(&s.0));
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
