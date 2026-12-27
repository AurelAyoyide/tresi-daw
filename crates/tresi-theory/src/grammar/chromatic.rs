//! Les accords rares de l'harmonie classique et romantique, qui sortent de la gamme pour colorer une cadence.
//!
//! - le napolitain : l'accord majeur sur le ♭II, d'ordinaire sur sa tierce (N6) ; il prépare la dominante (♭II6 – V –
//!   i), sombre et noble, de Mozart à Chopin ;
//! - les sixtes augmentées : la ♭6 à la basse et la ♯4 en haut s'écartent d'un demi-ton chacune vers la quinte, et
//!   l'accord se résout sur V. L'italienne (♭6, 1, ♯4), la française (♭6, 1, 2, ♯4), l'allemande (♭6, 1, ♭3, ♯4) ;
//! - les médiantes chromatiques : l'accord de même qualité une tierce plus haut ou plus bas, qui ne garde qu'une note
//!   (do majeur → mi majeur, la♭ majeur) ; la couleur des musiques de film ;
//! - la dominante de la porte de derrière : le ♭VII7 qui va sur I (soul, gospel, R&B) ;
//! - la tierce picarde : un morceau en mineur qui conclut sur la tonique majeure.

use super::chord;
use super::inversion::SlashChord;
use crate::chord::{Chord, ChordKind};
use crate::pitch::PitchClass;

/// Le napolitain de la tonalité de `tonic`, sur sa tierce (N6).
#[must_use]
pub fn neapolitan(tonic: PitchClass) -> SlashChord {
    let root = tonic.transpose(1);
    SlashChord {
        chord: chord(root, ChordKind::Major),
        bass: root.transpose(4),
    }
}

/// Une des trois sixtes augmentées.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AugmentedSixth {
    /// ♭6, 1, ♯4.
    Italian,
    /// ♭6, 1, 2, ♯4.
    French,
    /// ♭6, 1, ♭3, ♯4.
    German,
}

/// La sixte augmentée `kind` de la tonalité de `tonic`, sa fondamentale (la ♭6) à la basse. Ses intervalles se
/// comptent depuis la ♭6 : la ♯4 en est la sixte augmentée (10 demi-tons).
#[must_use]
pub fn augmented_sixth(kind: AugmentedSixth, tonic: PitchClass) -> Chord {
    let intervals: &[u8] = match kind {
        AugmentedSixth::Italian => &[0, 4, 10],
        AugmentedSixth::French => &[0, 4, 6, 10],
        AugmentedSixth::German => &[0, 4, 7, 10],
    };
    Chord {
        root: tonic.transpose(8),
        intervals: intervals.to_vec(),
    }
}

/// Les quatre médiantes chromatiques de `chord` : le même accord une tierce majeure ou mineure plus haut ou plus bas.
#[must_use]
pub fn chromatic_mediants(chord: &Chord) -> Vec<Chord> {
    [4, 8, 3, 9]
        .iter()
        .map(|&d| Chord {
            root: chord.root.transpose(d),
            intervals: chord.intervals.clone(),
        })
        .collect()
}

/// Le ♭VII7 de `tonic`, qui va sur I par la porte de derrière.
#[must_use]
pub fn backdoor_dominant(tonic: PitchClass) -> Chord {
    chord(tonic.transpose(10), ChordKind::Dominant7)
}

/// La tonique majeure qui conclut un morceau en mineur.
#[must_use]
pub fn picardy_third(tonic: PitchClass) -> Chord {
    chord(tonic, ChordKind::Major)
}
