//! La note d'une mélodie : des mélodies écrites à la main, dont on sait laquelle est la meilleure.

use tresi_checks::feel::{Feel, feel};
use tresi_checks::score::score;
use tresi_session::groove::{Feel as Pulse, Groove, Meter, Swing, Tempo};
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_theory::pitch::Pitch;

/// Quatre mesures à 120 BPM, sans swing.
fn groove() -> Groove {
    Groove::new(
        Tempo::new(120).expect("tempo"),
        Meter::FOUR_FOUR,
        Pulse::Normal,
        Swing::STRAIGHT,
        4,
    )
    .expect("groove")
}

/// Une mélodie : (début en croches, durée en croches, hauteur).
fn melody(notes: &[(u32, u32, u8)]) -> Layer {
    let notes = notes
        .iter()
        .map(|&(start, length, pitch)| LayerNote {
            start: start * 240,
            length: length * 240,
            pitch: Pitch::new(pitch).expect("hauteur"),
            velocity: 90,
            glide_from: None,
        })
        .collect();
    Layer::new(groove(), Role::Lead, notes).expect("mélodie")
}

/// Une phrase chantable : des degrés, un saut résolu, un sommet en troisième mesure, un retour.
fn singable() -> Layer {
    melody(&[
        (0, 2, 60),
        (3, 1, 62),
        (4, 2, 64),
        (7, 1, 62),
        (8, 2, 64),
        (11, 1, 65),
        (12, 2, 67),
        (15, 1, 64),
        (16, 1, 72),
        (17, 2, 71),
        (20, 1, 69),
        (21, 2, 67),
        (24, 2, 65),
        (27, 1, 64),
        (28, 3, 62),
    ])
}

/// La même note, sur chaque temps.
fn drone() -> Layer {
    melody(&(0..16).map(|b| (b * 2, 2, 60)).collect::<Vec<_>>())
}

/// Des sauts d'une octave dans le même sens, sans jamais revenir.
fn jumpy() -> Layer {
    melody(&[
        (0, 2, 48),
        (4, 2, 60),
        (8, 2, 72),
        (12, 2, 84),
        (16, 2, 48),
        (20, 2, 60),
        (24, 2, 72),
        (28, 2, 84),
    ])
}

fn target() -> Feel {
    feel(&singable(), groove())
}

#[test]
fn a_singable_phrase_beats_a_drone_on_every_dimension() {
    let (good, flat) = (
        score(&singable(), groove(), target()),
        score(&drone(), groove(), target()),
    );
    assert!(good.total > 0.8, "{good:?}");
    for (name, a, b) in [
        ("mouvement", good.motion, flat.motion),
        ("variété", good.variety, flat.variety),
        ("arc", good.arc, flat.arc),
        ("ambitus", good.range, flat.range),
        ("rythme", good.rhythm, flat.rhythm),
    ] {
        assert!(a > b, "{name} : {a} contre {b}");
    }
}

#[test]
fn unresolved_octave_leaps_lose_on_motion_and_range() {
    let (good, wild) = (
        score(&singable(), groove(), target()),
        score(&jumpy(), groove(), target()),
    );
    assert!(
        good.motion > wild.motion + 0.5,
        "{} contre {}",
        good.motion,
        wild.motion
    );
    assert!(good.range > wild.range, "{} contre {}", good.range, wild.range);
}

/// Une mélodie de deux notes par mesure, aux hauteurs données.
fn bars(pitches: [[u8; 2]; 4]) -> Layer {
    let notes: Vec<(u32, u32, u8)> = pitches
        .iter()
        .enumerate()
        .flat_map(|(bar, two)| {
            two.iter()
                .enumerate()
                .map(move |(i, &p)| (narrow(bar) * 8 + narrow(i) * 4, 2, p))
        })
        .collect();
    melody(&notes)
}

fn narrow(n: usize) -> u32 {
    u32::try_from(n).expect("petit")
}

#[test]
fn a_peak_on_the_first_bar_loses_on_the_arc() {
    // Même mouvement (7 demi-tons entre les moyennes), même retour : seul le sommet change de place.
    let early = score(&bars([[69, 71], [64, 64], [62, 64], [66, 67]]), groove(), target());
    let middle = score(&bars([[62, 64], [64, 66], [69, 71], [64, 64]]), groove(), target());
    assert!(middle.arc > early.arc + 0.3, "{} contre {}", middle.arc, early.arc);
}

#[test]
fn a_melody_far_from_the_style_feel_loses_on_feel() {
    let mine = score(&singable(), groove(), target());
    let slow = Feel {
        attacks_per_second: target().attacks_per_second * 3.0,
        ..target()
    };
    let other = score(&singable(), groove(), slow);
    assert!(
        (mine.feel - 1.0).abs() < 1e-9 && other.feel < mine.feel,
        "{} contre {}",
        mine.feel,
        other.feel
    );
}

#[test]
fn the_feel_counts_attacks_lengths_and_shares() {
    let f = feel(&singable(), groove());
    assert!((f.attacks_per_second - 15.0 / 8.0).abs() < 1e-9, "{f:?}");
    assert!((f.median_seconds - 0.5).abs() < 1e-9, "{f:?}");
    assert!(
        (f.short_percent - 100.0 * 7.0 / 15.0).abs() < 1e-9 && f.long_percent == 0.0,
        "{f:?}"
    );
}

#[test]
fn a_loop_that_ends_far_from_where_it_started_loses_on_the_arc() {
    // Même sommet en troisième mesure, même mouvement : seule la dernière mesure revient ou non.
    let away = score(&bars([[60, 62], [64, 66], [72, 74], [71, 69]]), groove(), target());
    let back = score(&bars([[60, 62], [64, 66], [72, 74], [64, 62]]), groove(), target());
    assert!(back.arc > away.arc + 0.1, "{} contre {}", back.arc, away.arc);
}

#[test]
fn two_alternating_notes_lose_on_variety() {
    let two = score(&bars([[60, 62], [60, 62], [60, 62], [60, 62]]), groove(), target());
    let many = score(&bars([[60, 62], [64, 65], [67, 65], [64, 62]]), groove(), target());
    assert!(
        many.variety > two.variety + 0.3,
        "{} contre {}",
        many.variety,
        two.variety
    );
}
