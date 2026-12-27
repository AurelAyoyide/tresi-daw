//! La série harmonique : les partiels d'une note (la fondamentale, puis 2, 3, 4… fois sa fréquence), que la musique
//! spectrale (Grisey, Murail) prend pour accords, et que l'orchestrateur suit pour espacer les voix : larges en bas,
//! serrées en haut.

use crate::pitch::Pitch;
use tresi_core::num::round_half_up_i32;

/// Le partiel `n` (1 pour la fondamentale) de `fundamental` : la note tempérée la plus proche et l'écart en cents
/// (de −50 à +49) ; `None` au-dessus du MIDI.
#[must_use]
pub fn partial(fundamental: Pitch, n: u16) -> Option<(Pitch, i32)> {
    if n == 0 {
        return None;
    }
    let cents = 1200.0 * f64::from(n).log2();
    let semitones = round_half_up_i32(cents / 100.0);
    let offset = round_half_up_i32(cents) - 100 * semitones;
    Some((fundamental.transpose(semitones)?, offset))
}

/// Les partiels `1` à `count` de `fundamental`, tant qu'ils restent dans le MIDI.
#[must_use]
pub fn series(fundamental: Pitch, count: u16) -> Vec<(Pitch, i32)> {
    (1..=count).map_while(|n| partial(fundamental, n)).collect()
}

/// Un accord spectral : les partiels `partials` de `fundamental`, sans leurs écarts.
#[must_use]
pub fn spectral_chord(fundamental: Pitch, partials: &[u16]) -> Vec<Pitch> {
    partials
        .iter()
        .filter_map(|&n| partial(fundamental, n).map(|(p, _)| p))
        .collect()
}
