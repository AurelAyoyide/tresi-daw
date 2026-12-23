//! La disposition des accords : mouvement minimal, résolution de la septième, registre.

mod common;

use common::{p, pc, values};
use tresi_theory::chord::Chord;
use tresi_theory::error::TheoryError;
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::voicing::{Range, fit_register, minimum_movement, resolve_seventh};

fn range(low: u8, high: u8) -> Range {
    Range::new(p(low), p(high)).expect("registre de test valide")
}

fn chord(root: u8, intervals: &[u8]) -> Chord {
    Chord {
        root: pc(root),
        intervals: intervals.to_vec(),
    }
}

#[test]
fn c_to_f_moves_two_voices_by_a_step() {
    let f = PitchClassSet::from_intervals(&[5, 9, 0]);
    let voices = minimum_movement(&[p(60), p(64), p(67)], f, range(36, 84));
    assert_eq!(voices.map(|v| values(&v)), Ok(vec![60, 65, 69]));
}

#[test]
fn c_to_g_keeps_the_common_tone() {
    let g = PitchClassSet::from_intervals(&[7, 11, 2]);
    let voices = minimum_movement(&[p(60), p(64), p(67)], g, range(36, 84)).expect("tient");
    assert!(voices.contains(&p(67)), "{:?}", values(&voices));
    let moved: u8 = [60_u8, 64, 67]
        .iter()
        .zip(&voices)
        .map(|(&a, b)| a.abs_diff(b.value()))
        .sum();
    assert_eq!(moved, 3, "{:?}", values(&voices));
}

#[test]
fn refusals_are_errors_not_panics() {
    let triad = PitchClassSet::from_intervals(&[0, 4, 7]);
    assert_eq!(
        minimum_movement(&[], triad, range(36, 84)),
        Err(TheoryError::InvalidVoiceCount)
    );
    assert_eq!(
        minimum_movement(&[p(60)], triad, range(60, 62)),
        Err(TheoryError::ChordDoesNotFit)
    );
    assert_eq!(Range::new(p(70), p(60)), Err(TheoryError::InvalidRange));
}

#[test]
fn the_seventh_of_g7_falls_to_the_third_of_c() {
    let g7 = chord(7, &[0, 4, 7, 10]);
    let c = chord(0, &[0, 4, 7]);
    let previous = [p(55), p(59), p(62), p(65)];
    let resolved = resolve_seventh(&previous, &g7, &c, &[p(60), p(67), p(76)], range(36, 88));
    assert_eq!(values(&resolved), [60, 64, 67]);
    let no_fourth = resolve_seventh(
        &previous,
        &g7,
        &chord(9, &[0, 3, 7]),
        &[p(57), p(60), p(64)],
        range(36, 88),
    );
    assert_eq!(
        values(&no_fourth),
        [57, 60, 64],
        "sans enchaînement à la quarte, rien ne bouge"
    );
}

#[test]
fn accompaniment_stays_between_bass_and_melody() {
    assert_eq!(
        values(&fit_register(&[p(40), p(72)], Some(p(48)), Some(p(70)))),
        [52, 60]
    );
    assert_eq!(
        values(&fit_register(&[p(48), p(60)], Some(p(48)), Some(p(50)))),
        [48, 60],
        "une seule note resterait : l'accord reste tel quel"
    );
    assert_eq!(values(&fit_register(&[p(64), p(60)], None, None)), [60, 64]);
}
