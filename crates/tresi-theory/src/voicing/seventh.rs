//! La résolution de la septième : quand un accord de septième mineure enchaîne une quarte plus haut (ii7 vers V, V7
//! vers I, une dominante secondaire), sa septième descend d'un degré vers une note du nouvel accord, comme en
//! harmonie classique et en jazz. Rien n'est ajouté ni retiré : une voix du nouvel accord change seulement d'octave.

use super::Range;
use crate::chord::Chord;
use crate::pitch::{Pitch, PitchClass};

const MINOR_SEVENTH: u8 = 10;
const FOURTH: u8 = 5;
const MAX_SPAN: u8 = 24;

/// La disposition `notes` du nouvel accord `chord`, avec la septième de `previous_chord` résolue si l'enchaînement
/// s'y prête et que la voix déplacée reste dans `range`, sans doubler une autre voix ni élargir l'accord au-delà de
/// deux octaves. Sinon, `notes` inchangé. Le résultat est trié.
#[must_use]
pub fn resolve_seventh(
    previous: &[Pitch],
    previous_chord: &Chord,
    chord: &Chord,
    notes: &[Pitch],
    range: Range,
) -> Vec<Pitch> {
    let unchanged = || notes.to_vec();
    if previous.is_empty() || notes.is_empty() || !resolves(previous_chord, chord) {
        return unchanged();
    }
    let seventh_class = previous_chord.root.transpose(i32::from(MINOR_SEVENTH));
    let Some(&seventh) = previous.iter().rev().find(|p| p.class() == seventh_class) else {
        return unchanged();
    };
    let targets: Vec<Pitch> = [-1, -2].iter().filter_map(|&d| seventh.transpose(d)).collect();
    if targets.iter().any(|t| notes.contains(t)) {
        return unchanged();
    }
    targets
        .into_iter()
        .find_map(|target| move_voice(notes, target, range))
        .unwrap_or_else(unchanged)
}

fn resolves(previous: &Chord, chord: &Chord) -> bool {
    previous.intervals.contains(&MINOR_SEVENTH) && previous.root.interval_to(chord.root) == FOURTH
}

fn move_voice(notes: &[Pitch], target: Pitch, range: Range) -> Option<Vec<Pitch>> {
    if !range.contains(target) {
        return None;
    }
    let class: PitchClass = target.class();
    let index = notes.iter().position(|n| n.class() == class)?;
    let mut moved: Vec<Pitch> = notes
        .iter()
        .enumerate()
        .map(|(i, &n)| if i == index { target } else { n })
        .collect();
    moved.sort_unstable();
    let distinct = moved.windows(2).all(|w| w[0] != w[1]);
    let span = moved.last()?.distance(*moved.first()?);
    (distinct && span <= MAX_SPAN).then_some(moved)
}
