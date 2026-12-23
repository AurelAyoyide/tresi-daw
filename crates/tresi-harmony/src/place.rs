//! Le placement des accords sur la boucle.
//!
//! Chaque accord dure une mesure de mélodie : une mesure de batterie en ressenti normal, deux en mi-vitesse (la
//! mélodie respire sur la pulsation lente). La suite se répète jusqu'à remplir la boucle. Une suite plus longue que
//! les mesures disponibles voit ses accords raccourcis de moitié, autant de fois qu'il faut, jamais sous un temps.

use tresi_session::groove::Groove;
use tresi_session::harmony::ChordEvent;
use tresi_style::record::{ChordStep, Progression};
use tresi_theory::chord::Chord;
use tresi_theory::pitch::PitchClass;

/// La durée d'un accord, en pas, pour une suite de `count` accords sur `groove`.
#[must_use]
pub fn chord_steps(groove: Groove, count: usize) -> u32 {
    let meter = groove.meter();
    let floor = meter.steps_per_beat();
    let mut steps = (meter.steps_per_bar() * groove.feel().divisor()).min(groove.loop_steps());
    while steps / 2 >= floor && usize::try_from(groove.loop_steps() / steps).is_ok_and(|slots| slots < count) {
        steps /= 2;
    }
    steps
}

/// Les accords de `progression` sur la tonique `tonic`, placés de bout en bout sur la boucle de `groove`.
#[must_use]
pub fn progression(progression: &Progression, tonic: PitchClass, groove: Groove) -> Vec<ChordEvent> {
    let chords: Vec<Chord> = progression
        .chords
        .iter()
        .map(|&step| chord(progression, step, tonic))
        .collect();
    let length = chord_steps(groove, chords.len());
    (0..groove.loop_steps() / length)
        .zip(chords.iter().cycle())
        .map(|(slot, chord)| ChordEvent {
            start: slot * length,
            length,
            chord: chord.clone(),
        })
        .collect()
}

fn chord(progression: &Progression, step: ChordStep, tonic: PitchClass) -> Chord {
    let scale = progression.scale.scale();
    let degree = usize::from(step.degree) % scale.len();
    let root = tonic.transpose(i32::from(scale.intervals[degree]) + i32::from(step.alter));
    Chord {
        root,
        intervals: step.kind.intervals().to_vec(),
    }
}
