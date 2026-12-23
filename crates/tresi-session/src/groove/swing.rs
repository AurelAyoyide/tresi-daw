//! Le swing : la croche entre deux temps arrive en retard, les doubles croches autour se placent au milieu.

use tresi_core::num::round_half_up as round;
use tresi_core::time::{PPQ, STEP_TICKS, same_step};

use crate::error::SessionError;

/// Pas dans une noire.
const STEPS_PER_QUARTER: f64 = 4.0;

/// Le swing des croches, en % : 50 est droit, 66 est un ternaire franc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Swing(u32);

impl Swing {
    /// Pas de swing.
    pub const STRAIGHT: Self = Self(50);
    /// Le swing le plus fort accepté.
    pub const MAX: u32 = 75;

    /// Le swing `percent`.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidSwing`] hors de 50 à [`Self::MAX`].
    pub const fn new(percent: u32) -> Result<Self, SessionError> {
        if percent >= 50 && percent <= Self::MAX {
            Ok(Self(percent))
        } else {
            Err(SessionError::InvalidSwing)
        }
    }

    /// Sa valeur, en %.
    #[must_use]
    pub const fn percent(self) -> u32 {
        self.0
    }

    /// Le retard de la croche entre deux temps, en ticks.
    #[must_use]
    pub fn delay_ticks(self) -> f64 {
        ((f64::from(self.0) - 50.0) / 100.0) * f64::from(PPQ)
    }

    /// Le tick d'un pas (fractions permises) : la croche entre deux temps retarde de tout le retard, les doubles
    /// croches de part et d'autre de la moitié, le reste est droit. Arrondi au tick, les égalités vers le haut.
    #[must_use]
    pub fn tick_of(self, step: f64) -> f64 {
        let delay = self.delay_ticks();
        // Pas `rem_euclid` : ajouter une noire avant le second reste arrondit comme le moteur d'origine, au bit près.
        let pos = ((step % STEPS_PER_QUARTER) + STEPS_PER_QUARTER) % STEPS_PER_QUARTER;
        let shift = if same_step(pos, 2.0) {
            delay
        } else if same_step(pos, 1.0) || same_step(pos, 3.0) {
            delay / 2.0
        } else {
            0.0
        };
        round(step * f64::from(STEP_TICKS) + shift)
    }
}
