//! Les notes de la grosse caisse, du contretemps et de la charleston.

use tresi_core::convert::{narrow, small};

use crate::maker::form::Ending;
use crate::maker::grade::Tally;
use crate::maker::grade::facts::Facts;
use crate::maker::pattern::{Hit, Pattern, STEP};
use crate::maker::sheet::{Chances, Family};
use crate::note::TrackKey::{self, Hat, Kick, OpenHat};

/// Une place aussi peu probable, en %, compte pour une demi-faute.
const RARE: u8 = 8;

/// Les fautes d'une piste dans une mesure d'une cellule, face à une table : coup interdit, coup sûr manquant.
pub fn faults(
    cell: &Pattern,
    key: TrackKey,
    table: &Chances,
    (bar, long): (u32, u32),
    skip: &dyn Fn(u32) -> bool,
) -> f64 {
    let mut lost = 0.0;
    for h in cell.hits(key).iter().filter(|h| h.at / long == bar && !skip(h.at)) {
        let p = table[narrow::<usize, _>(h.at / STEP)];
        if p == 0 || h.at % STEP != 0 {
            lost += 1.0;
        } else if p < RARE {
            lost += 0.25;
        }
    }
    for s in bar * long / STEP..(bar + 1) * long / STEP {
        let sure = table[narrow::<usize, _>(s)] == 100;
        if sure && !skip(s * STEP) && !cell.plays(key, s * STEP) {
            lost += 1.0;
        }
    }
    lost
}

/// La grosse caisse : chaque mesure suit une famille, et la cellule a le bon nombre de coups.
pub fn skeleton(f: &Facts) -> Tally {
    let plan = &f.sheet.skeleton.value;
    let mut t = Tally::default();
    // Une boucle joue une famille muette en entier, ou pas du tout.
    if f.notes(Kick).is_empty() && plan.families.iter().any(Family::silent) {
        return t;
    }
    for (c, cell) in f.cells.iter().enumerate() {
        for bar in 0..2 {
            let of = |family: &Chances| faults(cell, Kick, family, (bar, f.sheet.bar()), &|_| false);
            let lost = plan.families.iter().filter(|x| !x.silent());
            let lost = lost.map(|x| of(&x.kick)).fold(32.0, f64::min);
            // La fin de phrase peut déplacer un kick ou couper la mesure.
            let free = if c == 3 && bar == 1 { 2.0 } else { 0.5 };
            t.lose(
                (lost - free).max(0.0) * 7.0,
                format!("kick hors du style, cellule {}", c + 1),
            );
        }
        let many = cell.hits(Kick).len();
        let (least, most) = plan.count;
        // La fin de phrase peut ajouter ou couper deux kicks.
        let room = if c == 3 { 2 } else { 1 };
        let out = (least.saturating_sub(room)).saturating_sub(many) + many.saturating_sub(most + room);
        t.lose(
            f64::from(small(out)) * 6.0,
            format!("{many} kicks dans la cellule {}", c + 1),
        );
    }
    t
}

/// Le contretemps : une de ses places connues, en entier, et les appels aux leurs.
pub fn backbeat(f: &Facts) -> Tally {
    let plan = &f.sheet.backbeat.value;
    let mut t = Tally::default();
    for (c, cell) in f.cells.iter().enumerate() {
        // Un remplissage ou une coupure de fin de phrase peut changer ces deux pistes.
        let ending = |key, at: u32| c == 3 && fills(f, key, at);
        let away = |way: &[u8]| {
            let wanted = |at: u32| way.iter().any(|&s| u32::from(s) * STEP == at);
            let missing = |s: &&u8| {
                let at = u32::from(**s) * STEP;
                !(cell.plays(plan.key, at) || ending(plan.key, at) || c == 3 && mutes(f, plan.key, at))
            };
            let extra = |h: &&Hit| !wanted(h.at) && !ending(plan.key, h.at);
            way.iter().filter(missing).count() + cell.hits(plan.key).iter().filter(extra).count()
        };
        let lost = plan.ways.iter().map(|w| away(w.1)).min().unwrap_or_default();
        t.lose(
            f64::from(small(lost)) * 20.0,
            format!("contretemps hors de sa place, cellule {}", c + 1),
        );
        let Some(key) = plan.calls_on else { continue };
        let known = |at: u32| {
            plan.calls
                .iter()
                .any(|(_, s)| s.iter().any(|&s| u32::from(s) * STEP == at))
        };
        let odd = cell
            .hits(key)
            .iter()
            .filter(|h| !known(h.at) && !ending(key, h.at))
            .count();
        t.lose(
            f64::from(small(odd)) * 5.0,
            format!("appel hors des places connues, cellule {}", c + 1),
        );
    }
    t
}

