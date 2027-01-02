//! L'export MIDI de la rythmique (`buildRhythmMidi`) : une piste de tempo, puis une piste par instrument.
//!
//! La batterie joue C5 (60) ; la 808 joue ses vraies notes, ses glissés écrits en pitch bend (amplitude 12 demi-tons).

use tresi_core::convert::{narrow, tick};
use tresi_core::midi::{TimedEvent, TrackWriter, smf_type1};
use tresi_core::num::{clamp, round_half_up as round};
use tresi_core::time::GLIDE_TICKS;

use crate::error::RhythmError;
use crate::names::track_name;
use crate::note::{Note, Rhythm, TrackKey};

/// Amplitude du pitch bend, en demi-tons.
const BEND_RANGE: u8 = 12;

/// Fichier MIDI de type 1 : la piste de tempo, puis les pistes demandées (toutes si `None`) ; le canal de chaque
/// piste suit l'ordre des pistes du style.
///
/// # Errors
///
/// [`RhythmError::UnknownTrack`] si la liste est vide ou nomme une piste que le style n'a pas.
///
/// # Panics
///
/// Si la boucle n'a pas été faite par le moteur et sort du format MIDI : `ppq` au-delà de 65 535, plus de 16 pistes.
/// Une boucle rendue par [`crate::generate`] n'y arrive jamais (480 et 7 au plus).
pub fn rhythm_midi(rhythm: &Rhythm, keys: Option<&[TrackKey]>) -> Result<Vec<u8>, RhythmError> {
    let all: Vec<TrackKey> = rhythm.tracks.iter().map(|(k, _)| *k).collect();
    let keys = keys.unwrap_or(&all);
    if keys.is_empty() || keys.iter().any(|k| !all.contains(k)) {
        return Err(RhythmError::UnknownTrack);
    }
    let mut tracks = vec![tempo_track(rhythm)];
    for key in keys {
        let channel = narrow(all.iter().position(|k| k == key).unwrap_or_default());
        tracks.push(note_track(rhythm, *key, channel));
    }
    Ok(smf_type1(narrow(rhythm.ppq), &tracks))
}

fn tempo_track(r: &Rhythm) -> Vec<u8> {
    let us_per_beat = tick(round(60_000_000.0 / f64::from(r.tempo)));
    let mut track = TrackWriter::new();
    track.meta_text(0, 0x03, "Tempo");
    track.meta(0, 0x51, &us_per_beat.to_be_bytes()[1..]);
    track.meta(0, 0x58, &[4, 2, 24, 8]);
    let text = format!(
        "Tresi rhythm engine {} | {} | seed {}",
        r.engine_version,
        r.style.id(),
        r.seed
    );
    track.meta_text(0, 0x01, &text);
    track.finish(r.loop_ticks)
}

fn note_track(r: &Rhythm, key: TrackKey, channel: u8) -> Vec<u8> {
    let mut track = TrackWriter::new();
    track.meta_text(0, 0x03, track_name(r.style, key));
    let mut timed = Vec::new();
    if key == TrackKey::Bass808 {
        // Amplitude du pitch bend : 12 demi-tons (RPN 0), puis RPN nul.
        for (cc, value) in [(101, 0), (100, 0), (6, BEND_RANGE), (38, 0), (101, 127), (100, 127)] {
            timed.push(TimedEvent::short(0, 0, 0xb0 | channel, cc, value));
        }
    }
    for note in r.track(key).unwrap_or_default() {
        push_note(&mut timed, note, channel);
    }
    track.timed(timed);
    track.finish(r.loop_ticks)
}

fn push_note(timed: &mut Vec<TimedEvent>, n: &Note, channel: u8) {
    let pitch = narrow(n.midi & 127);
    timed.push(TimedEvent::short(
        n.start_tick,
        2,
        0x90 | channel,
        pitch,
        n.velocity & 127,
    ));
    timed.push(TimedEvent::short(
        n.start_tick + n.duration_ticks,
        0,
        0x80 | channel,
        pitch,
        0,
    ));
    if let Some(from) = n.glide_from {
        push_glide(timed, n, from, channel);
    }
}

/// Le glissé : le bend part de la note d'avant et revient au centre, en 7 pas.
fn push_glide(timed: &mut Vec<TimedEvent>, n: &Note, glide_from: i32, channel: u8) {
    let offset = clamp(f64::from(glide_from - n.midi) / f64::from(BEND_RANGE), -1.0, 1.0);
    let from = round(8192.0 + offset * 8191.0);
    let span = f64::from(GLIDE_TICKS).min(6.0_f64.max(f64::from(n.duration_ticks) - 1.0));
    for i in 0..=6 {
        let step = f64::from(i) / 6.0;
        let value = tick(16383.0_f64.min(round(from + (8192.0 - from) * step)));
        let at = n.start_tick + tick(round((span * f64::from(i)) / 6.0));
        timed.push(TimedEvent::short(
            at,
            1,
            0xe0 | channel,
            narrow(value & 127),
            narrow((value >> 7) & 127),
        ));
    }
}
