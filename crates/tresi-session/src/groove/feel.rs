//! Le ressenti : où tombe le contretemps fort, et à quelle vitesse la musique se ressent.

/// Le ressenti d'un groove.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feel {
    /// Le contretemps fort sur les temps 2 et 4 (boom bap, pop).
    Normal,
    /// Mi-vitesse : le contretemps fort sur le temps 3 ; la musique se ressent à la moitié du tempo écrit (drill,
    /// trap, rage).
    HalfTime,
}

impl Feel {
    /// Par combien diviser le tempo écrit pour avoir le tempo ressenti.
    #[must_use]
    pub const fn divisor(self) -> u32 {
        match self {
            Self::Normal => 1,
            Self::HalfTime => 2,
        }
    }
}
