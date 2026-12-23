//! Les sortes d'accord courantes, nommées, pour écrire une suite d'accords sans recopier des intervalles.

use super::dictionary::{Quality, dictionary};

/// Une sorte d'accord courante.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChordKind {
    /// Parfait majeur.
    Major,
    /// Parfait mineur.
    Minor,
    /// Diminué.
    Diminished,
    /// Augmenté.
    Augmented,
    /// Suspendu de seconde.
    Sus2,
    /// Suspendu de quarte.
    Sus4,
    /// Quinte seule.
    Power,
    /// Septième majeure.
    Major7,
    /// Mineur septième.
    Minor7,
    /// Septième de dominante.
    Dominant7,
    /// Demi-diminué.
    HalfDiminished7,
    /// Septième diminuée.
    Diminished7,
    /// Mineur à septième majeure.
    MinorMajor7,
    /// Neuvième majeure (septième majeure et neuvième).
    Major9,
    /// Mineur neuvième.
    Minor9,
    /// Neuvième de dominante.
    Dominant9,
    /// Majeur avec neuvième ajoutée.
    Add9,
    /// Mineur sixte.
    Minor6,
}

impl ChordKind {
    /// Ses intervalles depuis la fondamentale.
    #[must_use]
    pub const fn intervals(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 4, 7],
            Self::Minor => &[0, 3, 7],
            Self::Diminished => &[0, 3, 6],
            Self::Augmented => &[0, 4, 8],
            Self::Sus2 => &[0, 2, 7],
            Self::Sus4 => &[0, 5, 7],
            Self::Power => &[0, 7],
            Self::Major7 => &[0, 4, 7, 11],
            Self::Minor7 => &[0, 3, 7, 10],
            Self::Dominant7 => &[0, 4, 7, 10],
            Self::HalfDiminished7 => &[0, 3, 6, 10],
            Self::Diminished7 => &[0, 3, 6, 9],
            Self::MinorMajor7 => &[0, 3, 7, 11],
            Self::Major9 => &[0, 4, 7, 11, 14],
            Self::Minor9 => &[0, 3, 7, 10, 14],
            Self::Dominant9 => &[0, 4, 7, 10, 14],
            Self::Add9 => &[0, 4, 7, 14],
            Self::Minor6 => &[0, 3, 7, 9],
        }
    }

    /// Sa qualité dans le dictionnaire (toutes y sont, un test le vérifie).
    #[must_use]
    pub fn quality(self) -> Option<&'static Quality> {
        dictionary()
            .iter()
            .find(|quality| quality.intervals == self.intervals())
    }
}
