//! Les ornements de la musique baroque et classique, dans la gamme : le trille, le mordant, le gruppetto, l'appoggiature
//! brève. La note voisine est celle de la gamme, pas le demi-ton chromatique.

use crate::pitch::{Pitch, PitchClass};
use crate::scale::Scale;

/// La note de la gamme juste au-dessus de `pitch`.
#[must_use]
pub fn upper_neighbour(scale: &Scale, tonic: PitchClass, pitch: Pitch) -> Option<Pitch> {
    let classes = scale.classes(tonic);
    (1..=4)
        .filter_map(|d| pitch.transpose(d))
        .find(|p| classes.contains(p.class()))
}

/// La note de la gamme juste au-dessous de `pitch`.
#[must_use]
pub fn lower_neighbour(scale: &Scale, tonic: PitchClass, pitch: Pitch) -> Option<Pitch> {
    let classes = scale.classes(tonic);
    (1..=4)
        .filter_map(|d| pitch.transpose(-d))
        .find(|p| classes.contains(p.class()))
}

/// Le trille : `pitch` et sa voisine du dessus en alternance, `notes` notes en tout, commencé par la voisine (l'usage
/// baroque) si `from_above`.
#[must_use]
pub fn trill(scale: &Scale, tonic: PitchClass, pitch: Pitch, notes: usize, from_above: bool) -> Option<Vec<Pitch>> {
    let upper = upper_neighbour(scale, tonic, pitch)?;
    let (first, second) = if from_above { (upper, pitch) } else { (pitch, upper) };
    Some((0..notes).map(|i| if i % 2 == 0 { first } else { second }).collect())
}

/// Le mordant : la note, sa voisine (au-dessous si `lower`, au-dessus sinon), la note.
#[must_use]
pub fn mordent(scale: &Scale, tonic: PitchClass, pitch: Pitch, lower: bool) -> Option<[Pitch; 3]> {
    let neighbour = if lower {
        lower_neighbour(scale, tonic, pitch)?
    } else {
        upper_neighbour(scale, tonic, pitch)?
    };
    Some([pitch, neighbour, pitch])
}

/// Le gruppetto : la voisine du dessus, la note, la voisine du dessous, la note.
#[must_use]
pub fn turn(scale: &Scale, tonic: PitchClass, pitch: Pitch) -> Option<[Pitch; 4]> {
    Some([
        upper_neighbour(scale, tonic, pitch)?,
        pitch,
        lower_neighbour(scale, tonic, pitch)?,
        pitch,
    ])
}

/// L'appoggiature brève (acciaccature) : la voisine du dessous jouée très vite juste avant la note.
#[must_use]
pub fn grace(scale: &Scale, tonic: PitchClass, pitch: Pitch) -> Option<[Pitch; 2]> {
    Some([lower_neighbour(scale, tonic, pitch)?, pitch])
}
