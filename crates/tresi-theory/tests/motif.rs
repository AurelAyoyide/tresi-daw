//! Le travail d'un motif et les ornements.

mod common;

use common::{p, pc, values};
use tresi_theory::grammar::motif::{
    MotifNote, augment, diminish, fragment, invert, invert_diatonic, retrograde, sequence, transpose,
    transpose_diatonic,
};
use tresi_theory::grammar::ornament::{grace, lower_neighbour, mordent, trill, turn};
use tresi_theory::scale::{Scale, ScaleId};

fn major() -> &'static Scale {
    ScaleId::Major.scale()
}

/// Do mi sol, en blanches puis une ronde.
fn motif() -> Vec<MotifNote> {
    [(60, 2), (64, 2), (67, 4)]
        .iter()
        .map(|&(n, length)| MotifNote { pitch: p(n), length })
        .collect()
}

fn pitches(m: &[MotifNote]) -> Vec<u8> {
    m.iter().map(|n| n.pitch.value()).collect()
}

fn lengths(m: &[MotifNote]) -> Vec<u32> {
    m.iter().map(|n| n.length).collect()
}

#[test]
fn transpositions() {
    assert_eq!(transpose(&motif(), 2).map(|m| pitches(&m)), Some(vec![62, 66, 69]));
    assert_eq!(
        transpose_diatonic(&motif(), major(), pc(0), 1).map(|m| pitches(&m)),
        Some(vec![62, 65, 69]),
        "un degré plus haut : ré fa la"
    );
    let chromatic = [MotifNote {
        pitch: p(61),
        length: 1,
    }];
    assert_eq!(transpose_diatonic(&chromatic, major(), pc(0), 1), None);
}

#[test]
fn inversions() {
    assert_eq!(invert(&motif()).map(|m| pitches(&m)), Some(vec![60, 56, 53]));
    assert_eq!(
        invert_diatonic(&motif(), major(), pc(0)).map(|m| pitches(&m)),
        Some(vec![60, 57, 53]),
        "do la fa : la tierce et la quinte descendent"
    );
}

#[test]
fn retrograde_and_durations() {
    let back = retrograde(&motif());
    assert_eq!((pitches(&back), lengths(&back)), (vec![67, 64, 60], vec![4, 2, 2]));
    assert_eq!(lengths(&augment(&motif(), 2)), [4, 4, 8]);
    assert_eq!(lengths(&diminish(&motif(), 2)), [1, 1, 2]);
    assert_eq!(lengths(&diminish(&motif(), 4)), [1, 1, 1], "jamais sous 1");
    assert_eq!(pitches(&fragment(&motif(), 2)), [60, 64]);
}

#[test]
fn a_melodic_sequence_steps_down() {
    let seq = sequence(&motif(), major(), pc(0), -1, 3).expect("marche");
    assert_eq!(pitches(&seq), [60, 64, 67, 59, 62, 65, 57, 60, 64]);
}

#[test]
fn ornaments_use_the_scale() {
    assert_eq!(
        trill(major(), pc(0), p(64), 4, true).map(|v| values(&v)),
        Some(vec![65, 64, 65, 64])
    );
    assert_eq!(
        trill(major(), pc(0), p(64), 3, false).map(|v| values(&v)),
        Some(vec![64, 65, 64])
    );
    assert_eq!(
        mordent(major(), pc(0), p(64), true).map(|v| values(&v)),
        Some(vec![64, 62, 64])
    );
    assert_eq!(
        turn(major(), pc(0), p(64)).map(|v| values(&v)),
        Some(vec![65, 64, 62, 64])
    );
    assert_eq!(grace(major(), pc(0), p(60)).map(|v| values(&v)), Some(vec![59, 60]));
    assert_eq!(
        lower_neighbour(major(), pc(0), p(60)),
        Some(p(59)),
        "si sous do, un demi-ton"
    );
}
