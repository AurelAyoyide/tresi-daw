//! La porte d'entrée d'un style : tout ce qui interdit une fiche ou ses boucles. `tests/maker_barrieres.rs` la fait
//! passer à chaque fiche, et vérifie que chaque barrière refuse bien un mauvais cas.

use std::collections::HashSet;

use tresi_core::convert::small;

use crate::critic;
use crate::maker::Made;
use crate::maker::faults::faults;
use crate::maker::form::misfit;
use crate::maker::grade::{PASS, flat};
use crate::maker::sheet::Sheet;
use crate::note::TrackKey::Kick;

/// Ce que l'écart entre la part voulue et la part jouée peut valoir, sur cent boucles ou plus.
const ROOM: f64 = 0.2;

/// Tout ce qui interdit ce style, d'après sa fiche et beaucoup de ses boucles ; rien s'il peut entrer.
#[must_use]
pub fn refusals(sheet: &Sheet, loops: &[Made]) -> Vec<String> {
    let mut out = faults(sheet);
    out.extend(
        loops
            .iter()
            .filter_map(|m| one(sheet, m).map(|why| format!("graine {} : {why}", m.rhythm.seed))),
    );
    out.extend(variety(sheet, loops));
    out.extend(energy(loops));
    out.extend(answer(sheet, loops));
    out
}

/// Ce qui interdit une boucle : la forme, une erreur connue, la note.
fn one(sheet: &Sheet, made: &Made) -> Option<String> {
    let away = misfit(&made.form, &made.cells, sheet.bar());
    if away > 0 {
        return Some(format!("forme {} non respectée, {away} coups", made.form.name));
    }
    if let Some(issue) = critic::issues(&flat(sheet, &made.rhythm)).into_iter().next() {
        return Some(issue);
    }
    let worst = made
        .grade
        .worst()
        .map(|m| format!("{} : {}", m.dimension.label(), m.why));
    (made.grade.total < PASS).then(|| format!("note {:.0}, {}", made.grade.total, worst.unwrap_or_default()))
}

/// La part d'éléments qui tiennent une condition.
fn share<T>(all: &[T], holds: impl Fn(&T) -> bool) -> f64 {
    let many = all.iter().filter(|x| holds(x)).count();
    f64::from(small(many)) / f64::from(small(all.len().max(1)))
}

/// Assez de batteries différentes, kick, charleston et couleurs ensemble, sans les vélocités.
fn variety(sheet: &Sheet, loops: &[Made]) -> Option<String> {
    let mut seen = HashSet::new();
    let ticks = |m: &Made| -> Vec<Vec<u32>> {
        let tracks = m.rhythm.tracks.iter();
        tracks.map(|(_, n)| n.iter().map(|x| x.start_tick).collect()).collect()
    };
    let distinct = loops.iter().filter(|m| seen.insert(ticks(m))).count();
    let share = f64::from(small(distinct)) / f64::from(small(loops.len().max(1)));
    (share < sheet.variety.value)
        .then(|| format!("trop peu de variété : {:.0} % de boucles différentes", share * 100.0))
}

/// Une boucle plus énergique joue plus de coups.
fn energy(loops: &[Made]) -> Option<String> {
    let mean = |wanted: &dyn Fn(u32) -> bool| {
        let chosen: Vec<&Made> = loops.iter().filter(|m| wanted(m.rhythm.energy)).collect();
        let hits: usize = chosen.iter().flat_map(|m| &m.rhythm.tracks).map(|t| t.1.len()).sum();
        f64::from(small(hits)) / f64::from(small(chosen.len().max(1)))
    };
    let (calm, loud) = (mean(&|e| e <= 33), mean(&|e| e >= 67));
    (loud <= calm).then(|| format!("l'énergie n'ajoute rien : {calm:.0} coups au calme, {loud:.0} au plus fort"))
}

/// La section B change de grosse caisse aussi souvent que la fiche le dit.
fn answer(sheet: &Sheet, loops: &[Made]) -> Option<String> {
    let replies: Vec<&Made> = loops
        .iter()
        .filter(|m| m.form.places[1].section == 1 && !m.cells[0].hits(Kick).is_empty())
        .collect();
    let moved = share(&replies, |m| m.cells[0].hits(Kick) != m.cells[1].hits(Kick));
    let wanted = f64::from(sheet.answer.value.kick) / 100.0;
    let off = !replies.is_empty() && (moved - wanted).abs() > ROOM;
    off.then(|| format!("la réponse change le kick {:.0} fois sur 100", moved * 100.0))
}
