//! Les gammes : leurs notes, leurs degrés, et les notes à tenir avec prudence.

mod catalog;
mod id;
mod reference;

pub use catalog::SCALES;
pub use id::ScaleId;
pub use reference::ReferenceChord;

use tresi_core::convert::{narrow, small};

use crate::pc_set::PitchClassSet;
use crate::pitch::{OCTAVE, Pitch, PitchClass};

/// Une gamme ou un mode, en demi-tons depuis la tonique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    /// Son identifiant.
    pub id: ScaleId,
    /// Son nom affiché.
    pub name: &'static str,
    /// Ses intervalles depuis la tonique, croissants, de 0 à 11.
    pub intervals: &'static [u8],
    /// Décalage d'armure, en quintes, par rapport au majeur de la même tonique.
    pub fifths_offset: i8,
    /// Vrai si la gamme se note comme un mineur.
    pub minor: bool,
    /// Les notes qui font entendre ce mode (repères d'étude).
    pub characteristic: &'static [u8],
    /// L'accord de référence posé sur la tonique.
    pub reference: ReferenceChord,
}

impl ScaleId {
    /// La gamme de cet identifiant.
    #[must_use]
    pub fn scale(self) -> &'static Scale {
        &SCALES[self as usize]
    }
}

impl Scale {
    /// Le nombre de notes par octave.
    #[must_use]
    pub fn len(&self) -> usize {
        self.intervals.len()
    }

    /// Toujours faux : une gamme a au moins une note.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }

    /// Ses classes de hauteur sur la tonique `tonic`.
    #[must_use]
    pub fn classes(&self, tonic: PitchClass) -> PitchClassSet {
        PitchClassSet::from_intervals(self.intervals).transpose(i32::from(tonic.value()))
    }

    /// Le degré de `class` (0 pour la tonique), ou rien si elle n'est pas dans la gamme.
    #[must_use]
    pub fn degree_of(&self, tonic: PitchClass, class: PitchClass) -> Option<usize> {
        let interval = tonic.interval_to(class);
        self.intervals.iter().position(|&i| i == interval)
    }

    /// La note du degré `degree` au-dessus de la tonique `tonic` ; un degré négatif ou au-delà de la gamme change
    /// d'octave (−1 est le dernier degré, une octave plus bas). Rien si la note sort de 0 à 127.
    #[must_use]
    pub fn pitch_of_degree(&self, tonic: Pitch, degree: i32) -> Option<Pitch> {
        let len = small(self.len());
        let octave = degree.div_euclid(len);
        let step = self.intervals[narrow::<usize, i32>(degree.rem_euclid(len))];
        tonic.transpose(i32::from(step) + octave * i32::from(OCTAVE))
    }

    /// Les notes de la gamme entre `low` et `high` compris, de la plus grave à la plus aiguë.
    #[must_use]
    pub fn pitches_between(&self, tonic: PitchClass, low: Pitch, high: Pitch) -> Vec<Pitch> {
        let classes = self.classes(tonic);
        (low.value()..=high.value())
            .filter_map(Pitch::new)
            .filter(|p| classes.contains(p.class()))
            .collect()
    }

    /// La note de la gamme la plus proche de `pitch` ; à égale distance, la plus grave. Rien si aucune note de la
    /// gamme n'est entre 0 et 127, ce qui n'arrive pas.
    #[must_use]
    pub fn nearest(&self, tonic: PitchClass, pitch: Pitch) -> Option<Pitch> {
        let classes = self.classes(tonic);
        (0..OCTAVE)
            .flat_map(|d| [-i32::from(d), i32::from(d)])
            .filter_map(|d| pitch.transpose(d))
            .find(|p| classes.contains(p.class()))
    }

    /// Les notes de la gamme à un demi-ton ou à un triton d'une note de l'accord de référence, en intervalles depuis la
    /// tonique. Tenues sur cet accord, elles frottent ; le triton d'une dominante, qui est dans l'accord, n'y est pas.
    /// C'est une règle de prudence pour les notes longues, pas une interdiction.
    #[must_use]
    pub fn clashes_over_reference(&self) -> PitchClassSet {
        let chord = self.reference.intervals();
        let clashes = |&&pitch: &&u8| {
            chord.iter().any(|&tone| match pitch.abs_diff(tone) % OCTAVE {
                1 => true,
                6 => !(self.reference.is_dominant() && chord.contains(&pitch)),
                _ => false,
            })
        };
        let picked: Vec<u8> = self.intervals.iter().filter(clashes).copied().collect();
        PitchClassSet::from_intervals(&picked)
    }
}
