//! Les erreurs du moteur de rythme ; leurs messages sont montrés tels quels à l'utilisateur.

use std::fmt;

/// Pourquoi un code ou une demande d'export est refusé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RhythmError {
    /// Le texte n'a pas la forme d'un code de rythme.
    InvalidCode,
    /// La version du code n'est pas (ou plus) lue par ce moteur.
    UnknownVersion,
    /// Graine au-delà de 2^53 − 1.
    InvalidSeed,
    /// Tempo hors de la plage du style.
    InvalidTempo {
        /// Nom du style dans le message (« drill », « boom bap »…).
        style: &'static str,
        /// Tempo minimum.
        min: u32,
        /// Tempo maximum.
        max: u32,
    },
    /// Énergie au-delà de 100.
    InvalidEnergy,
    /// Tonalité au-delà de 11.
    InvalidKey,
    /// Piste demandée inconnue de ce style, ou liste de pistes vide.
    UnknownTrack,
}

impl fmt::Display for RhythmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCode => f.write_str("Code de rythme invalide."),
            Self::UnknownVersion => f.write_str("Ce code vient d’une autre version du moteur de rythmique."),
            Self::InvalidSeed => f.write_str("Graine de rythme invalide."),
            Self::InvalidTempo { style, min, max } => write!(f, "Tempo de {style} invalide ({min} à {max})."),
            Self::InvalidEnergy => f.write_str("Énergie invalide (0 à 100)."),
            Self::InvalidKey => f.write_str("Tonalité invalide (0 à 11)."),
            Self::UnknownTrack => f.write_str("Piste de rythme inconnue."),
        }
    }
}

impl std::error::Error for RhythmError {}

#[cfg(test)]
mod tests {
    use super::RhythmError;

    #[test]
    fn messages_are_stable() {
        let tempo = RhythmError::InvalidTempo {
            style: "boom bap",
            min: 80,
            max: 100,
        };
        assert_eq!(tempo.to_string(), "Tempo de boom bap invalide (80 à 100).");
        assert_eq!(RhythmError::InvalidCode.to_string(), "Code de rythme invalide.");
    }
}
