//! La fugue : un sujet exposé voix après voix, comme chez Bach.
//!
//! - la réponse réelle : le sujet transposé à la quinte supérieure ;
//! - la réponse tonale : au début du sujet, la tonique devient la dominante et la dominante devient la tonique (une
//!   quarte au-dessus), pour que la réponse reste dans la tonalité ; le reste est transposé à la quinte ;
//! - l'exposition : chaque voix entre à son tour, sujet, réponse, sujet, réponse ; la voix qui a fini continue en
//!   contre-sujet ;
//! - la strette : les entrées se chevauchent, la suivante commence avant la fin de la précédente.

use crate::pitch::{Pitch, PitchClass};

/// Le sujet transposé à la quinte supérieure ; rien si une note sort de 0 à 127.
#[must_use]
pub fn real_answer(subject: &[Pitch]) -> Option<Vec<Pitch>> {
    subject.iter().map(|p| p.transpose(7)).collect()
}

/// La réponse tonale du sujet dans la tonalité de `tonic` ; rien si une note sort de 0 à 127.
#[must_use]
pub fn tonal_answer(subject: &[Pitch], tonic: PitchClass) -> Option<Vec<Pitch>> {
    let dominant = tonic.transpose(7);
    let head = subject
        .iter()
        .take_while(|p| p.class() == tonic || p.class() == dominant)
        .count();
    subject
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let shift = if i < head && p.class() == dominant { 5 } else { 7 };
            p.transpose(shift)
        })
        .collect()
}

/// Une entrée de l'exposition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// La voix qui entre, dans l'ordre donné.
    pub voice: usize,
    /// Son début, en durées de sujet depuis le début de la fugue.
    pub start: usize,
    /// Vrai pour une réponse, faux pour le sujet.
    pub answer: bool,
}

/// L'exposition d'une fugue à `voices` voix : une entrée par voix, une durée de sujet après la précédente, sujet et
/// réponse en alternance.
#[must_use]
pub fn exposition(voices: usize) -> Vec<Entry> {
    (0..voices)
        .map(|v| Entry {
            voice: v,
            start: v,
            answer: v % 2 == 1,
        })
        .collect()
}

/// Les débuts (en pas) des entrées d'une strette de `voices` voix, chacune `delay` pas après la précédente ; une
/// strette se chevauche si `delay` est plus court que le sujet.
#[must_use]
pub fn stretto(voices: usize, delay: u32) -> Vec<u32> {
    (0..u32::try_from(voices).unwrap_or(0)).map(|v| v * delay).collect()
}
