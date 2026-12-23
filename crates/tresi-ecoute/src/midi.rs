//! Les pistes d'écoute, écrites avec le MIDI de `tresi-core` : une piste de tempo, puis une piste par couche. Les
//! glissés de 808 n'y sont pas : chaque note sonne à sa hauteur d'arrivée.

use tresi_core::midi::{TimedEvent, TrackWriter, smf_type1};
use tresi_core::time::PPQ;

/// Une note d'une piste, en ticks.
#[derive(Clone, Copy, Debug)]
pub struct MidiNote {
    pub start: u32,
    pub length: u32,
    pub pitch: u8,
    pub velocity: u8,
}

/// Une piste : son nom, son canal (9 pour la batterie), son instrument General MIDI, ses notes.
pub struct Track {
    pub name: String,
    pub channel: u8,
    pub program: Option<u8>,
    pub notes: Vec<MidiNote>,
}

/// Le fichier MIDI de `tracks` au tempo `bpm`, en 4/4.
pub fn file(bpm: u32, tracks: &[Track]) -> Vec<u8> {
    let mut tempo = TrackWriter::new();
    tempo.meta(0, 0x51, &(60_000_000 / bpm.max(1)).to_be_bytes()[1..]);
    tempo.meta(0, 0x58, &[4, 2, 24, 8]);
    let mut chunks = vec![tempo.finish(0)];
    chunks.extend(tracks.iter().map(chunk));
    smf_type1(u16::try_from(PPQ).unwrap_or(480), &chunks)
}

/// Une piste ; à tick égal, une fin de note passe avant un début.
fn chunk(track: &Track) -> Vec<u8> {
    let channel = track.channel & 0x0f;
    let mut writer = TrackWriter::new();
    writer.meta_text(0, 0x03, &track.name);
    let mut events = Vec::with_capacity(track.notes.len() * 2 + 1);
    if let Some(program) = track.program {
        events.push(TimedEvent {
            tick: 0,
            order: 0,
            bytes: vec![0xc0 | channel, program & 0x7f],
        });
    }
    for n in &track.notes {
        events.push(TimedEvent::short(
            n.start,
            2,
            0x90 | channel,
            n.pitch & 0x7f,
            n.velocity.clamp(1, 127),
        ));
        events.push(TimedEvent::short(
            n.start + n.length.max(1),
            1,
            0x80 | channel,
            n.pitch & 0x7f,
            0,
        ));
    }
    let end = events.iter().map(|e| e.tick).max().unwrap_or(0);
    writer.timed(events);
    writer.finish(end)
}
