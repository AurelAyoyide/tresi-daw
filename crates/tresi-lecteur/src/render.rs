//! Le rendu d'une boucle en son : chaque piste jouée par son échantillon ou par le synthé, mêlée en mono. La boucle
//! se referme sur elle-même : ce qui sonne après la fin revient au début, comme en lecture en boucle.

use std::sync::Arc;

use tresi_core::convert::count;

use crate::instrument::Instrument;
use crate::kind::{Kind, Timbre};
use crate::library::Sample;
use crate::song::{Note, Part, Song};
use crate::synth::tone;

/// Comment une piste joue : son, volume (0 à 1), et si on l'entend (muette, ou une autre en solo).
#[derive(Clone, Debug)]
pub struct Voice {
    pub kind: Kind,
    pub sample: Option<Arc<Sample>>,
    /// L'instrument d'une piste mélodique ; le synthé intégré s'il n'y en a pas.
    pub instrument: Option<Arc<Instrument>>,
    pub gain: f64,
    pub audible: bool,
}

/// Le temps d'une boucle, converti en échantillons de sortie.
struct Clock {
    rate: f64,
    seconds_per_tick: f64,
    len: usize,
}

impl Clock {
    fn at(&self, tick: u32) -> usize {
        count(tresi_core::num::round_half_up(
            f64::from(tick) * self.seconds_per_tick * self.rate,
        ))
    }
}

/// La boucle rendue, à `rate` échantillons par seconde.
pub fn render(song: &Song, voices: &[Voice], rate: u32) -> Vec<f64> {
    let spt = song.seconds_per_tick();
    let mut clock = Clock {
        rate: f64::from(rate),
        seconds_per_tick: spt,
        len: 0,
    };
    clock.len = clock.at(song.ticks).max(1);
    let mut out = vec![0.0; clock.len];
    for (part, voice) in song.parts.iter().zip(voices) {
        if !voice.audible || voice.gain <= 0.0 {
            continue;
        }
        match (voice.kind, &voice.sample) {
            (Kind::Bass808, Some(s)) => bass(&mut out, &clock, part, s, voice.gain),
            (Kind::Tone(t), _) => tones(&mut out, &clock, part, voice, t),
            (kind, Some(s)) => drums(&mut out, &clock, part, s, voice.gain, kind == Kind::OpenHat),
            (_, None) => {}
        }
    }
    for x in &mut out {
        *x = (*x * 0.8).tanh();
    }
    out
}

/// Une piste mélodique : sur son instrument, chaque note prend l'échantillon le plus proche, accordé à sa hauteur et
/// relâché en 120 ms après sa fin ; sans instrument, le synthé intégré.
fn tones(out: &mut [f64], clock: &Clock, part: &Part, voice: &Voice, timbre: Timbre) {
    let rate = u32::try_from(count(clock.rate.floor())).unwrap_or(48_000);
    let release = count((0.12 * clock.rate).floor()).max(1);
    for n in &part.notes {
        let seconds = f64::from(n.len) * clock.seconds_per_tick;
        let Some((key, s)) = voice.instrument.as_ref().and_then(|i| i.zone(n.key)) else {
            add(
                out,
                clock.at(n.start),
                &tone(timbre, n.key, force(n, voice.gain) * 0.5, seconds, rate),
            );
            continue;
        };
        let step = 2f64.powf((f64::from(n.key) - f64::from(key)) / 12.0) * f64::from(s.rate) / clock.rate;
        let held = count((seconds * clock.rate).floor());
        let span = (held + release).min(count((real(s.data.len()) / step).floor()));
        let level = force(n, voice.gain) * 0.6;
        let sound: Vec<f64> = (0..span)
            .map(|k| {
                let fade = if k > held {
                    1.0 - real(k - held) / real(release)
                } else {
                    1.0
                };
                read(&s.data, real(k) * step) * level * fade
            })
            .collect();
        add(out, clock.at(n.start), &sound);
    }
}

