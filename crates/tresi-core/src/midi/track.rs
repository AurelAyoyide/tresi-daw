//! Une piste MIDI (`MTrk`) : évènements avec leur délai, méta-textes, fin de piste.

use super::event::{TimedEvent, sort_events};
use super::varlen::write_varlen;
use crate::convert::narrow;

/// Écrit le corps d'une piste, puis l'enveloppe `MTrk`.
#[derive(Clone, Debug, Default)]
pub struct TrackWriter {
    body: Vec<u8>,
    last_tick: u32,
}

impl TrackWriter {
    /// Une piste vide.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            body: Vec::new(),
            last_tick: 0,
        }
    }

    /// Un méta-évènement de texte (`FF type longueur texte`) au délai `delta`.
    pub fn meta_text(&mut self, delta: u32, kind: u8, text: &str) {
        self.meta(delta, kind, text.as_bytes());
    }

    /// Un méta-évènement quelconque (`FF type longueur données`) au délai `delta`.
    pub fn meta(&mut self, delta: u32, kind: u8, data: &[u8]) {
        write_varlen(&mut self.body, delta);
        self.body.extend_from_slice(&[0xff, kind]);
        write_varlen(&mut self.body, narrow(data.len()));
        self.body.extend_from_slice(data);
        self.last_tick += delta;
    }

    /// Les évènements datés, triés par tick puis par rang, chacun précédé de son délai.
    pub fn timed(&mut self, mut events: Vec<TimedEvent>) {
        sort_events(&mut events);
        for event in events {
            write_varlen(&mut self.body, event.tick - self.last_tick);
            self.body.extend_from_slice(&event.bytes);
            self.last_tick = event.tick;
        }
    }

    /// La fin de piste, au tick `end` (ou tout de suite si la piste l'a dépassé), puis l'enveloppe `MTrk`.
    #[must_use]
    pub fn finish(mut self, end: u32) -> Vec<u8> {
        write_varlen(&mut self.body, end.saturating_sub(self.last_tick));
        self.body.extend_from_slice(&[0xff, 0x2f, 0x00]);
        let mut out = Vec::with_capacity(self.body.len() + 8);
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(&narrow::<u32, _>(self.body.len()).to_be_bytes());
        out.extend_from_slice(&self.body);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{TimedEvent, TrackWriter};
    use crate::convert::narrow;

    #[test]
    fn note_then_end() {
        let mut track = TrackWriter::new();
        track.meta_text(0, 0x03, "K");
        track.timed(vec![
            TimedEvent::short(120, 0, 0x80, 60, 0),
            TimedEvent::short(0, 2, 0x90, 60, 100),
        ]);
        let bytes = track.finish(480);
        let body = [
            0x00, 0xff, 0x03, 0x01, b'K', 0x00, 0x90, 60, 100, 0x78, 0x80, 60, 0, 0x82, 0x68, 0xff, 0x2f, 0x00,
        ];
        assert_eq!(&bytes[..4], b"MTrk");
        assert_eq!(&bytes[4..8], &narrow::<u32, _>(body.len()).to_be_bytes());
        assert_eq!(&bytes[8..], &body);
    }
}
