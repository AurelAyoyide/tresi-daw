//! Une boucle lue dans un `complet.mid` : son tempo, sa longueur, et une partie par piste nommée.

use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

/// Une note : départ et durée en ticks, hauteur, force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub start: u32,
    pub len: u32,
    pub key: u8,
    pub vel: u8,
}

/// Une piste de la boucle : son nom (`kick`, `808`, `melodie`…) et ses notes, triées par départ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub notes: Vec<Note>,
}

/// Une boucle complète.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    /// Tempo, en battements par minute.
    pub bpm: f64,
    /// Ticks par noire.
    pub ppq: u32,
    /// Longueur de la boucle en ticks, arrondie à la mesure.
    pub ticks: u32,
    pub parts: Vec<Part>,
}

impl Song {
    /// Lit un fichier MIDI ; rend un message lisible s'il n'est pas lisible.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let smf = Smf::parse(bytes).map_err(|e| format!("MIDI illisible : {e}"))?;
        let Timing::Metrical(ppq) = smf.header.timing else {
            return Err("MIDI sans ticks par noire".into());
        };
        let ppq = u32::from(ppq.as_int());
        let mut bpm = 120.0;
        let mut parts = Vec::new();
        for track in &smf.tracks {
            let (part, tempo) = read_track(track);
            if let Some(t) = tempo {
                bpm = t;
            }
            if !part.notes.is_empty() {
                parts.push(part);
            }
        }
        let end = parts
            .iter()
            .flat_map(|p| &p.notes)
            .map(|n| n.start + n.len)
            .max()
            .unwrap_or(0);
        let bar = 4 * ppq;
        let ticks = end.div_ceil(bar).max(1) * bar;
        Ok(Self { bpm, ppq, ticks, parts })
    }

    /// Les secondes d'un tick.
    pub fn seconds_per_tick(&self) -> f64 {
        60.0 / self.bpm / f64::from(self.ppq)
    }
}

/// Une piste : son nom, ses notes (chaque note-on fermée par son note-off), et le tempo si elle le porte.
fn read_track(track: &[midly::TrackEvent<'_>]) -> (Part, Option<f64>) {
    let mut name = String::new();
    let mut tempo = None;
    let mut open: Vec<(u8, u32, u8)> = Vec::new();
    let mut notes = Vec::new();
    let mut now = 0u32;
    for event in track {
        now += event.delta.as_int();
        match event.kind {
            TrackEventKind::Meta(MetaMessage::TrackName(bytes)) => name = String::from_utf8_lossy(bytes).into_owned(),
            TrackEventKind::Meta(MetaMessage::Tempo(us)) => tempo = Some(60_000_000.0 / f64::from(us.as_int())),
            TrackEventKind::Midi { message, .. } => match message {
                MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => open.push((key.as_int(), now, vel.as_int())),
                MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                    if let Some(i) = open.iter().position(|o| o.0 == key.as_int()) {
                        let (key, start, vel) = open.remove(i);
                        notes.push(Note {
                            start,
                            len: now - start,
                            key,
                            vel,
                        });
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    notes.sort_by_key(|n| (n.start, n.key));
    (Part { name, notes }, tempo)
}

#[cfg(test)]
mod tests {
    use super::Song;

    /// Un MIDI minimal : 480 ticks par noire, 140 BPM, une piste « kick » avec deux coups.
    fn kick_file() -> Vec<u8> {
        let mut track = vec![0x00, 0xff, 0x03, 4, b'k', b'i', b'c', b'k'];
        track.extend([0x00, 0xff, 0x51, 0x03, 0x06, 0x8a, 0x1b]);
        track.extend([0x00, 0x90, 60, 100, 0x60, 0x80, 60, 0]);
        track.extend([0x83, 0x00, 0x90, 60, 90, 0x60, 0x80, 60, 0, 0x00, 0xff, 0x2f, 0x00]);
        let mut out = b"MThd\0\0\0\x06\0\x01\0\x01\x01\xe0MTrk".to_vec();
        out.extend(u32::try_from(track.len()).unwrap_or_default().to_be_bytes());
        out.extend(track);
        out
    }

    #[test]
    fn reads_tempo_names_and_notes() {
        let song = Song::parse(&kick_file()).expect("MIDI");
        assert_eq!(song.ppq, 480);
        assert!((song.bpm - 140.0).abs() < 0.01, "{}", song.bpm);
        assert_eq!(song.parts.len(), 1);
        assert_eq!(song.parts[0].name, "kick");
        let starts: Vec<u32> = song.parts[0].notes.iter().map(|n| n.start).collect();
        assert_eq!(starts, [0, 480]);
        assert_eq!(song.ticks, 4 * 480, "une mesure");
    }

    #[test]
    fn refuses_what_is_not_midi() {
        assert!(Song::parse(b"pas un MIDI").is_err());
    }
}
