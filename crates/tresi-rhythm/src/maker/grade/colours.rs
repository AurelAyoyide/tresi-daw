//! Les notes des couleurs : phrases, percussions et coups rares.

use tresi_core::convert::{narrow, small};

use crate::maker::grade::Tally;
use crate::maker::grade::drums::{faults, fills};
use crate::maker::grade::facts::Facts;
use crate::maker::pattern::{Pattern, STEP};
use crate::maker::sheet::{Chances, Colour};
use crate::note::TrackKey::{self, OpenHat};

/// Les couleurs : une phrase connue, une percussion qui suit sa manière, ou un coup rare à une seule place, dans un trou.
pub fn colours(f: &Facts) -> Tally {
    let mut t = Tally::default();
    for colour in f.sheet.colours.value {
        match colour {
            Colour::Motif { key, ways } => motif(f, *key, ways, &mut t),
            Colour::Groove { key, ways, .. } => groove(f, *key, ways, &mut t),
            Colour::Spot {
                key,
                places,
                figures,
                avoid,
                ..
            } => {
                let most = figures.iter().map(|x| x.1.len()).max().unwrap_or_default();
                let found: Vec<u32> = f
                    .notes(*key)
                    .iter()
                    .map(|n| n.start_tick % f.sheet.bar() / STEP)
                    .collect();
                let id = key.id();
                let many = found.len().saturating_sub(most);
                t.lose(f64::from(small(many)) * 10.0, format!("{id} : {} coups", found.len()));
                if found.windows(2).any(|w| w[0] != w[1]) {
                    t.lose(20.0, format!("{id} change de place"));
                }
                let known = |s: u32| places.iter().any(|p| narrow::<u32, _>(p.0) == s);
                if !found.iter().all(|&s| known(s)) {
                    t.lose(20.0, format!("{id} hors des places connues"));
                }
                let covered = covered(f, *key, avoid);
                t.lose(f64::from(small(covered)) * 4.0, format!("{id} sur une autre piste"));
            }
        }
    }
    t
}

/// Une percussion : chaque cellule suit une de ses manières, ou la boucle n'en joue pas.
fn groove(f: &Facts, key: TrackKey, ways: &[(f64, Chances)], t: &mut Tally) {
    if f.notes(key).is_empty() {
        return;
    }
    let (bar, tail) = (f.sheet.bar(), 2 * f.sheet.bar() - f.sheet.beat());
    let moves = f.sheet.answer.value.moving.contains(&key);
    for (c, cell) in f.cells.iter().enumerate() {
        // Une percussion mobile peut se taire dans une section.
        if moves && cell.hits(key).is_empty() {
            continue;
        }
        let skip = |at: u32| c == 3 && at >= tail && fills(f, key);
        let of = |table: &Chances| -> f64 { (0..2).map(|b| faults(cell, key, table, (b, bar), &skip)).sum() };
        let lost = ways.iter().map(|w| of(&w.1)).fold(f64::MAX, f64::min);
        // Comme la charleston : une retouche en enlève un, la fin de phrase peut couper une demi-mesure.
        let free = if c == 3 { 5.0 } else { 1.5 };
        t.lose(
            (lost - free).max(0.0) * 5.0,
            format!("{} hors du style, cellule {}", key.id(), c + 1),
        );
    }
}

/// Combien de coups rares tombent sur une piste à éviter.
fn covered(f: &Facts, key: TrackKey, avoid: &[TrackKey]) -> usize {
    let on = |cell: &Pattern, at: u32| avoid.iter().any(|&k| k != OpenHat && cell.plays(k, at));
    let count = |cell: &Pattern| cell.hits(key).iter().filter(|h| on(cell, h.at)).count();
    f.cells.iter().map(count).sum()
}

/// Chaque cellule joue une des phrases, à un coup près.
fn motif(f: &Facts, key: TrackKey, ways: &[(f64, &'static [u8])], t: &mut Tally) {
    for (c, cell) in f.cells.iter().enumerate() {
        let played = cell.hits(key);
        let away = |way: &[u8]| {
            let missing = way.iter().filter(|&&s| !cell.plays(key, u32::from(s) * STEP)).count();
            let extra = played
                .iter()
                .filter(|h| !way.iter().any(|&s| u32::from(s) * STEP == h.at))
                .count();
            missing + extra
        };
        let least = ways.iter().map(|w| away(w.1)).min().unwrap_or_default();
        let lost = least.saturating_sub(1);
        t.lose(
            f64::from(small(lost)) * 12.0,
            format!("{} : phrase inconnue, cellule {}", key.id(), c + 1),
        );
    }
}
