//! Le petit synthé intégré : de quoi entendre la mélodie et les couches, pas un instrument fini.

use std::f64::consts::TAU;

use crate::kind::Timbre;

/// La fréquence d'une note MIDI (la 4 = 440 Hz).
pub fn frequency(key: u8) -> f64 {
    440.0 * 2f64.powf((f64::from(key) - 69.0) / 12.0)
}

/// Les harmoniques (rang, force), l'attaque et la décroissance (en secondes) d'un timbre.
const fn shape(timbre: Timbre) -> (&'static [(f64, f64)], f64, f64) {
    match timbre {
        Timbre::Keys => (&[(1.0, 1.0), (2.0, 0.35), (3.0, 0.12)], 0.004, 0.9),
        Timbre::Pluck => (&[(1.0, 1.0), (2.0, 0.5), (3.0, 0.25), (4.0, 0.12)], 0.002, 0.25),
        Timbre::Pad => (&[(1.0, 1.0), (2.0, 0.2), (3.0, 0.08)], 0.25, 8.0),
        Timbre::Bass => (&[(1.0, 1.0), (2.0, 0.25)], 0.006, 1.2),
    }
}

/// Une note du synthé : `seconds` de jeu, puis un relâchement de 80 ms, à la fréquence `rate`.
pub fn tone(timbre: Timbre, key: u8, force: f64, seconds: f64, rate: u32) -> Vec<f64> {
    let (partials, attack, decay) = shape(timbre);
    let sr = f64::from(rate);
    let release = 0.08;
    let hz = frequency(key);
    let total = tresi_core::convert::count(((seconds + release) * sr).ceil());
    let norm: f64 = partials.iter().map(|p| p.1).sum();
    let mut t = 0.0;
    let mut out = Vec::with_capacity(total);
    for _ in 0..total {
        let env = (t / attack).min(1.0)
            * (-t / decay).exp()
            * if t > seconds {
                (1.0 - (t - seconds) / release).max(0.0)
            } else {
                1.0
            };
        let wave: f64 = partials.iter().map(|&(n, a)| a * (TAU * hz * n * t).sin()).sum();
        out.push(force * env * wave / norm);
        t += 1.0 / sr;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Timbre, frequency, tone};

    #[test]
    fn the_a_above_middle_c_is_440_hz() {
        assert!((frequency(69) - 440.0).abs() < 1e-9);
        assert!((frequency(81) - 880.0).abs() < 1e-9);
    }

    #[test]
    fn a_tone_lasts_its_length_and_its_release_then_falls_silent() {
        let notes = tone(Timbre::Keys, 60, 1.0, 0.5, 1_000);
        assert_eq!(notes.len(), 580);
        assert!(notes.iter().all(|x| x.abs() <= 1.0));
        assert!(notes[579].abs() < 1e-3, "fin du relâchement : {}", notes[579]);
    }
}
