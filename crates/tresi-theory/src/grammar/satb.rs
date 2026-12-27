//! L'harmonie à quatre voix (soprano, alto, ténor, basse), l'exercice des conservatoires et le choral de Bach.
//!
//! - chaque voix reste dans sa tessiture ;
//! - l'écart : au plus une octave entre soprano et alto, et entre alto et ténor ; la basse peut s'éloigner ;
//! - pas de croisement : chaque voix reste sous celle du dessus ;
//! - pas de quintes ni d'octaves parallèles entre deux accords (voir [`super::counterpoint`]) ;
//! - la sensible n'est jamais doublée : elle doit monter, deux voix qui montent vers la tonique feraient une octave
//!   parallèle.

use super::counterpoint::parallel_perfects;
use crate::instrument::{Instrument, playable};
use crate::pitch::{OCTAVE, Pitch, PitchClass};

/// Un accord à quatre voix, de la basse au soprano.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Satb {
    /// Basse, ténor, alto, soprano.
    pub voices: [Pitch; 4],
}

/// Une faute d'écriture à quatre voix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SatbFault {
    /// Une voix (0 basse … 3 soprano) hors de sa tessiture.
    OutOfRange(usize),
    /// Plus d'une octave entre deux voix hautes voisines (la voix du dessous est donnée).
    Spacing(usize),
    /// Une voix passe au-dessus de celle du dessus (la voix du dessous est donnée).
    Crossing(usize),
    /// La sensible est doublée.
    DoubledLeadingTone,
    /// Quintes ou octaves parallèles entre deux voix.
    ParallelPerfect(usize, usize),
}

const VOICES: [Instrument; 4] = [
    Instrument::BassVoice,
    Instrument::Tenor,
    Instrument::Alto,
    Instrument::Soprano,
];

/// Les fautes d'un accord seul, dans la tonalité de `tonic`.
#[must_use]
pub fn check_chord(chord: &Satb, tonic: PitchClass) -> Vec<SatbFault> {
    let v = chord.voices;
    let mut faults: Vec<SatbFault> = (0..4)
        .filter(|&i| !playable(VOICES[i], &[v[i]]))
        .map(SatbFault::OutOfRange)
        .collect();
    for i in 0..3 {
        if v[i] > v[i + 1] {
            faults.push(SatbFault::Crossing(i));
        } else if i > 0 && v[i + 1].distance(v[i]) > OCTAVE {
            faults.push(SatbFault::Spacing(i));
        }
    }
    let leading = tonic.transpose(-1);
    if v.iter().filter(|p| p.class() == leading).count() > 1 {
        faults.push(SatbFault::DoubledLeadingTone);
    }
    faults
}

/// Les fautes de l'enchaînement de `previous` à `next` (les deux accords sont aussi vérifiés seuls).
#[must_use]
pub fn check_progression(previous: &Satb, next: &Satb, tonic: PitchClass) -> Vec<SatbFault> {
    let mut faults = check_chord(next, tonic);
    faults.extend(
        parallel_perfects(&previous.voices, &next.voices)
            .into_iter()
            .map(|(a, b)| SatbFault::ParallelPerfect(a, b)),
    );
    faults
}
