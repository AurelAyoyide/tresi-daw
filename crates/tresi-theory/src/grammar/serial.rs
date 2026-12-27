//! La musique sérielle (Schoenberg, Berg, Webern) : une série des douze sons, chacun une fois, et ses formes.
//!
//! - l'originale (P), le renversement (I : chaque intervalle change de sens), la rétrograde (R), la rétrograde du
//!   renversement (RI) ;
//! - le carré : les douze transpositions de la série et de son renversement, la carte de tout le matériau d'une
//!   pièce.

use crate::pitch::PitchClass;

/// Vrai si `row` contient chacun des douze sons une seule fois.
#[must_use]
pub fn is_row(row: &[PitchClass]) -> bool {
    let mut seen = [false; 12];
    row.len() == 12
        && row
            .iter()
            .all(|c| !std::mem::replace(&mut seen[usize::from(c.value())], true))
}

/// La série transposée de `semitones`.
#[must_use]
pub fn transpose(row: &[PitchClass], semitones: i32) -> Vec<PitchClass> {
    row.iter().map(|c| c.transpose(semitones)).collect()
}

/// Le renversement de la série autour de sa première note.
#[must_use]
pub fn inversion(row: &[PitchClass]) -> Vec<PitchClass> {
    let Some(first) = row.first() else { return Vec::new() };
    let axis = 2 * i32::from(first.value());
    row.iter()
        .map(|c| PitchClass::wrap(axis - i32::from(c.value())))
        .collect()
}

/// La série à l'envers.
#[must_use]
pub fn retrograde(row: &[PitchClass]) -> Vec<PitchClass> {
    row.iter().rev().copied().collect()
}

/// La rétrograde du renversement.
#[must_use]
pub fn retrograde_inversion(row: &[PitchClass]) -> Vec<PitchClass> {
    retrograde(&inversion(row))
}

/// Le carré de la série : la ligne `i` est l'originale qui commence sur la note `i` du renversement ; les colonnes,
/// lues de haut en bas, sont les renversements.
#[must_use]
pub fn matrix(row: &[PitchClass]) -> Vec<Vec<PitchClass>> {
    let Some(first) = row.first() else { return Vec::new() };
    inversion(row)
        .iter()
        .map(|start| transpose(row, i32::from(first.interval_to(*start))))
        .collect()
}
