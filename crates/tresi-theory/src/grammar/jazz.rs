//! L'harmonie du jazz moderne et de la musique de film.
//!
//! - l'accord et sa gamme (chord-scale) : la gamme qu'un soliste joue sur un accord ; le dorien sur m7, le
//!   mixolydien sur 7, le lydien sur maj7♯11, le locrien sur ø7, l'altéré sur 7alt, le demi-ton-ton sur °7 ;
//! - les accords en quartes (`McCoy` Tyner, Herbie Hancock) et l'accord de « So What » (Bill Evans) : trois quartes et
//!   une tierce majeure ;
//! - les triades de structure supérieure : une triade majeure posée sur le triton d'une dominante, qui sonne ses
//!   tensions (ré majeur sur do 7 : 9, ♯11, 13) ;
//! - le cycle de Coltrane (Giant Steps) : trois tonalités à une tierce majeure, chacune annoncée par sa dominante.

use super::{chord, has, is_dominant};
use crate::chord::{Chord, ChordKind};
use crate::pitch::{Pitch, PitchClass};
use crate::scale::ScaleId;

/// La gamme d'usage sur `chord`, ou rien si l'accord n'a pas d'usage établi.
#[must_use]
pub fn chord_scale(chord: &Chord) -> Option<ScaleId> {
    let (minor3, major3) = (has(chord, 3), has(chord, 4));
    let (flat5, sharp5) = (has(chord, 6), has(chord, 8));
    let (b7, maj7, dim7) = (has(chord, 10), has(chord, 11), has(chord, 9) && has(chord, 6) && minor3);
    let altered = chord.intervals.iter().any(|&i| matches!(i, 13 | 15 | 20));
    let sharp11 = chord.intervals.contains(&18);
    Some(match () {
        () if is_dominant(chord) && altered => ScaleId::Altered,
        () if is_dominant(chord) && sharp11 => ScaleId::LydianDominant,
        () if is_dominant(chord) => ScaleId::Mixolydian,
        () if dim7 => ScaleId::DiminishedWH,
        () if minor3 && flat5 && b7 => ScaleId::Locrian,
        () if minor3 && maj7 => ScaleId::MelodicMin,
        () if minor3 => ScaleId::Dorian,
        () if major3 && sharp5 => ScaleId::WholeTone,
        () if major3 && (sharp11 || (flat5 && maj7)) => ScaleId::Lydian,
        () if major3 => ScaleId::Major,
        () => return None,
    })
}

/// `voices` notes empilées en quartes justes depuis `low` ; rien si une note sort de 0 à 127.
#[must_use]
pub fn quartal(low: Pitch, voices: usize) -> Option<Vec<Pitch>> {
    (0..voices).map(|k| low.transpose(5 * i32::try_from(k).ok()?)).collect()
}

/// L'accord de « So What » depuis `low` : trois quartes justes et une tierce majeure (mi, la, ré, sol, si).
#[must_use]
pub fn so_what(low: Pitch) -> Option<[Pitch; 5]> {
    Some([
        low,
        low.transpose(5)?,
        low.transpose(10)?,
        low.transpose(15)?,
        low.transpose(19)?,
    ])
}

/// Une triade de structure supérieure sur une dominante.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UpperStructure {
    /// La triade majeure du II (ré sur do 7) : 9, ♯11, 13.
    Two,
    /// La triade majeure du ♭VI (la♭ sur do 7) : ♭13, fondamentale, ♯9.
    FlatSix,
    /// La triade majeure du VI (la sur do 7) : 13, ♭9, tierce.
    Six,
}

/// La triade `kind` à poser sur la dominante `dominant` ; rien si `dominant` n'est pas un accord de dominante.
#[must_use]
pub fn upper_structure(dominant: &Chord, kind: UpperStructure) -> Option<Chord> {
    let offset = match kind {
        UpperStructure::Two => 2,
        UpperStructure::FlatSix => 8,
        UpperStructure::Six => 9,
    };
    is_dominant(dominant).then(|| chord(dominant.root.transpose(offset), ChordKind::Major))
}

/// Le cycle de Coltrane vers `tonic` : I, V7 de ♭VI, ♭VI, V7 de III, III, V7, I (Giant Steps).
#[must_use]
pub fn coltrane_cycle(tonic: PitchClass) -> Vec<Chord> {
    [
        (0, ChordKind::Major7),
        (3, ChordKind::Dominant7),
        (8, ChordKind::Major7),
        (11, ChordKind::Dominant7),
        (4, ChordKind::Major7),
        (7, ChordKind::Dominant7),
        (0, ChordKind::Major7),
    ]
    .iter()
    .map(|&(d, kind)| chord(tonic.transpose(d), kind))
    .collect()
}
