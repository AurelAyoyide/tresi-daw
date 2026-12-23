//! L'appui de chaque pas : ce sur quoi la batterie frappe fort et où la mélodie se pose.

use super::{Feel, Meter};

/// L'appui d'un pas, du plus fort au plus faible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Accent {
    /// Le premier temps de la mesure.
    Downbeat,
    /// Le contretemps fort, où tombe la caisse claire ou le clap (2 et 4, ou 3 en mi-vitesse) ; en 4/4 seulement.
    Backbeat,
    /// Un autre temps.
    Beat,
    /// Le milieu d'un temps (la croche).
    Offbeat,
    /// Une double croche entre les deux.
    Weak,
}

impl Accent {
    /// L'appui du pas `step` d'une mesure (0 pour le premier).
    #[must_use]
    pub const fn of(meter: Meter, feel: Feel, step: u32) -> Self {
        let per_beat = meter.steps_per_beat();
        if step == 0 {
            Self::Downbeat
        } else if !step.is_multiple_of(per_beat) {
            if per_beat.is_multiple_of(2) && step.is_multiple_of(per_beat / 2) {
                Self::Offbeat
            } else {
                Self::Weak
            }
        } else if is_backbeat(meter, feel, step / per_beat) {
            Self::Backbeat
        } else {
            Self::Beat
        }
    }

    /// Vrai pour un temps (premier temps, contretemps fort ou autre temps).
    #[must_use]
    pub const fn is_beat(self) -> bool {
        matches!(self, Self::Downbeat | Self::Backbeat | Self::Beat)
    }
}

/// Le temps `beat` (0 pour le premier) porte-t-il le contretemps fort ?
const fn is_backbeat(meter: Meter, feel: Feel, beat: u32) -> bool {
    if meter.beats() != 4 || meter.unit() != 4 {
        return false;
    }
    match feel {
        Feel::Normal => beat == 1 || beat == 3,
        Feel::HalfTime => beat == 2,
    }
}
