//! Les accords construits sur un degré de gamme, en empilant une note sur deux de la gamme (des tierces).

use tresi_core::convert::{narrow, small};

use super::dictionary::{Quality, dictionary};
use crate::pc_set::PitchClassSet;
use crate::pitch::{OCTAVE, PitchClass};
use crate::scale::Scale;

/// Un accord : sa fondamentale et ses intervalles depuis elle, croissants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    /// La fondamentale.
    pub root: PitchClass,
    /// Les intervalles depuis la fondamentale ; au-delà de 11 pour les tensions.
    pub intervals: Vec<u8>,
}

impl Chord {
    /// Ses classes de hauteur.
    #[must_use]
    pub fn classes(&self) -> PitchClassSet {
        PitchClassSet::from_intervals(&self.intervals).transpose(i32::from(self.root.value()))
    }

    /// Vrai si `class` est une note de l'accord.
    #[must_use]
    pub fn contains(&self, class: PitchClass) -> bool {
        self.classes().contains(class)
    }

    /// Sa qualité dans le dictionnaire, si elle a un nom.
    #[must_use]
    pub fn quality(&self) -> Option<&'static Quality> {
        dictionary().iter().find(|quality| quality.intervals == self.intervals)
    }
}

/// L'accord de `tones` notes posé sur le degré `degree` (0 pour la tonique) de la gamme `scale` sur `tonic`. Trois
/// notes donnent l'accord parfait du degré, quatre sa septième. Le nombre de notes est borné à la taille de la gamme.
#[must_use]
pub fn on_degree(scale: &Scale, tonic: PitchClass, degree: usize, tones: usize) -> Chord {
    let len = scale.len();
    let base = small(degree % len);
    let step = |k: i32| {
        let index = base + 2 * k;
        let octave = index.div_euclid(small(len)) * i32::from(OCTAVE);
        i32::from(scale.intervals[narrow::<usize, i32>(index.rem_euclid(small(len)))]) + octave
    };
    let root = step(0);
    let intervals = (0..small(tones.clamp(1, len)))
        .map(|k| narrow(step(k) - root))
        .collect();
    Chord {
        root: tonic.transpose(root),
        intervals,
    }
}
