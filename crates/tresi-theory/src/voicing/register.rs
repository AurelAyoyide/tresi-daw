//! Le registre de l'accompagnement : au-dessus de la basse quand elle joue, sous la mélodie quand elle joue.

use crate::pitch::{OCTAVE, Pitch};

/// Les notes ramenées entre `floor` et `ceiling` par octaves : une note trop grave monte, une note trop aiguë descend
/// tant qu'elle reste au-dessus du plancher. Une note qui en doublerait une autre est retirée ; si l'accord garderait
/// moins de deux notes, il reste tel quel (trié). Le résultat est trié.
#[must_use]
pub fn fit_register(notes: &[Pitch], floor: Option<Pitch>, ceiling: Option<Pitch>) -> Vec<Pitch> {
    let mut sorted = notes.to_vec();
    sorted.sort_unstable();
    if notes.is_empty() || (floor.is_none() && ceiling.is_none()) {
        return sorted;
    }
    let mut moved: Vec<Pitch> = notes.iter().map(|&note| fit_one(note, floor, ceiling)).collect();
    moved.sort_unstable();
    moved.dedup();
    if moved.len() >= notes.len().min(2) {
        moved
    } else {
        sorted
    }
}

fn fit_one(note: Pitch, floor: Option<Pitch>, ceiling: Option<Pitch>) -> Pitch {
    let octave = i32::from(OCTAVE);
    let mut value = note;
    while let Some(up) = floor.filter(|&f| value < f).and_then(|_| value.transpose(octave)) {
        value = up;
    }
    let lowest = floor.map_or(0, Pitch::value);
    while let Some(down) = ceiling.filter(|&c| value > c).and_then(|_| value.transpose(-octave)) {
        if down.value() < lowest {
            break;
        }
        value = down;
    }
    value
}
