//! Le groove : appuis, ressenti, swing et refus.

use tresi_session::error::SessionError;
use tresi_session::groove::{Accent, Feel, Groove, Meter, Swing, Tempo};

fn groove(meter: Meter, feel: Feel, swing: u32) -> Groove {
    let swing = Swing::new(swing).expect("swing de test");
    Groove::new(Tempo::new(140).expect("tempo de test"), meter, feel, swing, 8).expect("groove de test")
}

fn bar_accents(g: Groove) -> Vec<Accent> {
    (0..g.meter().steps_per_bar()).map(|s| g.accent(s)).collect()
}

#[test]
fn four_four_backbeats_move_with_the_feel() {
    use Accent::{Backbeat as K, Beat as B, Downbeat as D, Offbeat as O, Weak as W};
    let normal = groove(Meter::FOUR_FOUR, Feel::Normal, 50);
    assert_eq!(bar_accents(normal), [D, W, O, W, K, W, O, W, B, W, O, W, K, W, O, W]);
    let half = groove(Meter::FOUR_FOUR, Feel::HalfTime, 50);
    assert_eq!(bar_accents(half), [D, W, O, W, B, W, O, W, K, W, O, W, B, W, O, W]);
    assert_eq!(half.accent(16 + 8), Accent::Backbeat, "chaque mesure a son appui");
}

#[test]
fn compound_meters_have_beats_but_no_backbeat() {
    let six_eight = groove(Meter::new(6, 8).expect("6/8"), Feel::Normal, 50);
    assert_eq!(six_eight.meter().steps_per_bar(), 12);
    let beats: Vec<u32> = (0..12).filter(|&s| six_eight.accent(s).is_beat()).collect();
    assert_eq!(beats, [0, 2, 4, 6, 8, 10]);
    assert!((0..12).all(|s| six_eight.accent(s) != Accent::Backbeat));
}

#[test]
fn loop_length_and_felt_tempo() {
    let half = groove(Meter::FOUR_FOUR, Feel::HalfTime, 50);
    assert_eq!((half.loop_steps(), half.loop_ticks()), (128, 15_360));
    assert!((half.felt_tempo() - 70.0).abs() < f64::EPSILON);
}

#[test]
fn swing_delays_the_offbeat_eighth() {
    let g = groove(Meter::FOUR_FOUR, Feel::Normal, 54);
    let ticks: Vec<f64> = [0.0, 1.0, 2.0, 3.0, 4.0].iter().map(|&s| g.tick_of(s)).collect();
    assert_eq!(ticks, [0.0, 130.0, 259.0, 370.0, 480.0]);
    let straight = groove(Meter::FOUR_FOUR, Feel::Normal, 50);
    assert_eq!(straight.tick_of(2.0), 240.0);
}

#[test]
fn refusals_are_errors() {
    assert_eq!(Tempo::new(19), Err(SessionError::InvalidTempo));
    assert_eq!(Tempo::new(401), Err(SessionError::InvalidTempo));
    assert_eq!(Meter::new(4, 3), Err(SessionError::InvalidMeter));
    assert_eq!(Meter::new(0, 4), Err(SessionError::InvalidMeter));
    assert_eq!(Swing::new(49), Err(SessionError::InvalidSwing));
    assert_eq!(Swing::new(76), Err(SessionError::InvalidSwing));
    let tempo = Tempo::new(90).expect("tempo");
    let zero = Groove::new(tempo, Meter::FOUR_FOUR, Feel::Normal, Swing::STRAIGHT, 0);
    assert_eq!(zero, Err(SessionError::InvalidLength));
}
