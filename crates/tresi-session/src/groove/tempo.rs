//! Le tempo écrit, en battements par minute.

use crate::error::SessionError;

/// Un tempo écrit, en BPM.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tempo(u32);

impl Tempo {
    /// Le plus lent.
    pub const MIN: u32 = 20;
    /// Le plus rapide.
    pub const MAX: u32 = 400;

    /// Le tempo `bpm`.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidTempo`] hors de [`Self::MIN`] à [`Self::MAX`].
    pub const fn new(bpm: u32) -> Result<Self, SessionError> {
        if bpm >= Self::MIN && bpm <= Self::MAX {
            Ok(Self(bpm))
        } else {
            Err(SessionError::InvalidTempo)
        }
    }

    /// Sa valeur, en BPM.
    #[must_use]
    pub const fn bpm(self) -> u32 {
        self.0
    }
}
