//! Les accords de passage : un accord bref glissé entre deux accords pour que la basse marche.
//!
//! - le renversement de passage : quand la fondamentale monte d'une quarte (I → IV), le premier accord passe sur sa
//!   tierce (I – I/3 – IV) : la basse monte do, mi, fa au lieu de sauter ;
//! - le diminué chromatique : quand la fondamentale monte d'un ton (I → ii), un °7 sur le demi-ton entre les deux
//!   (I – ♯I°7 – ii) : la basse monte par demi-tons, comme en gospel et en soul.

use super::inversion::SlashChord;
use super::{chord, root_motion};
use crate::chord::{Chord, ChordKind};

/// `from` sur sa tierce, si la fondamentale monte d'une quarte de `from` à `to`.
#[must_use]
pub fn passing_inversion(from: &Chord, to: &Chord) -> Option<SlashChord> {
    let third = *from.intervals.get(1)?;
    (root_motion(from, to) == 5).then(|| SlashChord {
        chord: from.clone(),
        bass: from.root.transpose(i32::from(third)),
    })
}

/// Le °7 sur le demi-ton entre `from` et `to`, si la fondamentale monte d'un ton.
#[must_use]
pub fn passing_diminished(from: &Chord, to: &Chord) -> Option<Chord> {
    (root_motion(from, to) == 2).then(|| chord(from.root.transpose(1), ChordKind::Diminished7))
}
