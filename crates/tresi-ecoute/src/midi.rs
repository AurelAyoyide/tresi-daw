//! Les pistes d'écoute, écrites avec le MIDI de `tresi-core` : une piste de tempo, puis une piste par couche. Le jeu
//! de l'instrument (les glissés de la 808) y est écrit en pitch bend, avec son amplitude (RPN 0) en tête de piste.

use tresi_core::midi::{TimedEvent, TrackWriter, smf_type1};
use tresi_core::time::PPQ;
use tresi_session::groove::Meter;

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
    /// La courbe de hauteur du canal : (tick, cents) ; vide pour un jeu droit.
    pub bends: Vec<(u32, i32)>,
    /// L'amplitude du pitch bend, en demi-tons.
    pub bend_range: u8,
}

/// Le fichier MIDI de `tracks` au tempo `bpm`, dans la mesure `meter` : une piste de tempo, puis une piste par instrument.
pub fn file(bpm: u32, meter: Meter, tracks: &[Track]) -> Vec<u8> {
    let mut tempo = TrackWriter::new();
    write_tempo(&mut tempo, bpm, meter);
    let mut chunks = vec![tempo.finish(0)];
    chunks.extend(tracks.iter().map(|t| chunk(TrackWriter::new(), t)));
    smf_type1(u16::try_from(PPQ).unwrap_or(480), &chunks)
}

/// Le fichier MIDI d'un seul instrument : une seule piste, qui porte aussi le tempo. Glissé sur un canal d'un
/// séquenceur (FL Studio…), il se pose en entier sur ce canal.
pub fn single(bpm: u32, meter: Meter, track: &Track) -> Vec<u8> {
    let mut writer = TrackWriter::new();
    write_tempo(&mut writer, bpm, meter);
    smf_type1(u16::try_from(PPQ).unwrap_or(480), &[chunk(writer, track)])
}

fn write_tempo(writer: &mut TrackWriter, bpm: u32, meter: Meter) {
    writer.meta(0, 0x51, &(60_000_000 / bpm.max(1)).to_be_bytes()[1..]);
    writer.meta(0, 0x58, &meter.midi());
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
    if !track.bends.is_empty() {
        events.extend(bend_events(track, channel));
    }
    let end = events.iter().map(|e| e.tick).max().unwrap_or(0);
    writer.timed(events);
    writer.finish(end)
}

/// L'amplitude du pitch bend (RPN 0, puis RPN nul), puis chaque point de la courbe : à tick égal, après une fin de
/// note et avant un début.
fn bend_events(track: &Track, channel: u8) -> Vec<TimedEvent> {
    let rpn = [
        (101, 0),
        (100, 0),
        (6, track.bend_range),
        (38, 0),
        (101, 127),
        (100, 127),
    ];
    let mut out: Vec<TimedEvent> = rpn
        .iter()
        .map(|&(cc, v)| TimedEvent::short(0, 0, 0xb0 | channel, cc, v))
        .collect();
    let full = f64::from(track.bend_range.max(1)) * 100.0;
    for &(tick, cents) in &track.bends {
        let value = (8192.0 + f64::from(cents) / full * 8191.0).clamp(0.0, 16383.0);
        let value = u16::try_from(tresi_core::convert::int(tresi_core::num::round_half_up(value))).unwrap_or(8192);
        out.push(TimedEvent::short(
            tick,
            1,
            0xe0 | channel,
            u8::try_from(value & 127).unwrap_or(0),
            u8::try_from(value >> 7).unwrap_or(64),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Meter, MidiNote, Track, single};

    #[test]
    fn a_glide_is_written_as_pitch_bend_with_its_range() {
        let track = Track {
            name: "808".into(),
            channel: 1,
            program: None,
            notes: vec![MidiNote {
                start: 0,
                length: 480,
                pitch: 36,
                velocity: 100,
            }],
            bends: vec![(0, -1200), (45, -600), (90, 0)],
            bend_range: 12,
        };
        let bytes = single(140, Meter::FOUR_FOUR, &track);
        let has = |w: [u8; 3]| bytes.windows(3).any(|x| x == w);
        assert!(
            has([0xb1, 101, 0]) && has([0xb1, 100, 0]) && has([0xb1, 6, 12]),
            "amplitude de 12 demi-tons"
        );
        assert!(has([0xe1, 1, 0]), "une octave plus bas : 8192 - 8191");
        assert!(
            has([0xe1, 1, 32]),
            "une demi-octave plus bas : 8192 - 4095,5, arrondi à 4097"
        );
        assert!(has([0xe1, 0, 64]), "retour au centre");
    }

    #[test]
    fn a_dry_track_writes_no_bend() {
        let track = Track {
            name: "melodie".into(),
            channel: 0,
            program: Some(0),
            notes: vec![MidiNote {
                start: 0,
                length: 480,
                pitch: 72,
                velocity: 90,
            }],
            bends: Vec::new(),
            bend_range: 2,
        };
        // Après les en-têtes du fichier et de la piste (22 octets) : la résolution 480 s'écrit 01 e0.
        let events = &single(140, Meter::FOUR_FOUR, &track)[22..];
        assert!(
            !events.windows(2).any(|w| w == [0xb0, 6] || w[0] == 0xe0),
            "ni amplitude ni courbe : {events:02x?}"
        );
    }
}
