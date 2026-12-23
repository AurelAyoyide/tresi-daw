//! La trap en sept pistes (`splitTrapTracks`) : le clap du 3 de chaque mesure a sa piste, la snare garde les coups
//! d'appel et les roulements ; la charleston ouverte quitte la piste charleston. Aucune note ne change.

use tresi_core::time::{STEP_TICKS, STEPS_PER_BAR};

use crate::note::{Note, Rhythm, TrackKey};

const BAR_TICKS: u32 = STEPS_PER_BAR * STEP_TICKS;
const CLAP_TICK: u32 = 8 * STEP_TICKS;

fn is_clap(n: &Note) -> bool {
    n.start_tick % BAR_TICKS == CLAP_TICK && n.velocity >= 100
}

/// Répartit les cinq pistes du moteur en sept.
pub fn seven_tracks(mut rhythm: Rhythm) -> Rhythm {
    let mut take = |key: TrackKey| {
        rhythm
            .tracks
            .iter_mut()
            .find(|(k, _)| *k == key)
            .map_or_else(Vec::new, |(_, notes)| std::mem::take(notes))
    };
    let (kick, snare, hat, perc, bass) = (
        take(TrackKey::Kick),
        take(TrackKey::Snare),
        take(TrackKey::Hat),
        take(TrackKey::Perc),
        take(TrackKey::Bass808),
    );
    let (clap, snare): (Vec<Note>, Vec<Note>) = snare.into_iter().partition(is_clap);
    let (open, hat): (Vec<Note>, Vec<Note>) = hat.into_iter().partition(|n| n.open);
    rhythm.tracks = vec![
        (TrackKey::Kick, kick),
        (TrackKey::Clap, clap),
        (TrackKey::Snare, snare),
        (TrackKey::Hat, hat),
        (TrackKey::OpenHat, open),
        (TrackKey::Perc, perc),
        (TrackKey::Bass808, bass),
    ];
    rhythm
}
