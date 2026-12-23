//! Un ensemble de classes de hauteur, rangé de do à si.

use crate::pitch::{OCTAVE, PitchClass};

/// Un ensemble de classes de hauteur (au plus douze), lu de do à si.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PitchClassSet(u16);

impl PitchClassSet {
    /// L'ensemble vide.
    pub const EMPTY: Self = Self(0);

    /// L'ensemble des intervalles donnés, réduits à l'octave (14 donne 2).
    #[must_use]
    pub fn from_intervals(intervals: &[u8]) -> Self {
        intervals
            .iter()
            .fold(Self::EMPTY, |set, &i| set.with(PitchClass::wrap(i32::from(i))))
    }

    /// L'ensemble avec `class` en plus.
    #[must_use]
    pub const fn with(self, class: PitchClass) -> Self {
        Self(self.0 | 1 << class.value())
    }

    /// Vrai si `class` est dans l'ensemble.
    #[must_use]
    pub const fn contains(self, class: PitchClass) -> bool {
        self.0 & 1 << class.value() != 0
    }

    /// Le nombre de classes.
    #[must_use]
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// Vrai s'il est vide.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// L'ensemble monté de `semitones` demi-tons.
    #[must_use]
    pub fn transpose(self, semitones: i32) -> Self {
        self.iter()
            .fold(Self::EMPTY, |set, class| set.with(class.transpose(semitones)))
    }

    /// Les classes, de do à si.
    pub fn iter(self) -> impl Iterator<Item = PitchClass> {
        (0..OCTAVE)
            .filter_map(PitchClass::new)
            .filter(move |&class| self.contains(class))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervals_fold_into_the_octave() {
        let set = PitchClassSet::from_intervals(&[0, 4, 7, 14]);
        assert_eq!(set.iter().map(PitchClass::value).collect::<Vec<_>>(), [0, 2, 4, 7]);
        assert_eq!(set.len(), 4);
    }

    #[test]
    fn transposing_keeps_the_shape() {
        let set = PitchClassSet::from_intervals(&[0, 4, 7]).transpose(9);
        assert_eq!(set.iter().map(PitchClass::value).collect::<Vec<_>>(), [1, 4, 9]);
        assert!(PitchClassSet::EMPTY.is_empty());
    }
}
