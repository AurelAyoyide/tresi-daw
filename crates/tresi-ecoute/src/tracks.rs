//! Les pistes MIDI d'une boucle.

use crate::midi::{MidiNote, Track};
use tresi_melody::bass::SAMPLE_TO_PITCH;
use tresi_rhythm::{Rhythm, TrackKey};
use tresi_session::groove::Groove;
use tresi_session::harmony::Harmony;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_style::Style;
use tresi_theory::pitch::Pitch;
use tresi_theory::voicing::{Range, minimum_movement};

/// Le nom de chaque instrument de batterie et sa note General MIDI (pour un kit de batterie).
const fn drum(key: TrackKey) -> Option<(&'static str, u8)> {
    match key {
        TrackKey::Kick => Some(("kick", 36)),
        TrackKey::Snare => Some(("snare", 38)),
        TrackKey::Clap => Some(("clap", 39)),
        TrackKey::Hat => Some(("hihat", 42)),
        TrackKey::OpenHat => Some(("openhat", 46)),
        TrackKey::Perc => Some(("perc", 70)),
        TrackKey::Bass808 => None,
    }
}

/// Un échantillon se joue à sa hauteur d'origine sur le do central (60) : c'est la note où un échantillonneur
/// (FL Studio, Ableton…) ne le transpose pas.
const SAMPLE_ROOT: u8 = 60;

/// Comment écrire les hauteurs : pour un kit General MIDI et des instruments de synthèse, ou pour des échantillons
/// posés chacun sur son propre canal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Tout dans un fichier : batterie aux notes General MIDI, basse à sa vraie hauteur.
    GeneralMidi,
    /// Un fichier par instrument : chaque coup de batterie au do central, la 808 à la hauteur de l'échantillon.
    Samples,
}

/// Une piste par instrument de batterie.
fn drums(rhythm: &Rhythm, target: Target) -> Vec<Track> {
    let tracks = rhythm
        .tracks
        .iter()
        .filter_map(|(key, notes)| drum(*key).map(|d| (d, notes)));
    tracks
        .filter(|(_, notes)| !notes.is_empty())
        .map(|((name, general), notes)| {
            let pitch = if target == Target::Samples {
                SAMPLE_ROOT
            } else {
                general
            };
            let notes = notes
                .iter()
                .map(|n| MidiNote {
                    start: n.start_tick,
                    length: n.duration_ticks,
                    pitch,
                    velocity: n.velocity,
                })
                .collect();
            Track {
                name: name.into(),
                channel: 9,
                program: None,
                notes,
            }
        })
        .collect()
}

/// Le nom d'une tonalité, sans dièse ni bémol écrit (« c », « cs » pour do dièse…).
pub fn key_name(key: u64) -> &'static str {
    ["c", "cs", "d", "ds", "e", "f", "fs", "g", "gs", "a", "as", "b"][usize::try_from(key % 12).unwrap_or(0)]
}

/// Toutes les pistes : un instrument de batterie par piste, puis la basse, les accords, la mélodie.
pub fn all(rhythm: &Rhythm, bass: &Layer, chords: &Layer, lead: &Layer, target: Target) -> Vec<Track> {
    let shift = if target == Target::Samples { -SAMPLE_TO_PITCH } else { 0 };
    let mut tracks = drums(rhythm, target);
    tracks.push(layer_track("808", 1, 38, bass, shift));
    tracks.push(layer_track("accords", 2, 89, chords, 0));
    tracks.push(layer_track("melodie", 0, 0, lead, 0));
    tracks
}

fn layer_track(name: &str, channel: u8, program: u8, layer: &Layer, shift: i32) -> Track {
    let notes = layer
        .notes()
        .iter()
        .map(|n| MidiNote {
            start: n.start,
            length: n.length,
            pitch: u8::try_from((i32::from(n.pitch.value()) + shift).clamp(0, 127)).unwrap_or(0),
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
