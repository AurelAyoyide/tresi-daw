//! Les notes de toute la boucle : instruments, tempo, densité, vélocités, forme, fin, règles.

use tresi_core::convert::{narrow, small};

use crate::critic;
use crate::maker::form::{Form, misfit};
use crate::maker::grade::Tally;
use crate::maker::grade::facts::Facts;
use crate::maker::pattern::{CELL, Pattern, distance};
use crate::maker::play::level;
use crate::maker::sheet::Colour;
use crate::note::TrackKey::{self, Hat, Kick};

/// La note d'une forme admise mais jamais tirée, et d'une phrase sans fin : valable, moins bonne.
const PLAIN: f64 = 20.0;

/// En dessous de ce nombre de coups changés, une réponse ou une fin s'entend à peine.
const AUDIBLE: usize = 2;
/// Ce que coûte un changement à peine audible.
const FAINT: f64 = 8.0;

/// Les instruments : tous de la fiche, et les indispensables présents (ceux dont la densité ne descend pas à zéro).
pub fn instruments(f: &Facts) -> Tally {
    let mut t = Tally::default();
    for (key, notes) in &f.rhythm.tracks {
        if !notes.is_empty() && !f.sheet.sounds.iter().any(|s| s.key == *key) {
            t.lose(100.0, format!("{} n'appartient pas au style", key.id()));
        }
    }
    let motifs = f.sheet.colours.value.iter().filter_map(|c| match c {
        Colour::Motif { key, .. } => Some(*key),
        Colour::Groove { .. } | Colour::Spot { .. } => None,
    });
    let density = f.sheet.density.value;
    let sure = |key: &TrackKey| density.iter().any(|b| b.key == *key && b.hits.0 > 0.0);
    for key in [Kick, f.sheet.low_key(), Hat, f.sheet.backbeat.value.key]
        .into_iter()
        .chain(motifs)
        .filter(|k| sure(k))
    {
        if f.notes(key).is_empty() {
            t.lose(100.0, format!("{} manque", key.id()));
        }
    }
    t
}

/// Le tempo.
pub fn tempo(f: &Facts) -> Tally {
    let (range, mut t) = (f.sheet.tempo.value, Tally::default());
    if !(range.min..=range.max).contains(&f.rhythm.tempo) {
        t.lose(100.0, format!("{} BPM", f.rhythm.tempo));
    }
    t
}

/// La grille et le swing : chaque coup est sur une place droite une fois le swing enlevé.
pub fn swing(f: &Facts) -> Tally {
    let hits = || f.cells.iter().flat_map(Pattern::tracks).flat_map(|(_, h)| h);
    let off = hits().filter(|h| h.at % 15 != 0 && h.at % 20 != 0).count();
    let mut t = Tally::default();
    t.lose(
        300.0 * f64::from(small(off)) / f64::from(small(hits().count().max(1))),
        format!("{off} coups hors de la grille"),
    );
    t
}

/// La densité de chaque piste, en coups par mesure.
pub fn density(f: &Facts) -> Tally {
    let mut t = Tally::default();
    for band in f.sheet.density.value {
        let per_bar = f64::from(small(f.notes(band.key).len())) / f64::from(f.rhythm.bars);
        let off = (band.hits.0 - per_bar).max(per_bar - band.hits.1).max(0.0);
        t.lose(
            100.0 * off / band.hits.1.max(1.0),
            format!("{} : {per_bar:.1} coups par mesure", band.key.id()),
        );
    }
    t
}

/// Les forces : dans les bornes de leur place, à quelques points près. Les roulements et la fin de phrase ont les leurs.
pub fn forces(f: &Facts) -> Tally {
    const ROOM: i32 = 6;
    let (mut out, mut all) = (0_u32, 0_u32);
    for plan in f.sheet.forces.value {
        let rolls = f.rolls(plan.key);
        for (c, cell) in f.cells.iter().enumerate() {
            for h in cell.hits(plan.key) {
                let at = narrow::<u32, _>(c) * 2 * f.sheet.bar() + h.at;
                let rolled = rolls.iter().any(|r| (r.start..=r.last).contains(&at));
                if rolled || at >= 8 * f.sheet.bar() - f.sheet.beat() {
                    continue;
                }
                let (low, high) = plan.levels[level(f.sheet, plan.key, h.at)];
                let force = i32::from(h.force.unwrap_or_default());
                all += 1;
                out += u32::from(force < low - ROOM || force > high + ROOM);
            }
        }
    }
    let mut t = Tally::default();
    t.lose(
        150.0 * f64::from(out) / f64::from(all.max(1)),
        format!("{out} forces hors du style sur {all}"),
    );
    if let Some(key) = flat(f) {
        t.lose(40.0, format!("{} joue toujours à la même force", key.id()));
    }
    t
}

/// La première piste fournie qui joue tous ses coups à la même force.
fn flat(f: &Facts) -> Option<TrackKey> {
    let same =
        |(_, n): &&(TrackKey, Vec<crate::note::Note>)| n.len() >= 8 && n.iter().all(|x| x.velocity == n[0].velocity);
    f.rhythm.tracks.iter().find(same).map(|t| t.0)
}

/// La forme : une de celles de la fiche, à quelques coups près.
pub fn forms(f: &Facts) -> Tally {
    let away = |(form, weight): &(Form, f64)| {
        let plain = if *weight > 0.0 { 0.0 } else { PLAIN };
        (
            1.7 * f64::from(small(misfit(form, &f.story, f.sheet.bar()))) + plain,
            form.name,
        )
    };
    let best = f.sheet.forms.value.iter().map(away).min_by(|a, b| a.0.total_cmp(&b.0));
    let mut t = Tally::default();
    if let Some((lost, name)) = best {
        t.lose(lost, format!("s'écarte de {name}"));
        let answer = (1..4).map(|c| distance(&f.story[c], &f.story[0], 0..CELL)).max();
        if lost == 0.0 && answer.is_some_and(|d| d < AUDIBLE) {
            t.lose(FAINT, "la réponse ne change qu'un coup");
        }
    }
    t
}

/// La fin de phrase : la huitième mesure ne copie aucune des autres secondes mesures.
pub fn endings(f: &Facts) -> Tally {
    let (mut t, last) = (Tally::default(), f.sheet.bar()..CELL);
    if (0..3).any(|c| distance(&f.story[3], &f.story[c], last.clone()) == 0) {
        t.lose(PLAIN, "la dernière mesure en copie une autre");
    } else if (0..3).any(|c| distance(&f.story[3], &f.story[c], last.clone()) < AUDIBLE) {
        t.lose(FAINT, "la fin de phrase ne change qu'un coup");
    }
    t
}

/// Les erreurs connues et les règles du style.
pub fn rules(f: &Facts) -> Tally {
    let mut t = Tally::default();
    // Les roulements ont déjà leur dimension.
    for issue in critic::issues(f.rhythm)
        .into_iter()
        .filter(|i| !i.contains("roulement"))
    {
        t.lose(
            if issue.starts_with("les quatre cellules") {
                PLAIN
            } else {
                50.0
            },
            issue,
        );
    }
    for rule in f.sheet.rules.value.iter().filter(|r| !(r.holds)(f.rhythm)) {
        t.lose(50.0, format!("règle rompue : {}", rule.name));
    }
    t
}
