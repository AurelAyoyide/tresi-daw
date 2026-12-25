//! Charlestons de la super trap : chaque mesure tire ses roulements (sextolets et triolets de doubles croches surtout,
//! d'un ou deux pas), puis remplit le reste de la grille selon les chances du kit. Les ouvertes vont sur leur piste.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::{count, int, small};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::{HAT_ON, HAT_ROLL_EVERY, HAT_ROLL_SPAN, OPEN};
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{chance, index, sorted, vel};

/// Les coups d'un roulement de `span` pas à partir de `start`, un tous les `every` pas : la force monte, ou reste
/// plate (une convention, le kit ne la mesure pas).
pub(super) fn roll(rng: &mut Rng, start: f64, span: f64, every: f64) -> Vec<Draft> {
    let n = int(round(span / every));
    let rising = chance(rng, 0.5);
    let flat = vel(rng, 84, 104);
    (0..n)
        .map(|i| {
            let x = f64::from(i) / f64::from((n - 1).max(1));
            let v = if rising { int(round(60.0 + 55.0 * x)) } else { flat };
            Draft::hit(start + f64::from(i) * every, v)
        })
        .collect()
}

/// Une mesure de charleston qui commence au pas `at`.
fn bar(rng: &mut Rng, e: f64, at: i32) -> Vec<Draft> {
    // Le kit roule sur 43 % de ses écarts (médiane) : un roulement par mesure en moyenne à l'Énergie 50.
    let rolls = count(clamp(round(0.2 + 1.6 * e + rng.next_f64()), 0.0, 4.0));
    let mut taken = [false; 16];
    let mut out = Vec::new();
    for _ in 0..rolls {
        let start = index(rng, 16);
        let span = count(f64::from(pick(rng, HAT_ROLL_SPAN)));
        if start + span > 16 || taken[start..start + span].iter().any(|&t| t) {
            continue;
        }
        taken[start..start + span].fill(true);
        let every = f64::from(pick(rng, HAT_ROLL_EVERY)) / 24.0;
        out.extend(roll(rng, f64::from(at + small(start)), f64::from(small(span)), every));
    }
    for (s, &p) in HAT_ON.iter().enumerate() {
        let on = chance(rng, p);
        if on && !taken[s] {
            let step = f64::from(at + small(s));
            let v = if s % 2 == 0 {
                vel(rng, 100, 122)
            } else {
                vel(rng, 78, 104)
            };
            out.push(Draft::hit(step, v));
        }
    }
    sort_by_step(&mut out);
    out
}

/// Les charlestons fermées d'une cellule de deux mesures.
pub fn cell(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut out = bar(rng, e, 0);
    out.extend(bar(rng, e, 16));
    out
}

/// Les ouvertes d'une cellule : de 2 à 16 (le kit en joue 5,75 par mesure en médiane, sur 4 fichiers seulement), aux
/// places du kit, dans l'une ou l'autre mesure.
pub fn opens(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let n = count(clamp(round(2.0 + 10.0 * e + 4.0 * rng.next_f64()), 2.0, 16.0));
    let mut steps = OrderedSet::new();
    for _ in 0..80 {
        if steps.len() >= n {
            break;
        }
        let bar = if chance(rng, 0.5) { 0 } else { 16 };
        steps.insert(bar + pick(rng, OPEN));
    }
    sorted(steps.as_slice())
        .into_iter()
        .map(|s| Draft {
            open: true,
            ..Draft::hit(f64::from(s), vel(rng, 76, 108))
        })
        .collect()
}
