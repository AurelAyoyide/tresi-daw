//! Snare du hood trap : pas de contretemps fixe. Des accents sur le 1 et sur le pas 28 de chaque cellule, d'autres
//! surtout avec le kick, des notes fantômes autour, et des roulements en triples croches qui tombent sur un accent.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::roll;
use super::weights::{ACCENT, GHOST};
use crate::draft::Draft;
use crate::styles::common::{chance, index, sorted, vel};

/// Pas toujours accentués : le 1 de la cellule et le 4 de sa 2e mesure (10 cellules sur 10 dans le kit).
const FIXED: [i32; 2] = [0, 28];

/// Les accents : les fixes, puis assez d'autres pour en avoir de 3 à 9 en tout (au moins les fixes) ; un pas où joue
/// un kick compte trois fois plus (le kit met un accent sur un kick une fois sur deux).
fn accents(rng: &mut Rng, e: f64, kicks: &[i32], fixed: &[i32]) -> Vec<i32> {
    let n = count(clamp(round(1.0 + 4.0 * e + 2.0 * rng.next_f64()), 1.0, 7.0));
    let table: Vec<(i32, f64)> = ACCENT
        .iter()
        .map(|&(s, w)| (s, if kicks.contains(&s) { 3.0 * w } else { w }))
        .collect();
    let mut out: OrderedSet<i32> = fixed.iter().copied().collect();
    for _ in 0..80 {
        if out.len() >= n + FIXED.len() {
            break;
        }
        out.insert(pick(rng, &table));
    }
    sorted(out.as_slice())
}

/// Les notes fantômes : de 0 à 9, jamais sur un accent.
fn ghosts(rng: &mut Rng, e: f64, accents: &[i32]) -> Vec<Draft> {
    let n = count(clamp(round(rng.next_f64() * (2.0 + 12.0 * e)), 0.0, 9.0));
    let mut steps = OrderedSet::new();
    for _ in 0..80 {
        if steps.len() >= n {
            break;
        }
        let s = pick(rng, GHOST);
        if !accents.contains(&s) {
            steps.insert(s);
        }
    }
    let steps = sorted(steps.as_slice());
    steps
        .iter()
        .map(|&s| Draft::hit(f64::from(s), vel(rng, 30, 110)))
        .collect()
}

/// Un roulement de quatre triples croches sur les deux pas avant un accent ; il remplace ce qui s'y trouvait.
pub fn roll_into(rng: &mut Rng, notes: &mut Vec<Draft>, at: i32) {
    let (start, end) = (f64::from(at - 2), f64::from(at));
    notes.retain(|n| n.step < start || n.step >= end);
    notes.extend(roll::hits(rng, start, 2.0, 0.5));
}

/// La snare d'une cellule, en pas de la cellule.
pub fn cell(rng: &mut Rng, e: f64, kicks: &[i32]) -> Vec<Draft> {
    cell_with(rng, e, kicks, &FIXED)
}

/// La snare d'une cellule, avec ces accents toujours joués.
pub fn cell_with(rng: &mut Rng, e: f64, kicks: &[i32], fixed: &[i32]) -> Vec<Draft> {
    let accents = accents(rng, e, kicks, fixed);
    let mut notes: Vec<Draft> = accents
        .iter()
        .map(|&s| Draft::hit(f64::from(s), vel(rng, 116, 127)))
        .collect();
    notes.extend(ghosts(rng, e, &accents));
    // Mesuré : 0,7 roulement par cellule (aucun dans la moitié des cellules, deux dans une sur cinq).
    let landings: Vec<i32> = accents.iter().copied().filter(|&s| s >= 2).collect();
    let p = 0.2 + 0.6 * e;
    let rolls = if chance(rng, p) {
        1 + usize::from(chance(rng, 0.4))
    } else {
        0
    };
    for _ in 0..rolls {
        let at = landings[index(rng, landings.len())];
        roll_into(rng, &mut notes, at);
    }
    notes
}
