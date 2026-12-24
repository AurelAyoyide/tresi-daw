//! Clap, snare et perc de la super trap. Le clap tombe sur le 3 de chaque mesure. La snare joue des accents et des
//! remplissages sur une phrase de 4 mesures : peu dans les mesures 1 et 3, beaucoup dans les mesures 2 et 4, avec un
//! roulement de triolets avant certains coups. La perc répète un petit motif à chaque cellule.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, small};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::{pick, pick_index};

use super::weights::{PERC_FIGURES, PERC_WEIGHTS, SNARE_BARS, SNARE_PER_BAR, SNARE_ROLL_EVERY};
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, CLAP, chance, sorted, vel};

/// Le clap d'une cellule : le 3 de chaque mesure ; parfois un coup de plus sur le 2 de la 2e mesure (2 fichiers
/// principaux sur 5) ou sur son 4 (1 sur 5).
pub fn clap(rng: &mut Rng) -> Vec<Draft> {
    let mut steps = vec![CLAP, 16 + CLAP];
    if chance(rng, 0.4) {
        steps.push(18);
    } else if chance(rng, 0.2) {
        steps.push(28);
    }
    sorted(&steps)
        .into_iter()
        .map(|s| {
            Draft::hit(
                f64::from(s),
                if s % 16 == CLAP {
                    vel(rng, 112, 126)
                } else {
                    vel(rng, 96, 112)
                },
            )
        })
        .collect()
}

/// Trois coups qui roulent vers `to`, à l'écart du kit.
fn roll_into(rng: &mut Rng, to: f64) -> Vec<Draft> {
    let every = f64::from(pick(rng, SNARE_ROLL_EVERY)) / 24.0;
    (1..=3)
        .rev()
        .map(|i| Draft::hit(to - f64::from(i) * every, vel(rng, 70 + 10 * (3 - i), 96 + 8 * (3 - i))))
        .filter(|n| n.step >= 0.0)
        .collect()
}

/// La mesure `b` (0 à 3) de la phrase de snare, qui commence au pas `at` ; `fill` pousse vers un remplissage.
pub fn bar(rng: &mut Rng, e: f64, b: usize, at: i32, fill: bool) -> Vec<Draft> {
    let lift = if fill { 1.5 } else { 1.0 };
    // Les comptes du kit comprennent ses roulements : les coups tirés en font les trois quarts.
    let wanted = 0.75 * SNARE_PER_BAR[b] * (0.5 + e) * lift + rng.next_f64() - 0.5;
    let n = count(clamp(round(wanted), 0.0, 8.0));
    let mut steps = OrderedSet::new();
    for _ in 0..40 {
        if steps.len() >= n {
            break;
        }
        steps.insert(pick(rng, SNARE_BARS[b]));
    }
    let mut out: Vec<Draft> = sorted(steps.as_slice())
        .into_iter()
        .map(|s| Draft::hit(f64::from(at + s), vel(rng, 96, 122)))
        .collect();
    // Les roulements du kit sont dans les mesures 2 et 4 de la phrase.
    if b % 2 == 1 && !out.is_empty() && chance(rng, 0.3 + 0.5 * e) {
        let to = out[out.len() - 1].step;
        out.extend(roll_into(rng, to).into_iter().filter(|n| n.step >= f64::from(at)));
    }
    sort_by_step(&mut out);
    out.dedup_by(|a, b| (a.step - b.step).abs() < 1e-9);
    out
}

/// La perc : un motif du kit, joué à chaque cellule, avec une chance qui monte avec l'Énergie.
pub fn perc(rng: &mut Rng, e: f64) -> Vec<Draft> {
    if !chance(rng, 0.3 + 0.6 * e) {
        return Vec::new();
    }
    let figure = PERC_FIGURES[pick_index(rng, &PERC_WEIGHTS).unwrap_or_default()];
    let notes: Vec<Draft> = figure
        .iter()
        .map(|&s| Draft::hit(f64::from(s), vel(rng, 88, 116)))
        .collect();
    (0..4)
        .flat_map(|c| {
            notes.iter().map(move |n| Draft {
                step: n.step + f64::from(c * CELL),
                ..*n
            })
        })
        .collect()
}

/// La snare de la boucle : la phrase de 4 mesures jouée deux fois, la dernière mesure tirée à nouveau en
/// remplissage.
pub fn snare(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let phrase: Vec<Vec<Draft>> = (0..4).map(|b| bar(rng, e, b, 16 * small(b), false)).collect();
    let fill = bar(rng, e, 3, 0, true);
    let mut out: Vec<Draft> = phrase.iter().flatten().copied().collect();
    out.extend(phrase[..3].iter().flatten().map(|n| Draft {
        step: n.step + 64.0,
        ..*n
    }));
    out.extend(fill.into_iter().map(|n| Draft {
        step: n.step + 112.0,
        ..n
    }));
    out
}
