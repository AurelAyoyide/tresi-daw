//! La mesure : combien de temps, et quelle unité de temps.

use crate::error::SessionError;

/// Pas (doubles croches) dans une ronde.
const STEPS_PER_WHOLE: u32 = 16;

/// Une mesure : `beats` temps d'unité `unit` (4 pour la noire, 8 pour la croche).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Meter {
    beats: u32,
    unit: u32,
}

impl Meter {
    /// La mesure à 4/4.
    pub const FOUR_FOUR: Self = Self { beats: 4, unit: 4 };

    /// La mesure `beats`/`unit`.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidMeter`] si `beats` n'est pas entre 1 et 16 ou si `unit` n'est pas 2, 4 ou 8.
    pub const fn new(beats: u32, unit: u32) -> Result<Self, SessionError> {
        if beats >= 1 && beats <= 16 && matches!(unit, 2 | 4 | 8) {
            Ok(Self { beats, unit })
        } else {
            Err(SessionError::InvalidMeter)
        }
    }

    /// Le nombre de temps.
    #[must_use]
    pub const fn beats(self) -> u32 {
        self.beats
    }

    /// L'unité de temps.
    #[must_use]
    pub const fn unit(self) -> u32 {
        self.unit
    }

    /// Pas par temps.
    #[must_use]
    pub const fn steps_per_beat(self) -> u32 {
        STEPS_PER_WHOLE / self.unit
    }

    /// Pas par mesure.
    #[must_use]
    pub const fn steps_per_bar(self) -> u32 {
        self.beats * self.steps_per_beat()
    }

    /// Ce que le MIDI écrit de la mesure (événement `0x58`) : les temps, l'unité en puissance de deux, les tops de
    /// métronome par battement (24 par noire ; une noire pointée quand les croches vont par trois), huit triples croches
    /// par noire.
    #[must_use]
    pub const fn midi(self) -> [u8; 4] {
        let clicks = if self.unit == 8 && self.beats.is_multiple_of(3) {
            36
        } else {
            24
        };
        [
            self.beats.to_le_bytes()[0],
            self.unit.trailing_zeros().to_le_bytes()[0],
            clicks,
            8,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::Meter;

    #[test]
    fn midi_writes_the_meter() {
        assert_eq!(Meter::FOUR_FOUR.midi(), [4, 2, 24, 8]);
        assert_eq!(Meter::new(6, 8).expect("6/8").midi(), [6, 3, 36, 8]);
        assert_eq!(Meter::new(3, 4).expect("3/4").midi(), [3, 2, 24, 8]);
    }
}
