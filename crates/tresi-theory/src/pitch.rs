//! Les hauteurs : la classe de hauteur, sans octave, et la note MIDI.

use std::fmt;

use tresi_core::convert::narrow;

/// Demi-tons dans une octave.
pub const OCTAVE: u8 = 12;

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// Une classe de hauteur, de 0 (do) à 11 (si).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PitchClass(u8);

impl PitchClass {
    /// Do.
    pub const C: Self = Self(0);

    /// La classe `value`, si elle est entre 0 et 11.
    #[must_use]
    pub const fn new(value: u8) -> Option<Self> {
        if value < OCTAVE { Some(Self(value)) } else { None }
    }

    /// La classe d'un nombre de demi-tons quelconque, négatif compris (−1 donne si).
    #[must_use]
    pub fn wrap(semitones: i32) -> Self {
        Self(narrow(semitones.rem_euclid(i32::from(OCTAVE))))
    }

    /// Sa valeur, de 0 à 11.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// La classe montée de `semitones` demi-tons (descendue s'il est négatif).
    #[must_use]
    pub fn transpose(self, semitones: i32) -> Self {
        Self::wrap(i32::from(self.0) + semitones)
    }

    /// L'intervalle montant vers `other`, de 0 à 11 demi-tons.
    #[must_use]
    pub const fn interval_to(self, other: Self) -> u8 {
        (other.0 + OCTAVE - self.0) % OCTAVE
    }

    /// Son nom anglais avec dièses (« C », « F# »).
    #[must_use]
    pub const fn name(self) -> &'static str {
        NAMES[self.0 as usize]
    }
}

/// Une note MIDI, de 0 à 127 ; le do central (C4) vaut 60.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pitch(u8);

impl Pitch {
    /// La plus haute note MIDI.
    pub const MAX: u8 = 127;

    /// La note `value`, si elle est entre 0 et 127.
    #[must_use]
    pub const fn new(value: u8) -> Option<Self> {
        if value <= Self::MAX { Some(Self(value)) } else { None }
    }

    /// La note d'un entier quelconque, si elle est entre 0 et 127.
    #[must_use]
    pub fn from_i32(value: i32) -> Option<Self> {
        u8::try_from(value).ok().and_then(Self::new)
    }

    /// Sa valeur MIDI.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Sa classe de hauteur.
    #[must_use]
    pub const fn class(self) -> PitchClass {
        PitchClass(self.0 % OCTAVE)
    }

    /// Son octave en notation scientifique (60 est à l'octave 4, 0 à l'octave −1).
    #[must_use]
    pub fn octave(self) -> i32 {
        i32::from(self.0 / OCTAVE) - 1
    }

    /// La note déplacée de `semitones` demi-tons, si elle reste entre 0 et 127.
    #[must_use]
    pub fn transpose(self, semitones: i32) -> Option<Self> {
        Self::from_i32(i32::from(self.0) + semitones)
    }

    /// La distance en demi-tons jusqu'à `other`, sans signe.
    #[must_use]
    pub const fn distance(self, other: Self) -> u8 {
        self.0.abs_diff(other.0)
    }
}

impl fmt::Display for Pitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.class().name(), self.octave())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_wrap_both_ways() {
        assert_eq!(PitchClass::wrap(-1).value(), 11);
        assert_eq!(PitchClass::wrap(25).value(), 1);
        assert_eq!(PitchClass::C.transpose(-5).value(), 7);
        assert_eq!(PitchClass::new(12), None);
    }

    #[test]
    fn intervals_go_upward() {
        let (b, d) = (PitchClass::wrap(11), PitchClass::wrap(2));
        assert_eq!(b.interval_to(d), 3);
        assert_eq!(d.interval_to(b), 9);
    }

    #[test]
    fn pitches_have_names_and_bounds() {
        assert_eq!(Pitch::new(60).map(|p| p.to_string()).as_deref(), Some("C4"));
        assert_eq!(Pitch::new(0).map(|p| p.to_string()).as_deref(), Some("C-1"));
        assert_eq!(Pitch::new(128), None);
        assert_eq!(Pitch::from_i32(-1), None);
        assert_eq!(Pitch::new(127).and_then(|p| p.transpose(1)), None);
    }
}
