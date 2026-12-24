//! Les cellules de 808 et de kick de la trap 3, écrites ensemble : la cellule A et ses variantes.

use tresi_core::collections::{OrderedMap, OrderedSet};
use tresi_core::convert::count;
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::rng::Rng;
use tresi_core::weights::{Weights, pick};

use super::super::weights::{BASS_WITH_KICK_V3, KICK_CELL_V3};
use super::profile::Bass808;
use crate::styles::common::{CLAP, chance, index, sorted};

/// Une cellule : départs de 808 (avec hauteurs) et kicks, en pas de la cellule (0 à 31).
pub struct Cell {
    pub bass: Vec<i32>,
    pub pitches: Vec<i32>,
    pub kicks: Vec<i32>,
}

/// Aucun pas de `set` à moins d'un pas de `s` (`farFrom`).
fn far_from(set: &[i32], s: i32) -> bool {
    !set.iter().any(|t| (t - s).abs() <= 1)
}

/// Jusqu'à `count` pas tirés, hors de `taken`, chacun accepté par `ok` (`pickSteps`).
fn pick_steps(
    rng: &mut Rng,
    weights: &Weights,
    count: usize,
    taken: &[i32],
    ok: impl Fn(i32, &OrderedSet<i32>) -> bool,
) -> OrderedSet<i32> {
    let mut out = OrderedSet::new();
    for _ in 0..80 {
        if out.len() >= count {
            break;
        }
        let s = pick(rng, weights);
        if taken.contains(&s) || out.contains(s) || !ok(s, &out) {
            continue;
        }
        out.insert(s);
    }
    out
}

/// La cellule A : la 808 d'abord, puis les kicks qui la doublent, puis les kicks seuls.
pub fn cell(rk: &mut Rng, rb: &mut Rng, e: f64, profile: &Bass808) -> Cell {
    let mut bass: OrderedSet<i32> = [0].into_iter().collect();
    let n_bass = profile.extra_starts(rb, e);
    let first = bass.as_slice().to_vec();
    for &s in pick_steps(rb, profile.steps, n_bass, &first, |s, _| far_from(&first, s)).as_slice() {
        bass.insert(s);
    }
    let mut kicks: OrderedSet<i32> = [0].into_iter().collect();
    for &s in bass.as_slice() {
        if s != 0 && s % 16 != CLAP && chance(rk, BASS_WITH_KICK_V3) {
            kicks.insert(s);
        }
    }
    let n_kick = count(clamp(
        round(profile.kick_base + 2.6 * e + 0.8 * rk.next_f64()),
        0.0,
        5.0,
    ));
    let taken = kicks.as_slice().to_vec();
    let ok = |s: i32, out: &OrderedSet<i32>| s % 16 != CLAP && far_from(&taken, s) && far_from(out.as_slice(), s);
    for &s in pick_steps(rk, KICK_CELL_V3, n_kick, &taken, ok).as_slice() {
        kicks.insert(s);
    }
    let starts = sorted(bass.as_slice());
    let pitches = (0..starts.len())
        .map(|i| if i == 0 { 0 } else { pick(rb, profile.intervals) })
        .collect();
    Cell {
        bass: starts,
        pitches,
        kicks: sorted(kicks.as_slice()),
    }
}

/// La variante : on déplace ou on retire une note de 808, on change un kick, parfois une hauteur.
pub fn mutate(rk: &mut Rng, rb: &mut Rng, e: f64, cell: &Cell, profile: &Bass808) -> Cell {
    let mut bass: OrderedMap<i32, i32> = OrderedMap::new();
    for (&s, &p) in cell.bass.iter().zip(&cell.pitches) {
        bass.insert(s, p);
    }
    let mut kicks: OrderedSet<i32> = cell.kicks.iter().copied().collect();
    remove_bass(rk, rb, cell, &mut bass, &mut kicks);
    if chance(rb, 0.7) {
        add_bass(rk, rb, &mut bass, &mut kicks, profile);
    }
    if chance(rk, 0.6) {
        change_kick(rk, &bass, &mut kicks);
    }
    if bass.len() > 1 && chance(rb, 0.3 + 0.3 * e) {
        let keys: Vec<i32> = bass.keys().filter(|&s| s != 0).collect();
        let s = keys[index(rb, keys.len())];
        bass.insert(s, pick(rb, profile.intervals));
    }
    let mut starts: Vec<i32> = bass.keys().collect();
    starts.sort_unstable();
    let pitches = starts
        .iter()
        .map(|&s| bass.get(s).copied().unwrap_or_default())
        .collect();
    Cell {
        bass: starts,
        pitches,
        kicks: sorted(kicks.as_slice()),
    }
}

/// Une note de 808 hors du 1 s'en va, parfois avec son kick.
fn remove_bass(rk: &mut Rng, rb: &mut Rng, cell: &Cell, bass: &mut OrderedMap<i32, i32>, kicks: &mut OrderedSet<i32>) {
    let movable: Vec<i32> = cell.bass.iter().copied().filter(|&s| s != 0).collect();
    if !movable.is_empty() && chance(rb, 0.55) {
        let gone = movable[index(rb, movable.len())];
        bass.remove(gone);
        if chance(rk, 0.5) {
            kicks.remove(gone);
        }
    }
}

/// Une note de 808 arrive loin des autres, parfois doublée d'un kick (jamais sur le clap).
fn add_bass(
    rk: &mut Rng,
    rb: &mut Rng,
    bass: &mut OrderedMap<i32, i32>,
    kicks: &mut OrderedSet<i32>,
    profile: &Bass808,
) {
    let keys: Vec<i32> = bass.keys().collect();
    for &s in pick_steps(rb, profile.steps, 1, &keys, |s, _| far_from(&keys, s)).as_slice() {
        bass.insert(s, pick(rb, profile.intervals));
        if s % 16 != CLAP && chance(rk, BASS_WITH_KICK_V3) {
            kicks.insert(s);
        }
    }
}

/// Un kick sans 808 s'en va, un autre arrive.
fn change_kick(rk: &mut Rng, bass: &OrderedMap<i32, i32>, kicks: &mut OrderedSet<i32>) {
    let extra: Vec<i32> = kicks
        .as_slice()
        .iter()
        .copied()
        .filter(|&s| s != 0 && !bass.contains_key(s))
        .collect();
    if !extra.is_empty() {
        kicks.remove(extra[index(rk, extra.len())]);
    }
    let taken = kicks.as_slice().to_vec();
    for &s in pick_steps(rk, KICK_CELL_V3, 1, &taken, |s, _| {
        s % 16 != CLAP && far_from(&taken, s)
    })
    .as_slice()
    {
        kicks.insert(s);
    }
}
