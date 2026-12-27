//! L'orchestration : quel instrument joue quelle ligne, et comment espacer un accord pour qu'il sonne clair.
//!
//! - [`low_interval_limit`] : sous une certaine note, un intervalle serré devient boueux ; les limites sont celles
//!   des écoles d'arrangement (Berklee), valeurs d'usage ;
//! - [`muddy`] : les intervalles d'un accord sous leur limite ;
//! - [`suited`] : les instruments qui jouent toute une ligne dans leur registre aisé ;
//! - [`assign`] : un instrument par voix d'un accord, de la basse au dessus.

use crate::instrument::{Instrument, comfortable, compass};
use crate::pitch::Pitch;

/// La note la plus grave (MIDI) où l'intervalle `semitones` (1 à 11) sonne encore clair entre les deux voix du bas ;
/// 0 pour l'unisson et l'octave, qui sonnent partout.
#[must_use]
pub const fn low_interval_limit(semitones: u8) -> u8 {
    match semitones % 12 {
        1 => 52,
        2 => 51,
        3 => 48,
        4 => 46,
        5 => 45,
        6 => 47,
        7 => 34,
        8 => 43,
        9..=11 => 41,
        _ => 0,
    }
}

/// Les places (la voix du dessous) des intervalles voisins de `voicing` (du grave à l'aigu) dont la note grave est
/// sous la limite de l'intervalle.
#[must_use]
pub fn muddy(voicing: &[Pitch]) -> Vec<usize> {
    voicing
        .windows(2)
        .enumerate()
        .filter(|(_, w)| {
            let gap = w[1].distance(w[0]);
            gap < 12 && w[0].min(w[1]).value() < low_interval_limit(gap)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Les instruments qui jouent toute la ligne `line` dans leur registre aisé.
#[must_use]
pub fn suited(line: &[Pitch]) -> Vec<Instrument> {
    Instrument::ALL.into_iter().filter(|&i| comfortable(i, line)).collect()
}

/// Un instrument de `pool` pour chaque voix de `voicing`, de la plus grave à la plus aiguë : chacun joue sa note
/// dans son registre aisé, aucun ne sert deux fois, et chaque voix, de la basse au dessus, prend le plus grave des instruments libres qui la
/// jouent ; `None` si
/// une voix reste sans instrument.
#[must_use]
pub fn assign(voicing: &[Pitch], pool: &[Instrument]) -> Option<Vec<Instrument>> {
    let mut sorted = voicing.to_vec();
    sorted.sort_unstable();
    let mut free = pool.to_vec();
    let mut out = Vec::with_capacity(sorted.len());
    for note in sorted {
        let place = (0..free.len())
            .filter(|&k| comfortable(free[k], &[note]))
            .min_by_key(|&k| compass(free[k]).comfortable.0)?;
        out.push(free.remove(place));
    }
    Some(out)
}
