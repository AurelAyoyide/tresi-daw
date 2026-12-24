//! Le placement des accords sur la boucle.
//!
//! Chaque accord dure ce que la fiche a tiré ([`ChordPace`]) : une mesure de mélodie (une mesure de batterie en
//! ressenti normal, deux en mi-vitesse), une mesure de batterie, ou toute la boucle pour le premier accord tenu. La
//! suite se répète jusqu'à remplir la boucle. Une suite plus longue que les mesures disponibles voit ses accords
//! raccourcis de moitié, autant de fois qu'il faut, jamais sous un temps.

use tresi_session::groove::Groove;
use tresi_session::harmony::ChordEvent;
use tresi_style::record::{ChordPace, ChordStep, Progression};
use tresi_theory::chord::Chord;
use tresi_theory::pitch::PitchClass;

/// La durée d'un accord, en pas, pour une suite de `count` accords sur `groove` à l'allure `pace`.
#[must_use]
pub fn chord_steps(groove: Groove, count: usize, pace: ChordPace) -> u32 {
    let meter = groove.meter();
    let floor = meter.steps_per_beat();
    let bar = match pace {
        ChordPace::MelodyBar => meter.steps_per_bar() * groove.feel().divisor(),
        ChordPace::DrumBar => meter.steps_per_bar(),
        ChordPace::Held => groove.loop_steps(),
    };
    let mut steps = bar.min(groove.loop_steps());
    while steps / 2 >= floor && usize::try_from(groove.loop_steps() / steps).is_ok_and(|slots| slots < count) {
        steps /= 2;
    }
    steps
}

/// Les accords de `progression` sur la tonique `tonic`, placés de bout en bout sur la boucle de `groove` à l'allure
/// `pace` ; tenu, seul le premier accord joue.
#[must_use]
pub fn progression(progression: &Progression, tonic: PitchClass, groove: Groove, pace: ChordPace) -> Vec<ChordEvent> {
    let used = if pace == ChordPace::Held {
        1
    } else {
        progression.chords.len()
    };
    let chords: Vec<Chord> = progression
        .chords
        .iter()
        .take(used)
        .map(|&step| chord(progression, step, tonic))
        .collect();
    let length = chord_steps(groove, chords.len(), pace);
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
