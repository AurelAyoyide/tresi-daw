//! Outils partagés par les tests.

#![allow(dead_code, reason = "chaque fichier de test n'utilise qu'une partie des outils")]

use tresi_theory::pitch::{Pitch, PitchClass};

/// La note MIDI `value`.
#[allow(
    clippy::missing_panics_doc,
    reason = "outil de test : une note invalide est une faute du test"
)]
#[must_use]
pub fn p(value: u8) -> Pitch {
    Pitch::new(value).expect("note de test valide")
}

/// La classe de hauteur `value`.
#[allow(
    clippy::missing_panics_doc,
    reason = "outil de test : une classe invalide est une faute du test"
)]
#[must_use]
pub fn pc(value: u8) -> PitchClass {
    PitchClass::new(value).expect("classe de test valide")
}

/// Les valeurs MIDI de `pitches`.
#[must_use]
pub fn values(pitches: &[Pitch]) -> Vec<u8> {
    pitches.iter().map(|p| p.value()).collect()
}
