//! Les substitutions : un accord à la place d'un autre, qui garde sa fonction ou la colore.
//!
//! - tritonique : un V7 remplacé par le V7 à un triton (♭II7 vers I) ; les deux partagent leur triton, la basse
//!   descend par demi-ton ;
//! - relative : un accord de la gamme à une tierce au-dessus ou au-dessous, qui partage deux notes (I ↔ vi, I ↔ iii,
//!   IV ↔ ii) ;
//! - échange modal : l'accord du même degré pris dans la gamme parallèle (le iv mineur ou le ♭VI dans un morceau en
//!   majeur, le IV majeur en mineur, venu du dorien).

use super::{chord, is_dominant};
use crate::chord::{Chord, ChordKind, on_degree};
use crate::pitch::PitchClass;
use crate::scale::Scale;

/// Le V7 à un triton de `dominant`, ou rien si `dominant` n'est pas un accord de dominante.
#[must_use]
pub fn tritone_substitute(dominant: &Chord) -> Option<Chord> {
    is_dominant(dominant).then(|| chord(dominant.root.transpose(6), ChordKind::Dominant7))
}

/// Le nombre de notes de l'accord de la gamme qui ressemble à `chord` : trois, ou quatre pour une septième.
fn tones(chord: &Chord) -> usize {
    if chord.intervals.len() >= 4 { 4 } else { 3 }
}

/// Les accords de `scale` sur `tonic` posés une tierce au-dessus et une tierce au-dessous de `chord`, qui partagent
/// au moins deux notes avec lui. Vide si la fondamentale de `chord` n'est pas dans la gamme ou si la gamme n'a pas
/// sept notes.
#[must_use]
pub fn relatives(scale: &Scale, tonic: PitchClass, chord: &Chord) -> Vec<Chord> {
    let Some(degree) = scale.degree_of(tonic, chord.root).filter(|_| scale.len() == 7) else {
        return Vec::new();
    };
    let classes = chord.classes();
    [degree + 5, degree + 2]
        .iter()
        .map(|&d| on_degree(scale, tonic, d % 7, tones(chord)))
        .filter(|other| other.classes().iter().filter(|&c| classes.contains(c)).count() >= 2)
        .collect()
}

/// L'accord du degré de `chord` dans `parallel`, la gamme parallèle sur la même tonique, s'il diffère de `chord`.
/// Rien si la fondamentale n'est pas dans `scale` ou si les deux gammes n'ont pas le même nombre de notes.
#[must_use]
pub fn modal_interchange(scale: &Scale, parallel: &Scale, tonic: PitchClass, chord: &Chord) -> Option<Chord> {
    if scale.len() != parallel.len() {
        return None;
    }
    let degree = scale.degree_of(tonic, chord.root)?;
    let borrowed = on_degree(parallel, tonic, degree, tones(chord));
    (borrowed != *chord).then_some(borrowed)
}

/// Tous les accords que `parallel` prête à `scale` sur `tonic` : pour chaque degré, l'accord de `parallel` qui diffère
/// de celui de `scale`, avec son degré.
#[must_use]
pub fn borrowable(scale: &Scale, parallel: &Scale, tonic: PitchClass, tones: usize) -> Vec<(usize, Chord)> {
    if scale.len() != parallel.len() {
        return Vec::new();
    }
    (0..scale.len())
        .filter_map(|d| {
            let own = on_degree(scale, tonic, d, tones);
            let other = on_degree(parallel, tonic, d, tones);
            (own != other).then_some((d, other))
        })
        .collect()
}
