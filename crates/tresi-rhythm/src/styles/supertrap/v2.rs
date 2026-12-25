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
//! d'une croche et retombent sur la suivante, la snare et la 808 roulent sur la croche qui précède une croche, la seconde moitié de
//! la boucle change la seconde mesure de ses cellules de charleston, et les ouvertes suivent une figure fixe.

use tresi_core::rng::Rng;
use tresi_core::time::ONE_SHOT_NOTE;

use tresi_core::convert::{int, small};
use tresi_core::num::round_half_up as round;

use super::hat::roll;
use super::weights::HAT_ON;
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

/// Une mesure de charleston au pas `at` : la grille du kit, et au plus un roulement (un peu plus souvent avec
/// l'Énergie), qui part d'une croche et dure une croche, en triples croches, en triolets de triples croches ou en
/// triolets de doubles croches (« trop de roulements », « trop longs », « de la pagaille » à l'écoute).
fn bar(rng: &mut Rng, e: f64, at: i32) -> Vec<Draft> {
    let mut taken = [false; 16];
    let mut out = Vec::new();
    if chance(rng, 0.2 + 0.4 * e) {
        let start = 2 * index(rng, 8);
        taken[start..start + 2].fill(true);
        let every = [0.5, 0.5, 0.5, 1.0 / 3.0, 1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0][index(rng, 7)];
        out.extend(roll(rng, f64::from(at + small(start)), 2.0, every));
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

/// Refait les roulements d'une piste pour qu'ils partent d'une croche et retombent sur la suivante : chaque groupe
/// de coups hors de la grille est remplacé par un roulement sur la croche qui précède la note où il retombait, si
/// cette note est sur une croche ; sinon il est retiré. `every` est l'écart des coups du nouveau roulement. Les coups
/// forts isolés sur un contretemps de double croche reculent d'une double croche, et deux coups au même pas n'en
/// font plus qu'un. Au plus `most` roulements : les suivants sont retirés.
pub fn tidy(notes: &mut Vec<Draft>, every: f64, roll_v: i32, most: usize) {
    let mut out: Vec<Draft> = Vec::new();
    let mut made = 0;
    for (i, n) in notes.iter().enumerate() {
        if n.step.fract() != 0.0 {
            continue;
        }
        let before_off = i > 0 && notes[i - 1].step.fract() != 0.0;
        let mut kept = *n;
        let odd = (n.step % 2.0 - 1.0).abs() < 1e-9;
        let alone = !notes
            .iter()
            .any(|m| m.step.fract() == 0.0 && ((m.step - n.step).abs() - 1.0).abs() < 1e-9);
        if odd && alone && n.v >= 90 {
            kept.step -= 1.0;
        }
        if before_off && !odd && made < most {
            made += 1;
            for k in 0..int(round(2.0 / every)) {
                out.push(Draft {
                    step: n.step - 2.0 + f64::from(k) * every,
                    v: roll_v + 6 * k,
                    ..*n
                });
            }
        }
        out.push(kept);
    }
    sort_by_step(&mut out);
    out.dedup_by(|a, b| (a.step - b.step).abs() < 1e-9);
    *notes = out;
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
