//! Les pistes MIDI d'une boucle.

use crate::midi::{MidiNote, Track};
use tresi_rhythm::{Rhythm, TrackKey};
use tresi_session::groove::Groove;
use tresi_session::harmony::Harmony;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_style::Style;
use tresi_theory::pitch::Pitch;
use tresi_theory::voicing::{Range, minimum_movement};

/// La note General MIDI de chaque instrument de batterie.
const fn drum_note(key: TrackKey) -> Option<u8> {
    match key {
        TrackKey::Kick => Some(36),
        TrackKey::Snare => Some(38),
        TrackKey::Clap => Some(39),
        TrackKey::Hat => Some(42),
        TrackKey::OpenHat => Some(46),
        TrackKey::Perc => Some(70),
        TrackKey::Bass808 => None,
    }
}

/// Le nom d'une tonalité, sans dièse ni bémol écrit (« c », « cs » pour do dièse…).
pub fn key_name(key: u64) -> &'static str {
    ["c", "cs", "d", "ds", "e", "f", "fs", "g", "gs", "a", "as", "b"][usize::try_from(key % 12).unwrap_or(0)]
}

/// Toutes les pistes : batterie, basse, accords, mélodie.
pub fn all(rhythm: &Rhythm, bass: &Layer, chords: &Layer, lead: &Layer) -> Vec<Track> {
    let drums = rhythm
        .tracks
        .iter()
        .filter_map(|(key, notes)| drum_note(*key).map(|pitch| (pitch, notes)))
        .flat_map(|(pitch, notes)| {
            notes.iter().map(move |n| MidiNote {
                start: n.start_tick,
                length: n.duration_ticks,
                pitch,
                velocity: n.velocity,
            })
        })
        .collect();
    vec![
        Track {
            name: "batterie".into(),
            channel: 9,
            program: None,
            notes: drums,
        },
        layer_track("basse", 1, 38, bass),
        layer_track("accords", 2, 89, chords),
        layer_track("melodie", 0, 0, lead),
    ]
}

fn layer_track(name: &str, channel: u8, program: u8, layer: &Layer) -> Track {
    let notes = layer
        .notes()
        .iter()
        .map(|n| MidiNote {
            start: n.start,
            length: n.length,
            pitch: n.pitch.value(),
            velocity: n.velocity,
        })
        .collect();
    Track {
        name: name.into(),
        channel,
        program: Some(program),
        notes,
    }
}

/// Les accords tenus, chacun disposé au plus près du précédent dans le registre des accords du style.
pub fn chords(style: &Style, groove: Groove, harmony: &Harmony) -> Result<Layer, String> {
    let spec = style
        .roles
        .iter()
        .find(|r| r.role == Role::Chords)
        .ok_or("pas d'accords dans la fiche")?;
    let (low, high) = (Pitch::new(spec.register.min), Pitch::new(spec.register.max));
    let range = Range::new(low.ok_or("registre")?, high.ok_or("registre")?).map_err(|e| e.to_string())?;
    let mut previous = vec![Pitch::new(style.voicing.center).ok_or("centre")?];
    let mut notes = Vec::new();
    for event in harmony.chords() {
        let voices = minimum_movement(&previous, event.chord.classes(), range).map_err(|e| e.to_string())?;
        let (start, length) = (event.start * 120, event.length * 120);
        notes.extend(voices.iter().map(|&pitch| LayerNote {
            start,
            length,
            pitch,
            velocity: 72,
            glide_from: None,
        }));
        previous = voices;
    }
    Layer::new(groove, Role::Chords, notes).map_err(|e| e.to_string())
}
