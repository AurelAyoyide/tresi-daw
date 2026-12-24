//! La note d'un échantillon grave (une 808), mesurée sur le son par autocorrélation, entre 25 et 250 Hz.

use tresi_core::convert::count;

/// Le son d'analyse : de 200 à 700 ms, après l'attaque dont la hauteur glisse (mesurée plus tôt, une 808 en do
/// sortait parfois en do#), ramené à environ 8 kHz.
fn window(data: &[f64], rate: u32) -> (Vec<f64>, f64) {
    let factor = (rate / 8_000).max(1);
    let per = usize::try_from(factor).unwrap_or(1);
    let at = |s: f64| count((s * f64::from(rate)).floor());
    let end = at(0.7).min(data.len());
    let part = data.get(at(0.2).min(end)..end).unwrap_or_default();
    let low = part
        .chunks(per)
        .map(|c| c.iter().sum::<f64>() / real(c.len()))
        .collect();
    (low, f64::from(rate) / f64::from(factor))
}

fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// La ressemblance du son avec lui-même décalé de `lag`, de -1 à 1.
fn similarity(x: &[f64], lag: usize) -> f64 {
    let n = x.len().saturating_sub(lag);
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        xy += x[i] * x[i + lag];
        xx += x[i] * x[i];
        yy += x[i + lag] * x[i + lag];
    }
    if xx * yy > 0.0 { xy / (xx * yy).sqrt() } else { 0.0 }
}

/// La fréquence fondamentale, si le son en a une nette : le premier sommet de ressemblance qui vaut presque le
/// meilleur (pour ne pas prendre l'octave du dessous), affiné entre ses deux voisins.
pub fn fundamental(data: &[f64], rate: u32) -> Option<f64> {
    let (x, sr) = window(data, rate);
    let (low, high) = (count((sr / 250.0).floor()).max(2), count((sr / 25.0).floor()));
    if x.len() < 2 * high {
        return None;
    }
    let scores: Vec<f64> = (0..=high + 1)
        .map(|lag| if lag < low - 1 { 0.0 } else { similarity(&x, lag) })
        .collect();
    let peaks: Vec<usize> = (low..=high)
        .filter(|&l| scores[l] >= scores[l - 1] && scores[l] > scores[l + 1])
        .collect();
    let best = peaks.iter().map(|&l| scores[l]).fold(f64::MIN, f64::max);
    if best < 0.6 {
        return None;
    }
    let lag = *peaks.iter().find(|&&l| scores[l] >= 0.92 * best)?;
    let (a, b, c) = (scores[lag - 1], scores[lag], scores[lag + 1]);
    let bend = a - 2.0 * b + c;
    let shift = if bend < 0.0 { 0.5 * (a - c) / bend } else { 0.0 };
    Some(sr / (real(lag) + shift))
}

/// La note d'accord de l'échantillon, dans l'octave du do 5 (de fa#4 à fa5), comme un échantillon accordé dans FL.
pub fn root(data: &[f64], rate: u32) -> Option<u8> {
    let hz = fundamental(data, rate)?;
    let key = 69.0 + 12.0 * (hz / 440.0).log2();
    let pc = i32::try_from(count(tresi_core::num::round_half_up(key).max(0.0)) % 12).ok()?;
    u8::try_from(if pc <= 5 { 60 + pc } else { 48 + pc }).ok()
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::{fundamental, root};

    /// Une 808 simplifiée : un sinus qui s'éteint, avec une harmonique.
    fn boom(hz: f64, rate: u32) -> Vec<f64> {
        let sr = f64::from(rate);
        (0..rate)
            .map(|i| {
                let t = f64::from(i) / sr;
                (-t * 2.0).exp() * ((TAU * hz * t).sin() + 0.3 * (TAU * 2.0 * hz * t).sin())
            })
            .collect()
    }

    #[test]
    fn finds_the_note_of_a_low_sine() {
        let hz = fundamental(&boom(55.0, 44_100), 44_100).expect("une note");
        assert!((hz - 55.0).abs() < 1.5, "{hz}");
        assert_eq!(root(&boom(55.0, 44_100), 44_100), Some(57), "un la");
        assert_eq!(root(&boom(41.2, 48_000), 48_000), Some(64), "un mi");
        assert_eq!(root(&boom(36.7, 44_100), 44_100), Some(62), "un ré");
    }

    #[test]
    fn noise_or_silence_has_no_note() {
        assert_eq!(root(&vec![0.0; 44_100], 44_100), None);
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let noise: Vec<f64> = (0..44_100)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                f64::from(u32::try_from(state >> 40).unwrap_or(0)) / f64::from(1u32 << 23) - 1.0
            })
            .collect();
        assert_eq!(root(&noise, 44_100), None);
    }
}
