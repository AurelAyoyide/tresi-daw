//! La grosse caisse et la basse, écrites ensemble : le kick d'abord, puis la basse, note par note, selon qu'un kick joue
//! ou non au même endroit (`docs/mesures/FORMES-ET-LIENS.md` : c'est le seul lien net entre deux pistes).

use tresi_core::convert::position;
use tresi_core::rng::Rng;
use tresi_core::weights::{pick, pick_index};

use crate::maker::pattern::{Hit, Pattern, STEP, on};
use crate::maker::sheet::{Chances, Sheet};
use crate::note::TrackKey::Kick;
use crate::styles::common::{chance, index};

/// Combien de grosses caisses sont tirées avant d'en choisir une.
const DRAWS: usize = 12;

/// La chance d'un pas à l'énergie `e` : 0 et 100 ne bougent pas, le reste suit l'énergie.
pub fn odds(sheet: &Sheet, percent: u8, e: f64) -> f64 {
    let (low, high) = sheet.energy.value;
    match percent {
        0 => 0.0,
        100.. => 1.0,
        _ => (f64::from(percent) / 100.0 * (low + (high - low) * e)).min(0.97),
    }
}

/// Les pas tirés un par un selon leurs chances.
pub fn draw(rng: &mut Rng, sheet: &Sheet, steps: &Chances, e: f64) -> Vec<u32> {
    (0_u32..)
        .zip(steps)
        .filter(|&(_, &p)| chance(rng, odds(sheet, p, e)))
        .map(|(s, _)| s)
        .collect()
}

/// Le poids d'une grosse caisse : ses écarts, et son nombre de coups.
fn weight(sheet: &Sheet, steps: &[u32]) -> f64 {
    let skeleton = &sheet.skeleton.value;
    let gaps: f64 = steps
        .windows(2)
        .map(|w| {
            let known = skeleton.gaps.iter().find(|(g, _)| u32::from(*g) == w[1] - w[0]);
            known.map_or(1.0, |(_, weight)| *weight)
        })
        .product();
    let (least, most) = skeleton.count;
    if (least..=most).contains(&steps.len()) {
        gaps
    } else {
        gaps * 1e-6
    }
}

/// La famille de grosses caisses de la boucle.
pub fn family(rng: &mut Rng, sheet: &Sheet) -> usize {
    let weights: Vec<f64> = sheet.skeleton.value.families.iter().map(|f| f.weight).collect();
    pick_index(rng, &weights).unwrap_or_default()
}

/// Une grosse caisse de deux mesures : plusieurs tirages, puis un choix selon les écarts.
fn kicks(rng: &mut Rng, sheet: &Sheet, family: usize, e: f64) -> Vec<Hit> {
    let steps = &sheet.skeleton.value.families[family].kick;
    let drawn: Vec<Vec<u32>> = (0..DRAWS).map(|_| draw(rng, sheet, steps, e)).collect();
    let weights: Vec<f64> = drawn.iter().map(|d| weight(sheet, d)).collect();
    let chosen = pick_index(rng, &weights).unwrap_or_default();
    drawn[chosen].iter().map(|&s| on(s)).collect()
}

/// Une note de basse à ce tick ; la cellule part toujours de la fondamentale.
pub fn note(rng: &mut Rng, sheet: &Sheet, at: u32) -> Hit {
    let degree = if at == 0 {
        0
    } else {
        pick(rng, sheet.pitch.value.degrees)
    };
    Hit {
        at,
        force: None,
        degree,
    }
}

/// La basse d'une cellule, d'après ses kicks et la ligne de sa famille.
fn bass(rng: &mut Rng, sheet: &Sheet, family: usize, kicks: &[Hit], e: f64) -> Vec<Hit> {
    let (skeleton, low) = (&sheet.skeleton.value, &sheet.low.value);
    let family = &skeleton.families[family];
    let Some(line) = low.lines.get(family.line) else {
        return Vec::new();
    };
    // Sans kick sûr sur le 1, c'est la première note, où qu'elle soit, qui pose la fondamentale.
    let floats = family.silent() || !skeleton.downbeat;
    let mut out: Vec<Hit> = Vec::new();
    for s in 0..32_u32 {
        let at = s * STEP;
        let i = position(tresi_core::convert::narrow(s));
        let percent = if kicks.iter().any(|k| k.at == at) {
            line.with[i]
        } else if !low.near && kicks.iter().chain(&out).any(|k| k.at.abs_diff(at) < 2 * STEP) {
            0
        } else {
            line.alone[i]
        };
        if chance(rng, odds(sheet, percent, e)) {
            out.push(if floats && out.is_empty() {
                on(s)
            } else {
                note(rng, sheet, at)
            });
        }
    }
    out
}

/// Écrit la grosse caisse et la basse de la section A.
pub fn write(rng: &mut Rng, sheet: &Sheet, family: usize, e: f64, cell: &mut Pattern) {
    let drums = kicks(rng, sheet, family, e);
    let line = bass(rng, sheet, family, &drums, e);
    cell.set(Kick, drums);
    cell.set(sheet.low_key(), line);
    cell.lines = [sheet.skeleton.value.families[family].line; 2];
}

/// Écrit la réponse d'une section B ou C à A : la grosse caisse et sa basse, ou la basse seule. La première mesure de
/// A reste ou non. Rend la famille jouée.
pub fn answer(rng: &mut Rng, sheet: &Sheet, from: usize, e: f64, cell: &mut Pattern) -> usize {
    let (plan, bar) = (&sheet.answer.value, sheet.bar());
    let percent = |rng: &mut Rng, p: u8| chance(rng, f64::from(p) / 100.0);
    let moves = percent(rng, plan.kick);
    if !moves && !percent(rng, plan.low) {
        return from;
    }
    // Une fiche à familles sûres ne change de grosse caisse qu'en changeant de famille, et de basse seule qu'en prenant la ligne
    // d'une famille au même kick. Une boucle sans grosse caisse le reste, et change de ligne.
    let families = sheet.skeleton.value.families;
    let others: Vec<usize> = (1..families.len())
        .map(|i| (from + i) % families.len())
        .filter(|&i| (families[i].kick != families[from].kick) == (moves && !families[from].silent()))
        .filter(|&i| families[i].silent() == families[from].silent())
        .collect();
    let other = if others.is_empty() {
        from
    } else {
        others[index(rng, others.len())]
    };
    let mut drums = cell.hits(Kick).to_vec();
    if moves {
        drums = kicks(rng, sheet, other, e);
    }
    let mut line = bass(rng, sheet, other, &drums, e);
    let mut lines = [families[other].line; 2];
    if percent(rng, plan.keeps_first_bar) {
        lines[0] = cell.lines[0];
        let splice = |new: &[Hit], old: &[Hit]| -> Vec<Hit> {
            let first = old.iter().filter(|h| h.at < bar);
            first.chain(new.iter().filter(|h| h.at >= bar)).copied().collect()
        };
        drums = splice(&drums, cell.hits(Kick));
        line = splice(&line, cell.hits(sheet.low_key()));
    }
    cell.set(Kick, drums);
    cell.set(sheet.low_key(), line);
    cell.lines = lines;
    other
}
