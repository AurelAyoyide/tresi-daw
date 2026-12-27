//! Les renversements : quelle note de l'accord est à la basse.
//!
//! Fondamental (la fondamentale en bas), premier renversement (la tierce), deuxième (la quinte), troisième (la
//! septième). Un accord sur une autre basse s'écrit « C/E ». Un bassiste choisit souvent le renversement dont la basse
//! est la plus proche de la précédente : la ligne de basse marche par degrés au lieu de sauter.

use crate::chord::Chord;
use crate::pitch::{Pitch, PitchClass};

/// La note de l'accord placée à la basse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Inversion {
    /// La fondamentale.
    Root,
    /// La tierce.
    First,
    /// La quinte.
    Second,
    /// La septième.
    Third,
}

impl Inversion {
    /// Tous les renversements, du fondamental au troisième.
    pub const ALL: [Self; 4] = [Self::Root, Self::First, Self::Second, Self::Third];

    /// Le rang de la note de basse dans l'accord empilé en tierces (0 pour la fondamentale).
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Un accord sur une basse donnée, « C/E ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlashChord {
    /// L'accord.
    pub chord: Chord,
    /// La note de basse.
    pub bass: PitchClass,
}

/// La basse de `chord` dans le renversement `inversion`, ou rien si l'accord n'a pas cette note (le troisième
/// renversement d'un accord de trois sons).
#[must_use]
pub fn bass(chord: &Chord, inversion: Inversion) -> Option<PitchClass> {
    chord
        .intervals
        .get(inversion.index())
        .map(|&i| chord.root.transpose(i32::from(i)))
}

/// Le renversement de `chord` dont la basse est `note`, ou rien si `note` n'est ni sa fondamentale, ni sa tierce, ni
/// sa quinte, ni sa septième.
#[must_use]
pub fn inversion_of(chord: &Chord, note: PitchClass) -> Option<Inversion> {
    Inversion::ALL.into_iter().find(|&inv| bass(chord, inv) == Some(note))
}

/// Le renversement de `chord` et sa note de basse la plus proche de `previous` (à une quarte au plus). À distance
/// égale, le renversement le plus simple l'emporte (le fondamental d'abord).
#[must_use]
pub fn smoothest(previous: Pitch, chord: &Chord) -> Option<(Inversion, Pitch)> {
    Inversion::ALL
        .into_iter()
        .filter_map(|inv| {
            let class = bass(chord, inv)?;
            (-5..=6)
                .filter_map(|d| previous.transpose(d))
                .filter(|p| p.class() == class)
                .min_by_key(|p| p.distance(previous))
                .map(|p| (inv, p))
        })
        .min_by_key(|&(inv, p)| (p.distance(previous), inv.index()))
}
