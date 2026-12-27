//! Les refus de la théorie : une demande impossible, jamais une panique.

use std::fmt;

/// Pourquoi une demande de théorie est refusée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TheoryError {
    /// Une note hors de 0 à 127, ou une classe de hauteur hors de 0 à 11.
    InvalidPitch,
    /// Un registre dont la borne basse dépasse la borne haute.
    InvalidRange,
    /// Plus de voix que la conduite des voix n'en accepte, ou aucune.
    InvalidVoiceCount,
    /// L'accord ne tient pas dans le registre demandé.
    ChordDoesNotFit,
    /// Une mesure impossible, ou des groupes de temps qui ne la remplissent pas.
    InvalidMeter,
}

impl fmt::Display for TheoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidPitch => "Note invalide.",
            Self::InvalidRange => "Registre invalide.",
            Self::InvalidVoiceCount => "Nombre de voix invalide.",
            Self::ChordDoesNotFit => "L'accord ne tient pas dans ce registre.",
            Self::InvalidMeter => "Mesure invalide.",
        })
    }
}

impl std::error::Error for TheoryError {}
