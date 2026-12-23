//! Charleston de la trap 3 : une manière pour la boucle (0 noires, 1 croches, 2 dense), deux mesures types et la
//! variante de la 8e mesure, chacune avec ses roulements et ses charlestons ouvertes.

use tresi_core::convert::{int, position};
use tresi_core::num::round_half_up as round;
use tresi_core::rng::Rng;
use tresi_core::time::same_step;
use tresi_core::weights::{Weights, pick};

use super::super::weights::{HAT_ODD_V3, OPEN_V3, ROLL_LAND_V3, ROLL_TYPES_V3};
use crate::draft::Draft;
use crate::styles::common::{BARS, chance, vel};

/// La pente de force d'un roulement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ramp {
    Flat,
    Down,
    Up,
}

/// Un roulement dans une mesure.
#[derive(Clone, Copy, Debug)]
struct Roll {
    start: f64,
    span: f64,
    every: f64,
    ramp: Ramp,
}

/// Une mesure type : coups, roulements, ouvertes.
struct BarType {
    hats: Vec<i32>,
    rolls: Vec<Roll>,
    opens: Vec<i32>,
}

/// Roulements : pas entre deux coups et longueurs possibles de chaque type (`ROLLS_V3`).
const ROLL_KINDS: [(f64, &Weights); 4] = [
    (1.0 / 2.0, &[(1, 0.25), (2, 0.4), (3, 0.15), (4, 0.2)]),
    (2.0 / 3.0, &[(2, 0.75), (4, 0.25)]),
    (1.0 / 3.0, &[(1, 0.6), (2, 0.4)]),
    (1.0 / 4.0, &[(1, 1.0)]),
];

/// Les notes de charleston (les ouvertes portent `open`).
pub fn notes(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mode = pick(
        rng,
        &[(0, 0.05_f64.max(0.32 - 0.24 * e)), (1, 0.43), (2, 0.25 + 0.24 * e)],
    );
    let mut bar_type = || BarType {
        hats: hats(rng, e, mode),
        rolls: rolls(rng, e, mode),
        opens: opens(rng, e),
    };
    let types = [bar_type(), bar_type(), bar_type()];
    let mut out = Vec::new();
    for bar in 0..BARS {
        let t = &types[if bar == 7 { 2 } else { position(bar % 2) }];
        out.extend(bar_notes(rng, f64::from(bar * 16), t).into_iter().map(|(note, _)| note));
    }
    out
}

/// Les notes d'une mesure ; le booléen marque les coups de roulement.
/// Un coup de charleston, et s'il appartient à un roulement (un roulement protège ses coups des charlestons ouverts).
type Hit = (Draft, bool);

fn bar_notes(rng: &mut Rng, base: f64, t: &BarType) -> Vec<Hit> {
    let mut notes = grid(rng, base, &t.hats);
    for roll in &t.rolls {
        add_roll(rng, &mut notes, base, roll);
    }
    for &at in &t.opens {
        add_open(rng, &mut notes, base + f64::from(at));
    }
    notes
}

/// Les charlestons de la grille : temps forts, contretemps, doubles croches, du plus fort au plus doux.
fn grid(rng: &mut Rng, base: f64, hats: &[i32]) -> Vec<Hit> {
    hats.iter()
        .map(|&s| {
            let v = if s % 4 == 0 {
                vel(rng, 96, 108)
            } else if s % 2 == 0 {
                vel(rng, 86, 98)
            } else {
                vel(rng, 72, 88)
            };
            (Draft::hit(base + f64::from(s), v), false)
        })
        .collect()
}

/// Un roulement remplace les charlestons qu'il couvre.
fn add_roll(rng: &mut Rng, notes: &mut Vec<Hit>, base: f64, roll: &Roll) {
    let start = base + roll.start;
    let end = start + roll.span;
    notes.retain(|(n, _)| n.step < start || n.step >= end);
    let count = int(round(roll.span / roll.every));
    for i in 0..count {
        let x = if count > 1 {
            f64::from(i) / f64::from(count - 1)
        } else {
            0.0
        };
        let v = match roll.ramp {
            Ramp::Flat => vel(rng, 72, 86),
            Ramp::Down => int(round(98.0 - 42.0 * x)),
            Ramp::Up => int(round(56.0 + 42.0 * x)),
        };
        notes.push((Draft::hit(start + f64::from(i) * roll.every, v), true));
    }
}

/// Un charleston ouvert, sauf s'il tomberait dans un roulement (ou juste avant, à 0,01 pas près).
fn add_open(rng: &mut Rng, notes: &mut Vec<Hit>, step: f64) {
    if notes
        .iter()
        .any(|(n, roll)| *roll && n.step >= step - 0.01 && n.step < step + 2.0)
    {
        return;
    }
    notes.retain(|(n, _)| !same_step(n.step, step));
    let mut note = Draft::hit(step, vel(rng, 84, 98));
    note.open = true;
    notes.push((note, false));
}

fn hats(rng: &mut Rng, e: f64, mode: i32) -> Vec<i32> {
    (0..16)
        .filter(|&s| {
            let odd = if s % 2 == 1 { HAT_ODD_V3[position(s / 2)] } else { 0.0 };
            let p = match mode {
                0 if s % 4 == 0 => 0.95,
                0 if s % 2 == 0 => 0.12,
                0 => 0.0,
                1 if s % 2 == 0 => {
                    if s % 4 == 0 {
                        0.97
                    } else {
                        0.85
                    }
                }
                1 => odd * (0.15 + 0.3 * e),
                _ if s % 2 == 0 => 0.97,
                _ => odd * (0.6 + 0.8 * e),
            };
            chance(rng, p)
        })
        .collect()
}

fn rolls(rng: &mut Rng, e: f64, mode: i32) -> Vec<Roll> {
    let dense = mode == 2;
    let mut out = Vec::new();
    if chance(rng, if dense { 0.6 + 0.35 * e } else { 0.2 + 0.45 * e }) {
        out.push(roll(rng));
    }
    if chance(rng, if dense { 0.3 + 0.3 * e } else { 0.08 * e }) {
        let second = roll(rng);
        let overlaps = out
            .iter()
            .any(|r| second.start < r.start + r.span && r.start < second.start + second.span);
        if !overlaps {
            out.push(second);
        }
    }
    out
}

fn roll(rng: &mut Rng) -> Roll {
    let (every, spans) = ROLL_KINDS[position(pick(rng, ROLL_TYPES_V3))];
    let span = f64::from(pick(rng, spans));
    let land = f64::from(pick(rng, ROLL_LAND_V3));
    let r = rng.next_f64();
    let ramp = if r < 0.7 {
        Ramp::Flat
    } else if r < 0.95 {
        Ramp::Down
    } else {
        Ramp::Up
    };
    Roll {
        start: 0.0_f64.max(land - span),
        span: span.min(land),
        every,
        ramp,
    }
}

fn opens(rng: &mut Rng, e: f64) -> Vec<i32> {
    let mut places = Vec::new();
    if chance(rng, 0.85 + 0.1 * e) {
        places.push(pick(rng, OPEN_V3));
    }
    if chance(rng, 0.35 + 0.25 * e) {
        let s = pick(rng, OPEN_V3);
        if !places.contains(&s) {
            places.push(s);
        }
    }
    places
}
