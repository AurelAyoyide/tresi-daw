//! Kick et 808 de la super trap. La 808 part sur le 1, puis sur les places du kit (5 notes par cellule en médiane),
//! reste sur la fondamentale jusqu'au pas 24, puis monte à l'octave ou à la quinte. Ses notes sont courtes : elles
//! s'arrêtent avant la suivante (durée médiane 2 pas). Pas de glissé (3 % de notes qui se chevauchent dans le kit).
//! Le kit n'a pas de kick : le moteur en met un sous chaque départ de 808 hors du clap, une supposition.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::{BASS_STEPS, EARLY, LATE};
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, CLAP, chance, index, sorted, vel};

/// Les notes de 808 d'une cellule de deux mesures, sans leur longueur ; quatre fois sur dix, un bégaiement.
pub fn cell(rb: &mut Rng, e: f64, root: i32) -> Vec<Draft> {
    let mut bass = starts(rb, e, root);
    if chance(rb, 0.4) {
        stutter(rb, &mut bass);
    }
    bass
}

/// Deux notes en triolet de doubles croches juste avant une note du milieu ou de la fin de la cellule : dans le kit,
/// 12 % des notes de 808 sont hors de la grille et 18 % sont suivies d'une note à moins de deux pas.
fn stutter(rb: &mut Rng, bass: &mut Vec<Draft>) {
    let late: Vec<usize> = (0..bass.len()).filter(|&i| bass[i].step >= 8.0).collect();
    if late.is_empty() {
        return;
    }
    let to = bass[late[index(rb, late.len())]];
    for k in [2.0, 1.0] {
        bass.push(Draft::pitched(to.step - k / 3.0, to.midi, vel(rb, 84, 108)));
    }
    sort_by_step(bass);
}

/// Les départs de la cellule, sur la grille.
fn starts(rb: &mut Rng, e: f64, root: i32) -> Vec<Draft> {
    let n = count(clamp(round(3.0 + 4.0 * e + 2.0 * rb.next_f64()), 2.0, 9.0));
    let mut steps: OrderedSet<i32> = [0].into_iter().collect();
    for _ in 0..80 {
        if steps.len() >= n {
            break;
        }
        steps.insert(pick(rb, BASS_STEPS));
    }
    sorted(steps.as_slice())
        .into_iter()
        .map(|s| {
            let interval = match s {
                0 => 0,
                ..24 => pick(rb, EARLY),
                _ => pick(rb, LATE),
            };
            let v = if s % 16 == 0 {
                vel(rb, 118, 127)
            } else {
                vel(rb, 100, 124)
            };
            Draft::pitched(f64::from(s), root + interval, v)
        })
        .collect()
}

/// La durée d'une note selon l'écart à la suivante, comme dans le kit : un tiers d'un pas seul, un pas de moins
/// jusqu'à 3, la noire entière, deux pas de moins de 5 à 7, toute la place à partir de 8 (8 pas au plus).
fn length(gap: f64) -> f64 {
    match gap {
        g if g <= 1.0 => g / 3.0,
        g if g < 4.0 => g - 1.0,
        g if g < 5.0 => g,
        g if g < 8.0 => g - 2.0,
        _ => 8.0,
    }
}

/// Donne à chaque note sa durée, sans sortir de la cellule. Quatre notes sur dix sont coupées à deux pas : dans le
/// kit, le premier quartile des durées est de deux pas quel que soit l'écart à la note suivante.
pub fn hold(rb: &mut Rng, bass: &mut [Draft]) {
    let end = f64::from(CELL);
    for i in 0..bass.len() {
        let next = bass.get(i + 1).map_or(end, |n| n.step);
        let full = length(next - bass[i].step);
        bass[i].len = Some(if chance(rb, 0.4) { full.min(2.0) } else { full });
    }
}

/// Les kicks : un sous chaque départ de 808 sur la grille, jamais sur le clap.
pub fn kicks(rk: &mut Rng, bass: &[Draft]) -> Vec<Draft> {
    bass.iter()
        .filter(|n| n.step.fract() == 0.0 && (n.step % 16.0 - f64::from(CLAP)).abs() > f64::EPSILON)
        .map(|n| {
            let v = if n.step % 16.0 == 0.0 {
                vel(rk, 114, 127)
            } else {
                vel(rk, 100, 118)
            };
            Draft::hit(n.step, v)
        })
        .collect()
}
