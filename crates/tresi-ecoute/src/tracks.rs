//! Les pistes MIDI d'une boucle.

use crate::midi::{MidiNote, Track};
use tresi_melody::bass::SAMPLE_TO_PITCH;
use tresi_rhythm::{Rhythm, Style as RhythmStyle, TrackKey};
use tresi_session::groove::Groove;
use tresi_session::harmony::Harmony;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_style::Style;
use tresi_theory::pitch::Pitch;
use tresi_theory::voicing::{Range, minimum_movement};

/// Le nom de chaque instrument de batterie.
const fn drum(key: TrackKey) -> Option<&'static str> {
    match key {
        TrackKey::Kick => Some("kick"),
        TrackKey::Snare => Some("snare"),
        TrackKey::Clap => Some("clap"),
        TrackKey::Hat => Some("hihat"),
        TrackKey::OpenHat => Some("openhat"),
        TrackKey::Perc => Some("perc"),
        TrackKey::Bass808 => None,
    }
}

/// Un one-shot de batterie se joue au do central (60, C5 dans FL Studio) : c'est la note où un échantillonneur ne le
/// transpose pas. Une variation voulue (un roulement de hihat qui monte ou descend) s'en écarte d'une octave au plus.
pub const SAMPLE_ROOT: u8 = 60;

/// Une piste par instrument de batterie, chaque coup à la hauteur que la rythmique lui donne (le do central, sauf
/// variation voulue).
fn drums(rhythm: &Rhythm) -> Vec<Track> {
    let tracks = rhythm
        .tracks
        .iter()
        .filter_map(|(key, notes)| drum(*key).map(|name| (name, notes)));
    tracks
        .filter(|(_, notes)| !notes.is_empty())
        .map(|(name, notes)| {
            let hit = |n: &tresi_rhythm::Note| MidiNote {
                start: n.start_tick,
                length: n.duration_ticks,
                pitch: u8::try_from(n.midi.clamp(0, 127)).unwrap_or(SAMPLE_ROOT),
                velocity: n.velocity,
            };
            Track {
                name: name.into(),
                channel: 9,
                program: None,
                notes: notes.iter().map(hit).collect(),
            }
        })
        .collect()
}

/// Le nom d'une tonalité, sans dièse ni bémol écrit (« c », « cs » pour do dièse…).
pub fn key_name(key: u64) -> &'static str {
    ["c", "cs", "d", "ds", "e", "f", "fs", "g", "gs", "a", "as", "b"][usize::try_from(key % 12).unwrap_or(0)]
}

/// Toutes les pistes : un instrument de batterie par piste, puis la basse, les accords, la mélodie. La basse est
/// écrite pour un échantillon accordé sur do (une 808, ou la basse du boom bap) : elle sonne à sa vraie hauteur.
pub fn all(rhythm: &Rhythm, bass: &Layer, chords: &Layer, lead: &Layer) -> Vec<Track> {
    let bass_name = if rhythm.style == RhythmStyle::BoomBap {
        "basse"
    } else {
        "808"
    };
    let mut tracks = drums(rhythm);
    tracks.push(layer_track(bass_name, 1, 38, bass, -SAMPLE_TO_PITCH));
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

#[cfg(test)]
mod tests {
    use super::{SAMPLE_ROOT, all};
    use tresi_session::layer::{Layer, Role};

    /// Toutes les versions de rythme de chaque style : chaque coup reste autour du C5 (une octave au plus, pour une
    /// variation voulue). Aujourd'hui, la rythmique ne joue aucune variation de hauteur : tous sont au C5.
    #[test]
    fn every_drum_hit_stays_around_c5() {
        for style in [
            tresi_rhythm::Style::Drill,
            tresi_rhythm::Style::BoomBap,
            tresi_rhythm::Style::Trap,
        ] {
            for &version in style.accepted_versions() {
                for seed in 1..20_u32 {
                    let tempo = if style == tresi_rhythm::Style::BoomBap { 90 } else { 140 };
                    let code = format!("{}-{version}-{seed}-{tempo}-{}-0", style.id(), (seed * 13) % 101);
                    let rhythm = tresi_rhythm::generate(&tresi_rhythm::parse_code(&code).expect("code"));
                    let empty = |role| Layer::new(rhythm.groove, role, Vec::new()).expect("couche");
                    let (bass, chords, lead) = (empty(Role::Bass), empty(Role::Chords), empty(Role::Lead));
                    for track in all(&rhythm, &bass, &chords, &lead).iter().filter(|t| t.channel == 9) {
                        let around = track.notes.iter().all(|n| n.pitch.abs_diff(SAMPLE_ROOT) <= 12);
                        assert!(around, "{code} : {} loin du C5", track.name);
                        let on = track.notes.iter().all(|n| n.pitch == SAMPLE_ROOT);
                        assert!(on, "{code} : {} hors du C5", track.name);
                    }
                }
            }
        }
    }
}
