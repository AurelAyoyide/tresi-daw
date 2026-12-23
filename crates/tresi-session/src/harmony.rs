//! La piste d'harmonie : la tonalité, la gamme, et les accords placés dans le temps.
//!
//! C'est elle qui dit à la basse quelle note jouer et aux couches mélodiques quelles notes sont sûres.

use tresi_theory::chord::Chord;
use tresi_theory::pitch::PitchClass;
use tresi_theory::scale::ScaleId;

use crate::error::SessionError;
use crate::groove::Groove;

/// Un accord et sa place : il commence au pas `start` et dure `length` pas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordEvent {
    /// Le pas de départ, depuis le début de la boucle.
    pub start: u32,
    /// La durée, en pas (au moins 1).
    pub length: u32,
    /// L'accord.
    pub chord: Chord,
}

impl ChordEvent {
    /// Le pas qui suit sa fin.
    #[must_use]
    pub const fn end(&self) -> u32 {
        self.start + self.length
    }
}

/// La tonalité, la gamme et les accords d'une boucle, dans l'ordre, sans chevauchement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Harmony {
    tonic: PitchClass,
    scale: ScaleId,
    chords: Vec<ChordEvent>,
}

impl Harmony {
    /// Une harmonie pour `groove` ; les accords doivent être rangés, sans chevauchement, dans la boucle.
    ///
    /// # Errors
    ///
    /// [`SessionError::InvalidChord`] pour un accord vide, hors de la boucle, ou qui commence avant la fin du
    /// précédent.
    pub fn new(
        groove: Groove,
        tonic: PitchClass,
        scale: ScaleId,
        chords: Vec<ChordEvent>,
    ) -> Result<Self, SessionError> {
        let mut previous_end = 0;
        for event in &chords {
            let fits = event.length > 0 && event.start >= previous_end && event.end() <= groove.loop_steps();
            if !fits || event.chord.intervals.is_empty() {
                return Err(SessionError::InvalidChord);
            }
            previous_end = event.end();
        }
        Ok(Self { tonic, scale, chords })
    }

    /// La tonique.
    #[must_use]
    pub const fn tonic(&self) -> PitchClass {
        self.tonic
    }

    /// La gamme.
    #[must_use]
    pub const fn scale(&self) -> ScaleId {
        self.scale
    }

    /// Les accords, dans l'ordre.
    #[must_use]
    pub fn chords(&self) -> &[ChordEvent] {
        &self.chords
    }

    /// L'accord qui sonne au pas `step`, s'il y en a un.
    #[must_use]
    pub fn chord_at(&self, step: u32) -> Option<&ChordEvent> {
        self.chords
            .iter()
            .find(|event| event.start <= step && step < event.end())
    }
}
