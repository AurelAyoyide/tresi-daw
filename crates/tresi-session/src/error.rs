//! Les refus du modèle de session : une description incohérente, jamais une panique.

use std::fmt;

/// Pourquoi une partie de session est refusée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionError {
    /// Tempo hors de [`crate::groove::Tempo::MIN`] à [`crate::groove::Tempo::MAX`].
    InvalidTempo,
    /// Mesure inconnue (temps de 1 à 16, unité 2, 4 ou 8).
    InvalidMeter,
    /// Swing hors de 50 à 75 %.
    InvalidSwing,
    /// Boucle de 0 mesure, ou de plus de [`crate::groove::Groove::MAX_BARS`].
    InvalidLength,
    /// Énergie ou ambiance au-delà de 100.
    InvalidAmount,
    /// Un accord vide, hors de la boucle, ou qui chevauche le précédent.
    InvalidChord,
    /// Une note vide, hors de la boucle, ou de vélocité nulle.
    InvalidNote,
    /// Un nom de style vide ou qui n'est pas en minuscules ASCII.
    InvalidStyle,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidTempo => "Tempo invalide.",
            Self::InvalidMeter => "Mesure invalide.",
            Self::InvalidSwing => "Swing invalide.",
            Self::InvalidLength => "Longueur de boucle invalide.",
            Self::InvalidAmount => "Réglage invalide (de 0 à 100).",
            Self::InvalidChord => "Accord mal placé.",
            Self::InvalidNote => "Note invalide.",
            Self::InvalidStyle => "Style invalide.",
        })
    }
}

impl std::error::Error for SessionError {}
