//! Le passage des pas aux ticks.

use tresi_core::convert::{byte, tick};
use tresi_core::num::{clamp, or_one, round_half_up as round};
use tresi_core::time::{STEP_TICKS, step_to_tick};
use tresi_session::groove::Groove;

use crate::draft::{Draft, sort_by_step};
use crate::note::Note;

/// Pas d'une boucle de 8 mesures (8 × 16, vérifié par un test).
pub const LOOP_STEPS: f64 = 128.0;

/// Durée minimale d'une note, en ticks.
const MIN_TICKS: f64 = 10.0;

fn velocity(v: i32) -> u8 {
    byte(clamp(f64::from(v), 1.0, 127.0))
}

/// Longueur d'un coup sans longueur : jusqu'au coup suivant, au plus un pas (un écart nul compte pour un pas).
fn hit_len(notes: &[Draft], i: usize) -> f64 {
    let next = notes.get(i + 1).map_or(LOOP_STEPS, |n| n.step);
    1.0_f64.min(or_one(next - notes[i].step))
}

/// Sans swing (drill, trap, rage) : départ et durée arrondis au tick.
pub fn straight(mut notes: Vec<Draft>) -> Vec<Note> {
    sort_by_step(&mut notes);
    (0..notes.len())
        .map(|i| {
            let n = notes[i];
            let len = n.len.unwrap_or_else(|| hit_len(&notes, i));
            let duration = MIN_TICKS.max(round(len * f64::from(STEP_TICKS)));
            Note {
                start_tick: step_to_tick(n.step),
                duration_ticks: tick(duration),
                midi: n.midi,
                velocity: velocity(n.v),
                open: n.open,
                glide_from: n.glide_from,
            }
        })
        .collect()
}

/// Avec le swing du boom bap : la croche entre deux temps arrive en retard, les doubles croches entre les deux se
/// placent au milieu.
pub fn swung(mut notes: Vec<Draft>, groove: Groove) -> Vec<Note> {
    sort_by_step(&mut notes);
    let at = |step: f64| groove.tick_of(step);
    (0..notes.len())
        .map(|i| {
            let n = notes[i];
            let start = at(n.step);
            let end = match n.len {
                Some(len) => at(n.step + len),
                None => at(notes.get(i + 1).map_or(LOOP_STEPS, |m| m.step).min(n.step + 1.0)),
            };
            Note {
                start_tick: tick(start),
                duration_ticks: tick(MIN_TICKS.max(end - start)),
                midi: n.midi,
                velocity: velocity(n.v),
                open: n.open,
                glide_from: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn loop_is_eight_bars() {
        assert_eq!(super::LOOP_STEPS, f64::from(8 * tresi_core::time::STEPS_PER_BAR));
    }

    use tresi_session::groove::{Feel, Groove, Meter, Swing, Tempo};

    use super::{straight, swung};
    use crate::draft::Draft;

    #[test]
    fn hits_last_until_next_hit() {
        let notes = straight(vec![Draft::hit(4.0, 90), Draft::hit(0.0, 200), Draft::hit(0.5, 0)]);
        let ticks: Vec<_> = notes
            .iter()
            .map(|n| (n.start_tick, n.duration_ticks, n.velocity))
            .collect();
        assert_eq!(ticks, [(0, 60, 127), (60, 120, 1), (480, 120, 90)]);
    }

    #[test]
    fn swing_delays_offbeat_eighths() {
        let groove = Groove::new(
            Tempo::new(90).expect("tempo"),
            Meter::FOUR_FOUR,
            Feel::Normal,
            Swing::new(54).expect("swing"),
            8,
        )
        .expect("groove");
        let notes = swung(
            vec![Draft::hit(0.0, 90), Draft::hit(2.0, 90), Draft::hit(3.0, 90)],
            groove,
        );
        let starts: Vec<_> = notes.iter().map(|n| n.start_tick).collect();
        assert_eq!(starts, [0, 259, 370]);
    }
}
