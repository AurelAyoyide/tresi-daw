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

/// Le fichier MIDI de `tracks` au tempo `bpm`, en 4/4 : une piste de tempo, puis une piste par instrument.
pub fn file(bpm: u32, tracks: &[Track]) -> Vec<u8> {
    let mut tempo = TrackWriter::new();
    write_tempo(&mut tempo, bpm);
    let mut chunks = vec![tempo.finish(0)];
    chunks.extend(tracks.iter().map(|t| chunk(TrackWriter::new(), t)));
    smf_type1(u16::try_from(PPQ).unwrap_or(480), &chunks)
}

/// Le fichier MIDI d'un seul instrument : une seule piste, qui porte aussi le tempo. Glissé sur un canal d'un
/// séquenceur (FL Studio…), il se pose en entier sur ce canal.
pub fn single(bpm: u32, track: &Track) -> Vec<u8> {
    let mut writer = TrackWriter::new();
    write_tempo(&mut writer, bpm);
    smf_type1(u16::try_from(PPQ).unwrap_or(480), &[chunk(writer, track)])
}

fn write_tempo(writer: &mut TrackWriter, bpm: u32) {
    writer.meta(0, 0x51, &(60_000_000 / bpm.max(1)).to_be_bytes()[1..]);
    writer.meta(0, 0x58, &[4, 2, 24, 8]);
}

/// Une piste ; à tick égal, une fin de note passe avant un début.
fn chunk(mut writer: TrackWriter, track: &Track) -> Vec<u8> {
    let channel = track.channel & 0x0f;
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
