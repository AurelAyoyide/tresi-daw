//! Les accords qui annoncent un autre accord que la tonique : on « tonicise » un instant l'accord visé.
//!
//! - la dominante secondaire : le V7 de l'accord visé (V7/ii, V7/IV, V7/V, V7/vi), une quinte au-dessus de lui ;
//! - la sensible secondaire : le °7 un demi-ton sous l'accord visé (vii°7/V) ;
//! - le ii–V : le ii7 puis le V7 de l'accord visé ; vers un accord mineur, le ii est demi-diminué (iiø7 – V7 – i).
//!
//! Un accord sans quinte juste (diminué, augmenté) ne se tonicise pas : il ne peut pas servir de tonique, même un
//! instant.

use super::{chord, has, is_minor};
use crate::chord::{Chord, ChordKind};

/// Vrai si `target` peut être visé : il a une quinte juste.
fn can_be_tonicized(target: &Chord) -> bool {
    has(target, 7)
}

/// Le V7 de `target`, ou rien si `target` n'a pas de quinte juste.
#[must_use]
pub fn secondary_dominant(target: &Chord) -> Option<Chord> {
    can_be_tonicized(target).then(|| chord(target.root.transpose(7), ChordKind::Dominant7))
}

/// Le °7 un demi-ton sous `target`, ou rien si `target` n'a pas de quinte juste.
#[must_use]
pub fn secondary_leading_tone(target: &Chord) -> Option<Chord> {
    can_be_tonicized(target).then(|| chord(target.root.transpose(-1), ChordKind::Diminished7))
}

/// Le ii7 et le V7 de `target` ; le ii est demi-diminué si `target` est mineur. Rien sans quinte juste.
#[must_use]
pub fn two_five(target: &Chord) -> Option<[Chord; 2]> {
    let five = secondary_dominant(target)?;
    let kind = if is_minor(target) {
        ChordKind::HalfDiminished7
    } else {
        ChordKind::Minor7
    };
    Some([chord(target.root.transpose(2), kind), five])
}
