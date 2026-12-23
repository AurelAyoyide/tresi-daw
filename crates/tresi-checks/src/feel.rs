//! Le ressenti d'une mélodie, comme au moteur 41 : attaques par seconde, durée médiane, part de notes courtes et
//! longues.

use tresi_core::time::PPQ;
use tresi_session::groove::Groove;
use tresi_session::layer::Layer;

/// Une croche, en ticks : une note de cette durée ou moins est courte.
const SHORT_TICKS: u32 = PPQ / 2;
/// Deux temps, en ticks : une note de cette durée ou plus est longue.
const LONG_TICKS: u32 = PPQ * 2;

/// Le ressenti mesuré d'une mélodie.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feel {
    /// Attaques par seconde (deux notes jouées ensemble comptent une fois).
    pub attacks_per_second: f64,
    /// La durée médiane d'une note, en secondes.
    pub median_seconds: f64,
    /// La part de notes d'une croche ou moins, en %.
    pub short_percent: f64,
    /// La part de notes de deux temps ou plus, en %.
    pub long_percent: f64,
}

/// Le ressenti de `layer` sur `groove` ; une couche vide a un ressenti nul.
#[must_use]
pub fn feel(layer: &Layer, groove: Groove) -> Feel {
    let notes = layer.notes();
    if notes.is_empty() {
        return Feel::default();
    }
    let seconds_per_tick = 60.0 / f64::from(groove.tempo().bpm()) / f64::from(PPQ);
    let mut starts: Vec<u32> = notes.iter().map(|n| n.start).collect();
    starts.dedup();
    let mut lengths: Vec<u32> = notes.iter().map(|n| n.length).collect();
    lengths.sort_unstable();
    let share =
        |keep: &dyn Fn(u32) -> bool| 100.0 * real(lengths.iter().filter(|&&l| keep(l)).count()) / real(lengths.len());
    Feel {
        attacks_per_second: real(starts.len()) / (f64::from(groove.loop_ticks()) * seconds_per_tick),
        median_seconds: f64::from(lengths[lengths.len() / 2]) * seconds_per_tick,
        short_percent: share(&|l| l <= SHORT_TICKS),
        long_percent: share(&|l| l >= LONG_TICKS),
    }
}

/// Un compte en nombre réel (les comptes de notes tiennent largement dans un `u32`).
pub(crate) fn real(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}
