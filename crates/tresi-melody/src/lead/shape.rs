//! Le dessin d'une phrase : son contour, son étendue, son registre et sa fin.

/// Le dessin d'une phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contour {
    /// Monte puis redescend.
    Arch,
    /// Monte.
    Ascending,
    /// Descend.
    Descending,
    /// Descend puis remonte.
    Valley,
    /// Ondule.
    Wave,
}

impl Contour {
    /// Tous les dessins.
    pub const ALL: [Self; 5] = [Self::Arch, Self::Ascending, Self::Descending, Self::Valley, Self::Wave];

    /// La hauteur visée à la position `t` (de 0 à 1) de la phrase, de −1 à 1.
    #[must_use]
    pub fn at(self, t: f64) -> f64 {
        use std::f64::consts::PI;
        match self {
            Self::Ascending => -0.8 + 1.6 * t,
            Self::Descending => 0.8 - 1.6 * t,
            Self::Valley => 0.6 - 1.4 * (PI * t).sin(),
            Self::Wave => 0.75 * (2.0 * PI * t).sin(),
            Self::Arch => -0.6 + 1.4 * (PI * t).sin(),
        }
    }
}

/// Comment une phrase se termine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence {
    /// Sur une note de l'accord autre que la tonique et la fondamentale : la phrase appelle une suite.
    Open,
    /// Sur la tonique, ou la fondamentale si l'accord n'a pas la tonique : la phrase se pose.
    Close,
}

/// Ce qui guide les hauteurs d'une phrase.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// Le dessin.
    pub contour: Contour,
    /// L'étendue du dessin, en degrés de la gamme.
    pub span: i32,
    /// Le décalage du centre, en degrés.
    pub register: i32,
    /// La fin.
    pub cadence: Cadence,
}
