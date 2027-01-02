//! Les notes de la grosse caisse, du contretemps, de la charleston et des couleurs.

use tresi_core::convert::{narrow, small};

use crate::maker::form::Ending;
use crate::maker::grade::Tally;
use crate::maker::grade::facts::Facts;
use crate::maker::pattern::{Hit, Pattern, STEP};
use crate::maker::sheet::{Chances, Colour, Family};
use crate::note::TrackKey::{self, Hat, Kick, OpenHat};

/// Une place aussi peu probable, en %, compte pour une demi-faute.
const RARE: u8 = 8;

/// Les fautes d'une piste dans une mesure d'une cellule, face à une table : coup interdit, coup sûr manquant.
fn faults(cell: &Pattern, key: TrackKey, table: &Chances, (bar, long): (u32, u32), skip: &dyn Fn(u32) -> bool) -> f64 {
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
    for (c, cell) in f.cells.iter().enumerate() {
        for bar in 0..2 {
            let of = |family: &Chances| faults(cell, Kick, family, (bar, f.sheet.bar()), &|_| false);
            let lost = plan.families.iter().map(|x| of(&x.kick)).fold(f64::MAX, f64::min);
            // La fin de phrase peut déplacer un kick ou couper la mesure.
            let free = if c == 3 && bar == 1 { 2.0 } else { 0.5 };
            t.lose(
                (lost - free).max(0.0) * 7.0,
                format!("kick hors du style, cellule {}", c + 1),
            );
        }
        let many = cell.hits(Kick).len();
        if many == 0 && plan.families.iter().any(Family::silent) {
            continue;
        }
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
        let tail = 2 * f.sheet.bar() - f.sheet.beat();
        let ending = |key, at: u32| c == 3 && at >= tail && fills(f, key);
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

/// Vrai si la fiche permet un remplissage de cette piste en fin de phrase.
fn fills(f: &Facts, key: TrackKey) -> bool {
    f.sheet
        .endings
        .value
        .iter()
        .any(|(e, _)| matches!(e, Ending::Fill(k, _) if *k == key))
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
        let skip = |at: u32| rolls.iter().any(|r| (r.start..=r.last).contains(&(from + at)));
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

/// Les couleurs : une phrase connue, ou un coup rare à une seule place, dans un trou.
pub fn colours(f: &Facts) -> Tally {
    let mut t = Tally::default();
    for colour in f.sheet.colours.value {
        match colour {
            Colour::Motif { key, ways } => motif(f, *key, ways, &mut t),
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
