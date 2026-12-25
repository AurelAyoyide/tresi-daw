//! Super trap 2 (`docs/rythmes/SUPER-TRAP.md`) : la super trap 1, corrigée d'après deux vidéos de recette
//! (« How to make supertrap type beat », 153 et 154 BPM) et ce que le kit DEMON DRUMS faisait sans que Tresi le joue.
//!
//! - **La hauteur des charlestons change** : le kit change de hauteur dans presque tous ses fichiers, la première
//!   vidéo à chaque coup, avec des roulements qui montent ou descendent. Chaque cellule tire sa hauteur, puis des
//!   coups s'en écartent et les roulements glissent.
//! - **Des coups graves** (la couche « LOW CUT HI HAT » du kit, plus grave et qui roule davantage) : une partie des
//!   coups des roulements descend d'une quinte à une octave.
//! - **Des croches simples** dans une boucle sur quatre, sans roulement (la seconde vidéo).
//! - **Peu de charlestons ouvertes** : de 0 à 3 par cellule (les vidéos n'en jouent qu'une toutes les 2 à 4 mesures,
//!   ou aucune), au lieu de 2 à 16.
//! - **Une seconde snare** sur un temps de la seconde mesure, une cellule sur deux (la première vidéo).
//!
//! Après l'écoute (« les roulements de charleston pas tout le temps dans les temps », « le roulement de snare pas
//! dans les temps avec les 808 », « trop répétitif », « des ouvertes pas conventionnelles ») : les roulements partent
//! d'une croche et retombent sur la suivante, la snare et la 808 ne roulent que vers une croche, la seconde moitié de
//! la boucle change la seconde mesure de ses cellules de charleston, et les ouvertes suivent une figure fixe.

use tresi_core::rng::Rng;
use tresi_core::time::ONE_SHOT_NOTE;

use tresi_core::convert::{count, small};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::weights::pick;

use super::hat::roll;
use super::weights::{HAT_ON, HAT_ROLL_EVERY};
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{chance, index, vel};

/// Les hauteurs de départ d'une cellule de charleston, en demi-tons autour de do 5 (choisies : le kit change de
/// hauteur sans qu'on ait mesuré de combien).
const BASES: [i32; 7] = [0, 0, 2, -2, 3, 5, -3];
/// Les écarts d'un coup à la hauteur de la cellule.
const MOVES: [i32; 6] = [-2, -1, 1, 2, 3, 5];

/// La hauteur de chaque coup d'une cellule : celle de la cellule, des coups qui s'en écartent, des roulements qui
/// glissent d'un demi-ton par coup et dont une partie descend d'une quinte à une octave ; une octave autour de do 5
/// au plus.
fn pitch(rng: &mut Rng, notes: &mut [Draft]) {
    let base = ONE_SHOT_NOTE + BASES[index(rng, BASES.len())];
    let slide = [0, 1, -1][index(rng, 3)];
    let low = chance(rng, 0.4);
    let mut run = 0;
    for i in 0..notes.len() {
        let rolled = i > 0 && notes[i].step - notes[i - 1].step < 0.99;
        run = if rolled { run + 1 } else { 0 };
        let midi = if rolled && low && run >= 2 {
            base - [7, 12][index(rng, 2)]
        } else if rolled {
            base + slide * run
        } else if chance(rng, 0.25) {
            base + MOVES[index(rng, MOVES.len())]
        } else {
            base
        };
        notes[i].midi = midi.clamp(ONE_SHOT_NOTE - 12, ONE_SHOT_NOTE + 12);
    }
}

/// Une mesure de charleston au pas `at` : comme au moteur 1, mais chaque roulement part d'une croche (un pas pair)
/// et dure une croche, parfois une noire, pour retomber sur une croche.
fn bar(rng: &mut Rng, e: f64, at: i32) -> Vec<Draft> {
    let rolls = count(clamp(round(0.2 + 1.6 * e + rng.next_f64()), 0.0, 4.0));
    let mut taken = [false; 16];
    let mut out = Vec::new();
    for _ in 0..rolls {
        let start = 2 * index(rng, 8);
        let span = if chance(rng, 0.2) { 4 } else { 2 };
        if start + span > 16 || taken[start..start + span].iter().any(|&t| t) {
            continue;
        }
        taken[start..start + span].fill(true);
        let every = f64::from(pick(rng, HAT_ROLL_EVERY).max(4)) / 24.0;
        out.extend(roll(rng, f64::from(at + small(start)), f64::from(small(span)), every));
    }
    for (s, &p) in HAT_ON.iter().enumerate() {
        if chance(rng, p) && !taken[s] {
            let v = if s % 2 == 0 {
                vel(rng, 100, 122)
            } else {
                vel(rng, 78, 104)
            };
            out.push(Draft::hit(f64::from(at + small(s)), v));
        }
    }
    sort_by_step(&mut out);
    out
}

/// Les charlestons d'une cellule : deux mesures, ou une fois sur quatre des croches simples ; puis leurs hauteurs.
pub fn hats(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut notes = if chance(rng, 0.25) {
        (0..16)
            .map(|i| Draft::hit(f64::from(2 * i), vel(rng, if i % 2 == 0 { 96 } else { 80 }, 112)))
            .collect()
    } else {
        let mut cell = bar(rng, e, 0);
        cell.extend(bar(rng, e, 16));
        cell
    };
    pitch(rng, &mut notes);
    notes
}

/// La même cellule de charleston, dont la seconde mesure est tirée à nouveau six fois sur dix : pour la seconde
/// moitié de la boucle.
pub fn answer(rng: &mut Rng, e: f64, cell: &[Draft]) -> Vec<Draft> {
    if !chance(rng, 0.6) {
        return cell.to_vec();
    }
    let mut out: Vec<Draft> = cell.iter().copied().filter(|n| n.step < 16.0).collect();
    let mut second = bar(rng, e, 16);
    pitch(rng, &mut second);
    out.extend(second);
    out
}

/// Retire les coups hors de la grille qui roulent vers un pas impair : un roulement ne retombe que sur une croche.
pub fn land_on_eighths(notes: &mut Vec<Draft>) {
    let grid: Vec<f64> = notes.iter().map(|n| n.step).filter(|s| s.fract() == 0.0).collect();
    notes.retain(|n| {
        n.step.fract() == 0.0
            || grid
                .iter()
                .find(|&&g| g > n.step)
                .is_some_and(|&g| (g / 2.0).fract() == 0.0)
    });
}

/// Les figures d'ouvertes d'une cellule, choisies une fois pour la boucle : aucune, une sur le contretemps du 2 ou
/// du 4 d'une mesure, ou une par mesure (les vidéos en jouent une toutes les 2 à 4 mesures, ou aucune).
const OPENS: [&[i32]; 5] = [&[], &[14], &[30], &[6, 22], &[14, 30]];

/// Les ouvertes d'une cellule : une figure fixe, la même à chaque cellule.
pub fn opens(rng: &mut Rng) -> Vec<Draft> {
    let figure = OPENS[index(rng, OPENS.len())];
    figure
        .iter()
        .map(|&s| Draft {
            open: true,
            ..Draft::hit(f64::from(s), vel(rng, 76, 104))
        })
        .collect()
}

/// La seconde snare, une cellule sur deux : un coup sur le 2 ou le 4 de la seconde mesure.
pub fn second(rng: &mut Rng) -> Vec<Draft> {
    if chance(rng, 0.5) {
        vec![Draft::hit(f64::from([20, 28][index(rng, 2)]), vel(rng, 84, 104))]
    } else {
        Vec::new()
    }
}
