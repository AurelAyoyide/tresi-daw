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

use tresi_core::rng::Rng;
use tresi_core::time::ONE_SHOT_NOTE;

use super::hat;
use crate::draft::Draft;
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

/// Les charlestons d'une cellule : celles du moteur 1, ou une fois sur quatre des croches simples ; puis leurs
/// hauteurs.
pub fn hats(rng: &mut Rng, e: f64) -> Vec<Draft> {
    let mut notes = if chance(rng, 0.25) {
        (0..16)
            .map(|i| Draft::hit(f64::from(2 * i), vel(rng, if i % 2 == 0 { 96 } else { 80 }, 112)))
            .collect()
    } else {
        hat::cell(rng, e)
    };
    pitch(rng, &mut notes);
    notes
}

/// Les ouvertes d'une cellule : de 0 à 3, sur les places de l'ouverte du kit.
pub fn opens(rng: &mut Rng) -> Vec<Draft> {
    let n = index(rng, 4);
    let mut steps: Vec<i32> = (0..n).map(|_| [6, 14, 22, 30, 10, 26][index(rng, 6)]).collect();
    steps.sort_unstable();
    steps.dedup();
    steps
        .into_iter()
        .map(|s| Draft {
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
