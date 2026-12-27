//! Les mesures : groupement d'usage, groupement donné, appuis, changement d'accord.

use tresi_theory::error::TheoryError;
use tresi_theory::meter::Meter;

fn m(beats: u8, unit: u8) -> Meter {
    Meter::new(beats, unit).expect("mesure de test valide")
}

#[test]
fn usual_groupings() {
    assert_eq!(m(4, 4).groups(), [2, 2]);
    assert_eq!(m(3, 4).groups(), [3]);
    assert_eq!(m(5, 4).groups(), [3, 2]);
    assert_eq!(m(7, 4).groups(), [4, 3]);
    assert_eq!(m(6, 8).groups(), [3, 3]);
    assert_eq!(m(12, 8).groups(), [3, 3, 3, 3]);
    assert_eq!(m(5, 8).groups(), [2, 3]);
    assert_eq!(m(7, 8).groups(), [2, 2, 3]);
    assert_eq!(m(11, 8).groups(), [2, 2, 2, 2, 3]);
}

#[test]
fn compound_meters_are_recognised() {
    assert!(m(6, 8).is_compound());
    assert!(m(12, 8).is_compound());
    assert!(!m(3, 8).is_compound(), "3/8 se bat à un temps simple");
    assert!(!m(7, 8).is_compound());
    assert!(!m(4, 4).is_compound());
}

#[test]
fn groupings_can_be_given() {
    let aksak = Meter::grouped(7, 8, &[3, 2, 2]).expect("7/8 en 3 + 2 + 2");
    assert_eq!(aksak.group_starts(), [0, 3, 5]);
    assert_eq!(Meter::grouped(7, 8, &[3, 3]), Err(TheoryError::InvalidMeter));
    assert_eq!(Meter::new(0, 4), Err(TheoryError::InvalidMeter));
    assert_eq!(Meter::new(4, 3), Err(TheoryError::InvalidMeter));
}

#[test]
fn accents_fall_on_the_groups() {
    // 4/4 en croches : le 1 fort, le 3 en début de groupe, les temps 2 et 4, les « et » faibles.
    assert_eq!(m(4, 4).accents(2), [4, 1, 2, 1, 3, 1, 2, 1]);
    // 7/8 = 2 + 2 + 3, une croche par pas.
    assert_eq!(m(7, 8).accents(1), [4, 2, 3, 2, 3, 2, 2]);
    // 6/8 : deux temps de trois croches.
    assert_eq!(m(6, 8).accents(1), [4, 2, 2, 3, 2, 2]);
}

#[test]
fn chord_changes_go_to_a_group_start() {
    // En 3/4, la moitié de la mesure tombe entre deux temps : l'accord change à la barre suivante.
    assert_eq!(m(3, 4).nearest_group_start(2), 3);
    assert_eq!(m(3, 4).nearest_group_start(1), 0);
    assert_eq!(m(7, 8).nearest_group_start(3), 4, "à égalité, le plus tardif");
    assert_eq!(m(6, 8).nearest_group_start(2), 3);
}
