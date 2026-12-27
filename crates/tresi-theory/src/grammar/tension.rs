//! La tension : combien un accord ou une note s'éloigne du repos, et comment une phrase la dose.
//!
//! - un accord : sa fonction (la tonique repose, la dominante appelle) plus ses frottements (chaque triton, chaque
//!   seconde mineure ou septième majeure entre deux de ses notes). Un accord hors de la gamme compte entre la
//!   sous-dominante et la dominante ;
//! - une note sur un accord : note de l'accord (stable), tension (9e, 11e, 13e qui colorent), note à éviter (un
//!   demi-ton au-dessus d'une note de l'accord, comme la 11e d'un accord majeur ; le ♭9 d'une dominante est permis),
//!   ou note hors de la gamme ;
//! - une phrase : la tension monte jusqu'aux deux tiers environ, puis retombe pour conclure.

use super::function::{Function, function};
use super::is_dominant;
use crate::chord::Chord;
use crate::pitch::{OCTAVE, PitchClass};
use crate::scale::Scale;

/// La tension de `chord` dans `scale` sur `tonic` : 0 pour un accord parfait de tonique, plus haut à mesure qu'il
/// s'éloigne du repos. L'échelle compare des accords entre eux ; elle n'a pas d'unité.
#[must_use]
pub fn chord_tension(scale: &Scale, tonic: PitchClass, chord: &Chord) -> u8 {
    let base = match function(scale, tonic, chord) {
        Some(Function::Tonic) => 0,
        Some(Function::Subdominant) => 2,
        Some(Function::Dominant) => 4,
        None => 3,
    };
    let classes: Vec<PitchClass> = chord.classes().iter().collect();
    let rubs: u8 = classes
        .iter()
        .enumerate()
        .flat_map(|(i, a)| classes[i + 1..].iter().map(move |b| a.interval_to(*b)))
        .map(|d| match d.min(OCTAVE - d) {
            1 => 1,
            6 => 2,
            _ => 0,
        })
        .sum();
    base + rubs
}

/// Le rôle d'une note sur un accord.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoteRole {
    /// Une note de l'accord : elle peut se tenir et conclure.
    ChordTone,
    /// Une note de la gamme qui colore l'accord (9e, 11e, 13e) : elle peut se tenir.
    Tension,
    /// Une note de la gamme un demi-ton au-dessus d'une note de l'accord : elle frotte, elle passe sans se tenir.
    Avoid,
    /// Une note hors de la gamme : chromatique, de passage ou d'approche.
    Outside,
}

/// Le rôle de `note` sur `chord` dans `scale` sur `tonic`.
#[must_use]
pub fn note_role(scale: &Scale, tonic: PitchClass, chord: &Chord, note: PitchClass) -> NoteRole {
    if chord.contains(note) {
        return NoteRole::ChordTone;
    }
    if !scale.classes(tonic).contains(note) {
        return NoteRole::Outside;
    }
    let flat_nine_of_dominant = is_dominant(chord) && chord.root.interval_to(note) == 1;
    if chord.contains(note.transpose(-1)) && !flat_nine_of_dominant {
        NoteRole::Avoid
    } else {
        NoteRole::Tension
    }
}

/// La tension voulue à chaque note ou accord d'une phrase de `len` éléments, de 0 à 100 : elle part de 0, monte
/// jusqu'à 100 vers les deux tiers, et retombe à 0 sur le dernier.
#[must_use]
pub fn phrase_arc(len: usize) -> Vec<u8> {
    match len {
        0 => Vec::new(),
        1 => vec![0],
        2 => vec![100, 0],
        _ => {
            let last = len - 1;
            let peak = (last * 2 + 1) / 3;
            (0..len)
                .map(|i| {
                    let value = if i <= peak {
                        100 * i / peak
                    } else {
                        100 * (last - i) / (last - peak)
                    };
                    u8::try_from(value).unwrap_or(100)
                })
                .collect()
        }
    }
}
