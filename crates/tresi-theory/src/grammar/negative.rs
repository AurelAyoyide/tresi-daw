//! L'harmonie négative (Ernst Levy, puis Jacob Collier) : chaque note est reflétée autour de l'axe qui passe entre la
//! tonique et la quinte (entre mi♭ et mi en do). Le majeur devient mineur, la dominante devient une sous-dominante
//! mineure (sol 7 devient ré ø7, qui prépare do comme un iv mineur) : une couleur sombre qui garde le sens de la suite.

use crate::chord::Chord;
use crate::pitch::{OCTAVE, PitchClass};

/// Le reflet de `class` dans la tonalité de `tonic`.
#[must_use]
pub fn mirror(tonic: PitchClass, class: PitchClass) -> PitchClass {
    PitchClass::wrap(2 * i32::from(tonic.value()) + 7 - i32::from(class.value()))
}

/// L'accord négatif de `chord` dans la tonalité de `tonic`. Sa fondamentale est le reflet de la note la plus haute de
/// l'empilement (la quinte d'un accord parfait, la septième d'un accord de septième) ; ses intervalles se comptent
/// depuis elle, réduits à l'octave et croissants.
#[must_use]
pub fn negative(tonic: PitchClass, chord: &Chord) -> Chord {
    let top = chord.intervals.last().copied().unwrap_or(0);
    let root = mirror(tonic, chord.root.transpose(i32::from(top)));
    let mut intervals: Vec<u8> = chord
        .classes()
        .iter()
        .map(|c| root.interval_to(mirror(tonic, c)) % OCTAVE)
        .collect();
    intervals.sort_unstable();
    intervals.dedup();
    Chord { root, intervals }
}
