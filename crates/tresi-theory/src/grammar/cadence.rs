//! Les cadences : comment une phrase se conclut, d'après ses deux derniers accords.
//!
//! - parfaite : la dominante, avec la sensible, va sur la tonique (V → I, vii° → I) ; la conclusion la plus forte ;
//! - plagale : la sous-dominante va sur la tonique (IV → I, iv → i) ; le « amen » du gospel ;
//! - modale : la dominante sans sensible va sur la tonique (v → i, ♭VII → i) ; la conclusion des musiques en mineur
//!   naturel, de la drill à la trap ;
//! - rompue : la dominante va sur le vi au lieu de I ; l'oreille attend le repos et ne l'a pas ;
//! - demi-cadence : la phrase s'arrête sur la dominante ; elle appelle une suite.

use crate::chord::Chord;
use crate::pitch::PitchClass;
use crate::scale::Scale;

/// Une façon de conclure une phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cadence {
    /// V → I avec la sensible.
    Authentic,
    /// IV → I.
    Plagal,
    /// v → i ou ♭VII → i, sans sensible.
    Modal,
    /// V → vi.
    Deceptive,
    /// Fin sur V.
    Half,
}

/// La cadence que forment `before` puis `last` dans `scale` sur `tonic`, ou rien.
#[must_use]
pub fn cadence(scale: &Scale, tonic: PitchClass, before: &Chord, last: &Chord) -> Option<Cadence> {
    let from = tonic.interval_to(before.root);
    let to = tonic.interval_to(last.root);
    let leading_tone = before.contains(tonic.transpose(-1));
    match to {
        0 if leading_tone && matches!(from, 7 | 11) => Some(Cadence::Authentic),
        0 if from == 5 => Some(Cadence::Plagal),
        0 if matches!(from, 7 | 10) => Some(Cadence::Modal),
        7 => Some(Cadence::Half),
        _ if from == 7 && scale.degree_of(tonic, last.root) == Some(5) => Some(Cadence::Deceptive),
        _ => None,
    }
}
