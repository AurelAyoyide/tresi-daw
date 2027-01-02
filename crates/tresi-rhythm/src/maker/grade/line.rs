//! Les notes de la basse et des liens entre pistes.

use tresi_core::convert::{narrow, small};

use crate::maker::grade::Tally;
use crate::maker::grade::facts::Facts;
use crate::maker::pattern::STEP;
use crate::note::TrackKey::Kick;

/// La basse écrite avec le kick : jamais collée à lui sans être dessus, jamais seule là où la fiche ne le permet pas.
pub fn low(f: &Facts) -> Tally {
    let (mut t, low) = (Tally::default(), &f.sheet.low.value);
    for (c, cell) in f.cells.iter().enumerate() {
        let (mut close, mut lost) = (0, 0);
        for h in cell.hits(f.sheet.low_key()).iter().filter(|h| !cell.plays(Kick, h.at)) {
            if !low.near && !cell.free(Kick, h.at) {
                close += 1;
            } else if low.lines.iter().all(|l| l.alone[narrow::<usize, _>(h.at / STEP)] == 0) {
                lost += 1;
            }
        }
        // La fin de phrase peut laisser une note sans kick.
        let lost = if c == 3 { (lost - 1).max(0) } else { lost };
        t.lose(
            f64::from(close) * 6.0,
            format!("basse collée au kick, cellule {}", c + 1),
        );
        t.lose(
            f64::from(lost) * 6.0,
            format!("basse seule mal placée, cellule {}", c + 1),
        );
    }
    t
}

/// Les hauteurs : connues, ancrées sur la fondamentale ; une note à la fois ; un glissé à une octave au plus.
pub fn pitch(f: &Facts) -> Tally {
    let degrees = f.sheet.pitch.value.degrees;
    let hits: Vec<i32> = f
        .cells
        .iter()
        .flat_map(|c| c.hits(f.sheet.low_key()))
        .map(|h| h.degree)
        .collect();
    let mut t = Tally::default();
    let foreign = hits.iter().filter(|d| !degrees.iter().any(|x| x.0 == **d)).count();
    t.lose(f64::from(small(foreign)) * 8.0, format!("{foreign} hauteurs inconnues"));
    if hits.first().is_some_and(|d| *d != 0) {
        t.lose(15.0, "la boucle ne part pas de la fondamentale");
    }
    let roots = hits.iter().filter(|d| **d == 0).count();
    if !hits.is_empty() && roots * 5 < hits.len() {
        t.lose(20.0, "la fondamentale est trop rare");
    }
    let notes = f.rhythm.track(f.sheet.low_key()).unwrap_or_default();
    if notes
        .windows(2)
        .any(|w| w[0].start_tick + w[0].duration_ticks > w[1].start_tick)
    {
        t.lose(30.0, "deux notes de basse à la fois");
    }
    let far = |from: i32, to: i32| (from - to).abs() > 12 || from == to;
    if notes.iter().any(|n| n.glide_from.is_some_and(|g| far(g, n.midi))) {
        t.lose(30.0, "glissé de plus d'une octave");
    }
    t
}

/// Les liens : la part des coups d'une piste qui tombent avec une autre.
pub fn links(f: &Facts) -> Tally {
    let mut t = Tally::default();
    for link in f.sheet.links.value {
        let many: usize = f.cells.iter().map(|c| c.hits(link.of).len()).sum();
        if many == 0 {
            continue;
        }
        let with =
            |c: &crate::maker::pattern::Pattern| c.hits(link.of).iter().filter(|h| c.plays(link.with, h.at)).count();
        let together: usize = f.cells.iter().map(with).sum();
        let share = f64::from(small(together)) / f64::from(small(many));
        let off = (link.share.0 - share).max(share - link.share.1).max(0.0);
        let (of, other) = (link.of.id(), link.with.id());
        t.lose(off * 150.0, format!("{of} avec {other} : {:.0} %", share * 100.0));
    }
    t
}
