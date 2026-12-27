//! La disposition des accords : conduite des voix d'un accord au suivant, résolution de la septième, registre de
//! l'accompagnement, dispositions ouvertes (drop 2, drop 3) et accords « shell ».

mod drop;
mod leading;
mod register;
mod seventh;

pub use drop::{drop2, drop3, shell};
pub use leading::{MAX_VOICES, minimum_movement};
pub use register::fit_register;
pub use seventh::resolve_seventh;

use crate::error::TheoryError;
use crate::pitch::Pitch;

/// Un registre : la note la plus grave et la plus aiguë permises, comprises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    low: Pitch,
    high: Pitch,
}

impl Range {
    /// Le registre de `low` à `high` ; refusé si `low` est plus aigu que `high`.
    ///
    /// # Errors
    ///
    /// [`TheoryError::InvalidRange`] si `low` dépasse `high`.
    pub fn new(low: Pitch, high: Pitch) -> Result<Self, TheoryError> {
        if low <= high {
            Ok(Self { low, high })
        } else {
            Err(TheoryError::InvalidRange)
        }
    }

    /// La note la plus grave.
    #[must_use]
    pub const fn low(self) -> Pitch {
        self.low
    }

    /// La note la plus aiguë.
    #[must_use]
    pub const fn high(self) -> Pitch {
        self.high
    }

    /// Vrai si `pitch` est dans le registre.
    #[must_use]
    pub fn contains(self, pitch: Pitch) -> bool {
        self.low <= pitch && pitch <= self.high
    }

    /// Les notes du registre, de la plus grave à la plus aiguë.
    pub fn pitches(self) -> impl Iterator<Item = Pitch> {
        (self.low.value()..=self.high.value()).filter_map(Pitch::new)
    }
}
