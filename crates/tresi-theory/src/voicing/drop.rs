//! Les dispositions de pianiste et de guitariste.
//!
//! - drop 2 : un accord serré dont la deuxième voix en partant du haut descend d'une octave ; l'accord s'ouvre, la
//!   mélodie reste en haut (soul, R&B, jazz) ;
//! - drop 3 : la troisième voix en partant du haut descend d'une octave (les accords de guitare jazz) ;
//! - shell : la fondamentale, la tierce et la septième seules, les trois notes qui disent l'accord (jazz, trap sombre).

use crate::chord::Chord;
use crate::pitch::{OCTAVE, Pitch, PitchClass};

/// `close` (une disposition serrée) avec sa voix `from_top` (1 pour la plus haute) descendue d'une octave, triée.
/// `close` inchangé (trié) s'il a trop peu de voix ou si la note sortirait de 0 à 127.
fn drop_voice(close: &[Pitch], from_top: usize) -> Vec<Pitch> {
    let mut notes = close.to_vec();
    notes.sort_unstable();
    if notes.len() > from_top
        && let Some(index) = notes.len().checked_sub(from_top)
        && let Some(lower) = notes[index].transpose(-i32::from(OCTAVE))
    {
        notes[index] = lower;
        notes.sort_unstable();
    }
    notes
}

/// Le drop 2 de `close` ; il faut au moins trois voix.
#[must_use]
pub fn drop2(close: &[Pitch]) -> Vec<Pitch> {
    drop_voice(close, 2)
}

/// Le drop 3 de `close` ; il faut au moins quatre voix.
#[must_use]
pub fn drop3(close: &[Pitch]) -> Vec<Pitch> {
    drop_voice(close, 3)
}

/// La fondamentale, la tierce et la septième de `chord`, ou rien s'il n'a pas de tierce ou pas de septième (la sixte
/// d'un °7 compte comme septième).
#[must_use]
pub fn shell(chord: &Chord) -> Option<[PitchClass; 3]> {
    let find = |wanted: &[u8]| chord.intervals.iter().copied().find(|i| wanted.contains(&(i % OCTAVE)));
    let third = find(&[3, 4])?;
    let seventh = find(&[9, 10, 11]).filter(|&s| s != 9 || chord.intervals.contains(&6))?;
    let at = |i: u8| chord.root.transpose(i32::from(i));
    Some([chord.root, at(third), at(seventh)])
}
