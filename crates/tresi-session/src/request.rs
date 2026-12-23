//! La demande : ce que l'utilisateur a choisi avant que la session s'ouvre.

use tresi_core::rng::Seed;
use tresi_theory::pitch::PitchClass;

use crate::error::SessionError;
use crate::harmony::ChordEvent;

/// Par où l'utilisateur commence à composer. Les deux partent du même groove : seul l'ordre des réglages change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StartFrom {
    /// La mélodie d'abord.
    Melody,
    /// La rythmique d'abord.
    Rhythm,
}

/// D'où viennent les accords.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChordSource {
    /// Le moteur les choisit selon le style.
    Automatic,
    /// L'utilisateur les a écrits ; ils sont joués tels quels.
    Manual(Vec<ChordEvent>),
}

/// Un réglage de 0 à 100 (énergie, ambiance).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(u32);

impl Amount {
    /// Le milieu, qui ne change rien.
    pub const MIDDLE: Self = Self(50);

    /// Le réglage `value`.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidAmount`] au-delà de 100.
    pub const fn new(value: u32) -> Result<Self, SessionError> {
        if value <= 100 {
            Ok(Self(value))
        } else {
            Err(SessionError::InvalidAmount)
        }
    }

    /// Sa valeur, de 0 à 100.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Le nom stable d'un style (« drill », « boombap »), en minuscules ASCII.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StyleName(String);

impl StyleName {
    /// Le nom `name`.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidStyle`] s'il est vide ou contient autre chose que des minuscules et des chiffres ASCII.
    pub fn new(name: &str) -> Result<Self, SessionError> {
        let valid = !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        if valid {
            Ok(Self(name.to_owned()))
        } else {
            Err(SessionError::InvalidStyle)
        }
    }

    /// Le nom.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// La demande entière.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// Le style.
    pub style: StyleName,
    /// La graine : même demande et même graine, même session.
    pub seed: Seed,
    /// La tonalité choisie, ou rien pour la laisser tirer par la graine.
    pub key: Option<PitchClass>,
    /// L'énergie : calme à 0, à fond à 100.
    pub energy: Amount,
    /// L'ambiance : sombre à 0, lumineuse à 100.
    pub ambiance: Amount,
    /// Le point de départ.
    pub start: StartFrom,
    /// D'où viennent les accords.
    pub chords: ChordSource,
}
