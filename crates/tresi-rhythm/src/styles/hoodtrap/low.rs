//! Kick et 808 du hood trap : la 808 part avec chaque kick (une cellule sur dix, une double croche après), sur la
//! fondamentale, et tient jusqu'à la note suivante. Parfois, elle glisse vers le bas deux pas après une note.

use tresi_core::collections::OrderedSet;
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::pick;

use super::weights::KICK;
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{CELL, chance, index, sorted, vel};

/// Une cellule de deux mesures : kicks et notes de 808, en pas de la cellule.
pub struct Low {
    /// Les kicks, en pas de la cellule.
    pub kicks: Vec<i32>,
    /// La 808, déjà tenue, en pas de la cellule.
    pub bass: Vec<Draft>,
}

/// Les kicks d'une cellule : toujours sur le 1, de 2 à 11 en tout (5,9 en moyenne dans le kit).
fn kicks(rng: &mut Rng, e: f64) -> Vec<i32> {
    let n = count(clamp(round(1.5 + 6.0 * e + 2.0 * rng.next_f64()), 2.0, 11.0));
    let mut out: OrderedSet<i32> = [0].into_iter().collect();
    for _ in 0..80 {
        if out.len() >= n {
            break;
        }
        out.insert(pick(rng, KICK));
    }
    sorted(out.as_slice())
}

/// La cellule : les kicks, puis la 808 qui part avec eux.
pub fn cell(rk: &mut Rng, rb: &mut Rng, e: f64, root: i32) -> Low {
    let kicks = kicks(rk, e);
    // Mesuré : une cellule sur dix met toute sa 808 une double croche après le kick.
    let late = i32::from(chance(rb, 0.1));
    let mut bass: Vec<Draft> = kicks
        .iter()
        .map(|&s| {
            let v = if s % 16 == 0 {
                vel(rb, 108, 120)
            } else {
                vel(rb, 98, 112)
            };
            Draft::pitched(f64::from(s + late), root, v)
        })
        .collect();
    hold_until_next(&mut bass);
    // Mesuré : trois cellules sur dix glissent, deux fois vers l'octave du dessous, une fois d'un ton.
    if chance(rb, 0.3) {
        add_glide(rb, &mut bass, root);
    }
    Low { kicks, bass }
}

/// Chaque note tient jusqu'à la suivante, 12 pas au plus, sans sortir de la cellule.
fn hold_until_next(bass: &mut [Draft]) {
    let cell = f64::from(CELL);
    for i in 0..bass.len() {
        let next = bass.get(i + 1).map_or(cell, |n| n.step);
        bass[i].len = Some(1.0_f64.max((next - bass[i].step).min(12.0)));
    }
}

/// Une note qui glisse depuis la fondamentale, deux pas après une note qui a la place de la tenir.
pub(super) fn add_glide(rb: &mut Rng, bass: &mut Vec<Draft>, root: i32) {
    let free: Vec<usize> = (0..bass.len())
        .filter(|&i| bass[i].len.unwrap_or_default() >= 3.0)
        .collect();
    if free.is_empty() {
        return;
    }
    let i = free[index(rb, free.len())];
    let at = bass[i].step + 2.0;
    let len = (bass[i].len.unwrap_or_default() - 2.0).min(2.0);
    bass[i].len = Some(2.0);
    let to = if chance(rb, 2.0 / 3.0) { root - 12 } else { root - 2 };
    let mut glide = Draft::held(at, len, to, bass[i].v);
    glide.glide_from = Some(root);
    bass.push(glide);
    sort_by_step(bass);
}
