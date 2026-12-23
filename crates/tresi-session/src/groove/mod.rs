//! Le groove : le contrat commun de la batterie et de la mélodie.
//!
//! Le style choisit le groove ; la batterie le joue, la mélodie s'y place. Une mélodie et une rythmique faites du
//! même groove vont donc ensemble : mêmes appuis, même swing, même pulsation ressentie.

mod accent;
mod feel;
mod meter;
mod swing;
mod tempo;

pub use accent::Accent;
pub use feel::Feel;
pub use meter::Meter;
pub use swing::Swing;
pub use tempo::Tempo;

use tresi_core::time::STEP_TICKS;

use crate::error::SessionError;

/// Un groove : tempo, mesure, ressenti, swing et longueur de la boucle, sur une grille de doubles croches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Groove {
    tempo: Tempo,
    meter: Meter,
    feel: Feel,
    swing: Swing,
    bars: u32,
}

impl Groove {
    /// La plus longue boucle, en mesures.
    pub const MAX_BARS: u32 = 64;

    /// Un groove de `bars` mesures.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidLength`] si `bars` vaut 0 ou dépasse [`Self::MAX_BARS`].
    pub fn new(tempo: Tempo, meter: Meter, feel: Feel, swing: Swing, bars: u32) -> Result<Self, SessionError> {
        if bars == 0 || bars > Self::MAX_BARS {
            return Err(SessionError::InvalidLength);
        }
        Ok(Self {
            tempo,
            meter,
            feel,
            swing,
            bars,
        })
    }

    /// Le tempo écrit.
    #[must_use]
    pub const fn tempo(self) -> Tempo {
        self.tempo
    }

    /// La mesure.
    #[must_use]
    pub const fn meter(self) -> Meter {
        self.meter
    }

    /// Le ressenti.
    #[must_use]
    pub const fn feel(self) -> Feel {
        self.feel
    }

    /// Le swing.
    #[must_use]
    pub const fn swing(self) -> Swing {
        self.swing
    }

    /// Le nombre de mesures de la boucle.
    #[must_use]
    pub const fn bars(self) -> u32 {
        self.bars
    }

    /// Le nombre de pas (doubles croches) de la boucle.
    #[must_use]
    pub const fn loop_steps(self) -> u32 {
        self.bars * self.meter.steps_per_bar()
    }

    /// La longueur de la boucle, en ticks.
    #[must_use]
    pub const fn loop_ticks(self) -> u32 {
        self.loop_steps() * STEP_TICKS
    }

    /// L'appui du pas `step` (compté depuis le début de la boucle).
    #[must_use]
    pub const fn accent(self, step: u32) -> Accent {
        Accent::of(self.meter, self.feel, step % self.meter.steps_per_bar())
    }

    /// Le tempo ressenti : la moitié du tempo écrit en mi-vitesse.
    #[must_use]
    pub fn felt_tempo(self) -> f64 {
        f64::from(self.tempo.bpm()) / f64::from(self.feel.divisor())
    }

    /// Le tick d'un pas (fractions de pas permises), swing compris.
    #[must_use]
    pub fn tick_of(self, step: f64) -> f64 {
        self.swing.tick_of(step)
    }
}