/// Vrai si une fin de phrase de la fiche peut faire taire cette piste à ce tick de la cellule.
fn mutes(f: &Facts, key: TrackKey, at: u32) -> bool {
    let silences =
        |e: &Ending| matches!(e, Ending::Mute(keys, from) if keys.contains(&key) && at >= f.sheet.bar() + from * STEP);
    f.sheet.endings.value.iter().any(|(e, _)| silences(e))
}

/// Vrai si une fin de phrase de la fiche peut poser ou remplacer des coups de cette piste à ce tick : un remplissage, dans le
/// dernier temps ; un roulement qui mène à un temps, dans la dernière mesure.
pub fn fills(f: &Facts, key: TrackKey, at: u32) -> bool {
    let tail = 2 * f.sheet.bar() - f.sheet.beat();
    let fills = |e: &Ending| match e {
        Ending::Fill(k, _) => *k == key && at >= tail,
        Ending::Lead(k, ..) => *k == key && at >= f.sheet.bar(),
        _ => false,
    };
    f.sheet.endings.value.iter().any(|(e, _)| fills(e))
}

/// La charleston : chaque cellule suit une manière, hors de ses roulements.
pub fn hats(f: &Facts) -> Tally {
    let mut t = Tally::default();
    if f.sheet.hats.value.is_empty() {
        return t;
    }
    let rolls = f.rolls(Hat);
    for (c, cell) in f.story.iter().enumerate() {
        let from = narrow::<u32, _>(c) * 2 * f.sheet.bar();
        let skip = |at: u32| cell.plays(OpenHat, at) || rolls.iter().any(|r| (r.start..=r.last).contains(&(from + at)));
        let of = |table: &Chances| -> f64 {
            (0..2)
                .map(|b| faults(cell, Hat, table, (b, f.sheet.bar()), &skip))
                .sum()
        };
        let lost = f.sheet.hats.value.iter().map(|m| of(&m.steps)).fold(f64::MAX, f64::min);
        // Une retouche en enlève une, la fin de phrase peut couper une demi-mesure.
        let free = if c == 3 { 5.0 } else { 1.5 };
        t.lose(
            (lost - free).max(0.0) * 5.0,
            format!("charleston hors du style, cellule {}", c + 1),
        );
    }
    t
}

/// Les roulements : sur une croche, d'une forme connue, pas trop nombreux.
pub fn rolls(f: &Facts) -> Tally {
    let plan = &f.sheet.rolls.value;
    let found = f.rolls(Hat);
    let mut t = Tally::default();
    for r in &found {
        let span = (r.last - r.start + r.every).div_ceil(STEP);
        let known = plan.kinds.iter().any(|k| k.0 == r.every && span <= k.1 + 1);
        if r.start % (2 * STEP) != 0 {
            t.lose(3.0, format!("roulement parti hors d'une croche au tick {}", r.start));
        } else if !known {
            t.lose(4.0, format!("roulement inconnu au tick {}", r.start));
        }
    }
    let extra = found.len().saturating_sub(plan.most);
    t.lose(f64::from(small(extra)) * 2.0, format!("{} roulements", found.len()));
    t
}