fn force(n: &Note, gain: f64) -> f64 {
    f64::from(n.vel) / 127.0 * gain
}

/// Ajoute `sound` à partir de `at`, en revenant au début de la boucle.
fn add(out: &mut [f64], at: usize, sound: &[f64]) {
    let len = out.len();
    for (i, x) in sound.iter().enumerate() {
        out[(at + i) % len] += x;
    }
}

/// La valeur d'un échantillon à une position fractionnaire (interpolation linéaire), 0 au-delà de sa fin.
fn read(data: &[f64], pos: f64) -> f64 {
    let i = count(pos.floor());
    let frac = pos - pos.floor();
    match (data.get(i), data.get(i + 1)) {
        (Some(a), Some(b)) => a + (b - a) * frac,
        (Some(a), None) => *a,
        _ => 0.0,
    }
}

/// Les coups de batterie : l'échantillon entier (deux secondes au plus), joué plus aigu ou plus grave quand la note
/// s'écarte de do 5 (comme un sampler de FL Studio) ; une ouverte s'arrête au coup suivant.
fn drums(out: &mut [f64], clock: &Clock, part: &Part, s: &Sample, gain: f64, choke: bool) {
    for (i, n) in part.notes.iter().enumerate() {
        let step = f64::from(s.rate) / clock.rate * 2f64.powf((f64::from(n.key) - 60.0) / 12.0);
        let full = count((real(s.data.len()) / step).min(2.0 * clock.rate).floor());
        let start = clock.at(n.start);
        let span = match part.notes.get(i + 1) {
            Some(next) if choke => clock.at(next.start).saturating_sub(start).min(full),
            _ => full,
        };
        let fade = count((0.005 * clock.rate).floor()).max(1);
        let sound: Vec<f64> = (0..span)
            .map(|k| {
                let tail = if k + fade > span {
                    real(span - k) / real(fade)
                } else {
                    1.0
                };
                read(&s.data, real(k) * step) * force(n, gain) * tail
            })
            .collect();
        add(out, start, &sound);
    }
}

/// Un compte en réel.
fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// La 808, monophonique comme dans FL avec Porta : une note qui chevauche la précédente ne repart pas du début de
/// l'échantillon, elle y glisse ; sinon chaque note repart, et s'arrête à sa fin avec un fondu de 10 ms.
fn bass(out: &mut [f64], clock: &Clock, part: &Part, s: &Sample, gain: f64) {
    let ratio = |key: u8| 2f64.powf((f64::from(key) - f64::from(s.root)) / 12.0) * f64::from(s.rate) / clock.rate;
    let fade = count((0.01 * clock.rate).floor()).max(1);
    let mut pos = 0.0;
    let mut from = None;
    for (i, n) in part.notes.iter().enumerate() {
        let start = clock.at(n.start);
        let end = clock.at(n.start + n.len);
        let next = part.notes.get(i + 1).filter(|m| m.start < n.start + n.len);
        let (stop, tail) = next.map_or((end, fade), |m| (clock.at(m.start), 0));
        if from.is_none() {
            pos = 0.0;
        }
        let (r0, r1) = (from.unwrap_or_else(|| ratio(n.key)), ratio(n.key));
        let glide = from.map_or(0, |_| count((0.06 * clock.rate).floor())).max(1);
        let span = stop.saturating_sub(start) + tail;
        let mut sound = Vec::with_capacity(span);
        for k in 0..span {
            let r = if k < glide {
                r0 + (r1 - r0) * real(k) / real(glide)
            } else {
                r1
            };
            let level = if k + fade > span && tail > 0 {
                real(span - k) / real(fade)
            } else {
                1.0
            };
            sound.push(read(&s.data, pos) * force(n, gain) * level);
            pos += r;
        }
        add(out, start, &sound);
        from = next.map(|_| r1);
    }
}

#[cfg(test)]
mod tests;
