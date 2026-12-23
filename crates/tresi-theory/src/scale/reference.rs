//! L'accord de référence d'une gamme : celui qu'on entend sur sa tonique.

/// Un accord de référence, posé sur la tonique d'une gamme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceChord {
    /// Accord parfait majeur.
    Major,
    /// Accord parfait mineur.
    Minor,
    /// Septième majeure.
    Major7,
    /// Mineur à septième majeure.
    MinorMajor7,
    /// Septième de dominante.
    Dominant7,
    /// Septième de dominante, quinte diminuée.
    Dominant7Flat5,
    /// Quinte augmentée.
    Augmented,
    /// Septième diminuée.
    Diminished7,
    /// Demi-diminué (mineur septième, quinte diminuée).
    HalfDiminished7,
    /// Suspendu de seconde.
    Sus2,
    /// Suspendu de quarte.
    Sus4,
}

impl ReferenceChord {
    /// Ses intervalles depuis la fondamentale.
    #[must_use]
    pub const fn intervals(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 4, 7],
            Self::Minor => &[0, 3, 7],
            Self::Major7 => &[0, 4, 7, 11],
            Self::MinorMajor7 => &[0, 3, 7, 11],
            Self::Dominant7 => &[0, 4, 7, 10],
            Self::Dominant7Flat5 => &[0, 4, 6, 10],
            Self::Augmented => &[0, 4, 8],
            Self::Diminished7 => &[0, 3, 6, 9],
            Self::HalfDiminished7 => &[0, 3, 6, 10],
            Self::Sus2 => &[0, 2, 7],
            Self::Sus4 => &[0, 5, 7],
        }
    }

    /// Vrai pour une septième de dominante, dont le triton est voulu.
    #[must_use]
    pub const fn is_dominant(self) -> bool {
        matches!(self, Self::Dominant7 | Self::Dominant7Flat5)
    }
}
