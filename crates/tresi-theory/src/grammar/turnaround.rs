//! La relance de fin de boucle : les derniers temps de la boucle annoncent son premier accord, pour que la reprise
//! s'entende comme un retour et pas comme un recommencement.

use super::secondary::{secondary_dominant, two_five};
use super::substitution::tritone_substitute;
use crate::chord::Chord;

/// La façon de relancer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Turnaround {
    /// Le V7 du premier accord.
    Dominant,
    /// Le ii7 puis le V7 du premier accord.
    TwoFive,
    /// Le ♭II7 du premier accord : sa basse descend par demi-ton.
    Tritone,
}

/// Les accords qui relancent vers `first`, dans l'ordre ; rien si `first` ne peut pas être visé (pas de quinte juste).
#[must_use]
pub fn turnaround(kind: Turnaround, first: &Chord) -> Option<Vec<Chord>> {
    match kind {
        Turnaround::Dominant => secondary_dominant(first).map(|c| vec![c]),
        Turnaround::TwoFive => two_five(first).map(Vec::from),
        Turnaround::Tritone => secondary_dominant(first)
            .as_ref()
            .and_then(tritone_substitute)
            .map(|c| vec![c]),
    }
}
