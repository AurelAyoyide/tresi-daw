//! 808 de la drill 3, mesurée sur les 808 de 46 morceaux de UK drill (`docs/mesures/JAYSTACKS.md`). Elle part aux
//! mêmes endroits que la drill 2, mais :
//! - elle ne part pas sur tous les kicks (83 % dans le kit) ;
//! - elle se coupe : une note tient deux temps au plus, le plus souvent, et laisse un silence ;
//! - elle passe parfois à l'octave du dessus ;
//! - ses rafales répètent la note, l'octave ou un autre degré, sans échelle qui redescend ;
//! - elle glisse vers le haut depuis sa propre note, en fin de cellule (99 % des glissés du kit montent).

use tresi_core::collections::OrderedMap;
use tresi_core::rng::Rng;
use tresi_core::weights::{pick, pick_index};

use super::bass::{Start, candidate_starts, keep_starts};
use super::weights::{BASS_MOVES_V3, SLIDE_AT_V3, SLIDE_UP_V3};
use crate::draft::Draft;
use crate::styles::common::{CELL, CELLS, chance, vel};
use crate::ticks::LOOP_STEPS;

/// Part des kicks (hors début de cellule) où la 808 ne part pas.
const KICK_WITHOUT_808: f64 = 0.17;
/// Une note tient au plus deux temps…
const HOLD: f64 = 8.0;
/// … sauf une fois sur sept environ, où elle tient une mesure.
const LONG_HOLD: (f64, f64) = (16.0, 0.15);
/// Une note sur vingt est un coup bref (2 pas).
const STAB: (f64, f64) = (2.0, 0.05);
/// Dans une rafale : la même note, puis l'octave (le reste : un autre degré).
const RUN_SAME: f64 = 0.42;
/// Voir [`RUN_SAME`].
const RUN_OCTAVE: f64 = 0.10;
/// La phrase change de note en cours de cellule (la fondamentale garde 58 % des notes dans le kit).
const MOVE: f64 = 0.18;
/// Hors rafale et hors début de cellule, la note passe à l'octave du dessus si le plafond le permet (19 % des notes
/// du kit sont à l'octave).
const OCTAVE: f64 = 0.45;
/// La dernière cellule part sur un autre degré.
const LAST_CELL_MOVE: f64 = 0.4;
/// La 808 ne monte pas à plus d'une octave au-dessus de sa fondamentale : plus haut, elle sort du grave (le kit monte
/// parfois plus haut, mais sur une 808 accordée plus bas).
const CEILING: i32 = 12;
/// Chances d'un premier puis d'un second glissé dans chaque cellule.
const SLIDES: [f64; 2] = [0.9, 0.3];

/// Les notes de 808.
pub fn notes(rng: &mut Rng, e: f64, root: i32, kicks: &[Draft]) -> Vec<Draft> {
    let starts = candidate_starts(rng, e, kicks);
    let kept: Vec<i32> = keep_starts(&starts)
        .into_iter()
        .filter(|&s| keeps(rng, s, &starts))
        .collect();
    let mut notes = pitches(rng, root, &starts, &kept);
    slides(rng, root, &mut notes);
    notes
}

/// Un départ seulement dû à un kick, hors début de cellule, saute parfois.
fn keeps(rng: &mut Rng, step: i32, starts: &OrderedMap<i32, Start>) -> bool {
    let start = starts.get(step).copied().unwrap_or_default();
    let kick_only = start.kick && start.glide.is_none();
    step % CELL == 0 || !kick_only || !chance(rng, KICK_WITHOUT_808)
}

/// Hauteur, longueur et force de chaque note.
fn pitches(rng: &mut Rng, root: i32, starts: &OrderedMap<i32, Start>, kept: &[i32]) -> Vec<Draft> {
    let mut phrase = root;
    let mut out = Vec::with_capacity(kept.len());
    for (i, &s) in kept.iter().enumerate() {
        let next = kept.get(i + 1).map_or(LOOP_STEPS, |&n| f64::from(n));
        let run = starts.get(s).is_some_and(|x| x.glide.is_some());
        let midi = if s % CELL == 0 {
            let moved = s / CELL == CELLS - 1 && chance(rng, LAST_CELL_MOVE);
            phrase = root + if moved { pick(rng, BASS_MOVES_V3) } else { 0 };
            phrase
        } else if run {
            run_note(rng, root, phrase)
        } else {
            if chance(rng, MOVE) {
                phrase = root + pick(rng, BASS_MOVES_V3);
            }
            lift(phrase + if chance(rng, OCTAVE) { 12 } else { 0 }, root)
        };
        let len = length(rng, next - f64::from(s));
        out.push(Draft::held(f64::from(s), len, midi, vel(rng, 100, 112)));
    }
    out
}

/// Une note de rafale : la note de la phrase, son octave, ou un autre degré.
fn run_note(rng: &mut Rng, root: i32, phrase: i32) -> i32 {
    let r = rng.next_f64();
    if r < RUN_SAME {
        phrase
    } else if r < RUN_SAME + RUN_OCTAVE {
        lift(phrase + 12, root)
    } else {
        root + pick(rng, BASS_MOVES_V3)
    }
}

/// `midi`, une octave plus bas s'il passe le plafond de la 808.
const fn lift(midi: i32, root: i32) -> i32 {
    if midi > root + CEILING { midi - 12 } else { midi }
}

/// La longueur d'une note qui a `room` pas avant la suivante.
fn length(rng: &mut Rng, room: f64) -> f64 {
    let hold = if chance(rng, LONG_HOLD.1) { LONG_HOLD.0 } else { HOLD };
    if room > STAB.0 && chance(rng, STAB.1) {
        STAB.0
    } else {
        room.min(hold)
    }
}

/// Les glissés : dans chaque cellule, une note de la fondamentale, en fin de cellule, monte depuis sa propre hauteur.
fn slides(rng: &mut Rng, root: i32, notes: &mut [Draft]) {
    for cell in 0..CELLS {
        for p in SLIDES {
            if !chance(rng, p) {
                continue;
            }
            let weights: Vec<f64> = notes.iter().map(|n| slide_weight(n, cell, root)).collect();
            if let Some(i) = pick_index(rng, &weights) {
                notes[i].glide_from = Some(notes[i].midi);
                notes[i].midi += pick(rng, SLIDE_UP_V3);
            }
        }
    }
}

/// Le poids d'une note pour porter un glissé de la cellule `cell` : celui de sa place dans la fin de cellule. Seule
/// la fondamentale glisse (un glissé monte d'une octave au plus et la 808 ne passe pas son plafond). Nul hors de la
/// fin de cellule ou si elle glisse déjà.
fn slide_weight(note: &Draft, cell: i32, root: i32) -> f64 {
    let at = note.step - f64::from(cell * CELL);
    if note.glide_from.is_some() || note.midi != root || !(0.0..f64::from(CELL)).contains(&at) {
        return 0.0;
    }
    SLIDE_AT_V3
        .iter()
        .rfind(|&&(from, _)| at >= f64::from(from))
        .map_or(0.0, |&(_, w)| w)
}
