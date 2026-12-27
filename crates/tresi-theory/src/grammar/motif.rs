//! Le travail d'un motif, ce que font les compositeurs de Bach à Beethoven pour tirer un morceau de quelques notes
//! (les quatre notes de la Cinquième) :
//!
//! - la transposition, chromatique (même intervalle partout) ou diatonique (même nombre de degrés, dans la gamme) ;
//! - le renversement : les intervalles changent de sens autour de la première note ;
//! - la rétrogradation : le motif joué à l'envers ; la rétrogradation renversée ;
//! - l'augmentation et la diminution : les durées doublées ou divisées par deux ;
//! - la fragmentation : un morceau du motif, répété seul ;
//! - la marche mélodique : le motif répété plusieurs fois, monté ou descendu d'un degré à chaque fois.

use crate::pitch::{OCTAVE, Pitch, PitchClass};
use crate::scale::Scale;

/// Une note de motif : sa hauteur et sa durée (en pas, ou toute autre unité).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotifNote {
    /// La hauteur.
    pub pitch: Pitch,
    /// La durée.
    pub length: u32,
}

/// Un motif : ses notes dans l'ordre.
pub type Motif = Vec<MotifNote>;

/// Le motif dont chaque hauteur passe par `f` ; rien si une note sort de 0 à 127.
fn map_pitches(motif: &[MotifNote], f: impl Fn(Pitch) -> Option<Pitch>) -> Option<Motif> {
    motif
        .iter()
        .map(|n| f(n.pitch).map(|pitch| MotifNote { pitch, ..*n }))
        .collect()
}

/// Le degré de `pitch` compté depuis la tonique la plus grave (do −1 pour do) ; rien hors de la gamme.
fn absolute_degree(scale: &Scale, tonic: PitchClass, pitch: Pitch) -> Option<i32> {
    let relative = i32::from(pitch.value()) - i32::from(tonic.value());
    let octave = relative.div_euclid(i32::from(OCTAVE));
    let within = u8::try_from(relative.rem_euclid(i32::from(OCTAVE))).ok()?;
    let degree = scale.intervals.iter().position(|&i| i == within)?;
    Some(octave * i32::try_from(scale.len()).ok()? + i32::try_from(degree).ok()?)
}

fn degree_pitch(scale: &Scale, tonic: PitchClass, degree: i32) -> Option<Pitch> {
    scale.pitch_of_degree(Pitch::new(tonic.value())?, degree)
}

/// Le motif transposé de `semitones` demi-tons.
#[must_use]
pub fn transpose(motif: &[MotifNote], semitones: i32) -> Option<Motif> {
    map_pitches(motif, |p| p.transpose(semitones))
}

/// Le motif transposé de `degrees` degrés dans `scale` sur `tonic` ; rien si une note est hors de la gamme.
#[must_use]
pub fn transpose_diatonic(motif: &[MotifNote], scale: &Scale, tonic: PitchClass, degrees: i32) -> Option<Motif> {
    map_pitches(motif, |p| {
        degree_pitch(scale, tonic, absolute_degree(scale, tonic, p)? + degrees)
    })
}

/// Le motif renversé chromatiquement autour de sa première note.
#[must_use]
pub fn invert(motif: &[MotifNote]) -> Option<Motif> {
    let axis = i32::from(motif.first()?.pitch.value());
    map_pitches(motif, |p| Pitch::from_i32(2 * axis - i32::from(p.value())))
}

/// Le motif renversé dans `scale` sur `tonic` : chaque degré au-dessus de la première note devient un degré
/// au-dessous.
#[must_use]
pub fn invert_diatonic(motif: &[MotifNote], scale: &Scale, tonic: PitchClass) -> Option<Motif> {
    let axis = absolute_degree(scale, tonic, motif.first()?.pitch)?;
    map_pitches(motif, |p| {
        degree_pitch(scale, tonic, 2 * axis - absolute_degree(scale, tonic, p)?)
    })
}

/// Le motif à l'envers (ses durées aussi).
#[must_use]
pub fn retrograde(motif: &[MotifNote]) -> Motif {
    motif.iter().rev().copied().collect()
}

/// Les durées multipliées par `factor` (2 pour l'augmentation).
#[must_use]
pub fn augment(motif: &[MotifNote], factor: u32) -> Motif {
    motif
        .iter()
        .map(|n| MotifNote {
            length: n.length.saturating_mul(factor.max(1)),
            ..*n
        })
        .collect()
}

/// Les durées divisées par `factor` (2 pour la diminution), jamais sous 1.
#[must_use]
pub fn diminish(motif: &[MotifNote], factor: u32) -> Motif {
    motif
        .iter()
        .map(|n| MotifNote {
            length: (n.length / factor.max(1)).max(1),
            ..*n
        })
        .collect()
}

/// Les `count` premières notes du motif.
#[must_use]
pub fn fragment(motif: &[MotifNote], count: usize) -> Motif {
    motif.iter().take(count).copied().collect()
}

/// Le motif joué `times` fois, chaque reprise `step` degrés plus haut (négatif : plus bas) dans `scale` sur `tonic`.
#[must_use]
pub fn sequence(motif: &[MotifNote], scale: &Scale, tonic: PitchClass, step: i32, times: usize) -> Option<Motif> {
    (0..times).try_fold(Vec::new(), |mut all, k| {
        let shift = step * i32::try_from(k).ok()?;
        all.extend(transpose_diatonic(motif, scale, tonic, shift)?);
        Some(all)
    })
}
