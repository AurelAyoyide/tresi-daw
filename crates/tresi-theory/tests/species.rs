//! Le contrepoint des espèces et la fugue.

mod common;

use common::{p, pc, values};
use tresi_theory::grammar::fugue::{exposition, real_answer, stretto, tonal_answer};
use tresi_theory::grammar::species::{Fault, first_species, fourth_species, is_consonant, measured_species};
use tresi_theory::pitch::Pitch;

fn line(values: &[u8]) -> Vec<Pitch> {
    values.iter().map(|&v| p(v)).collect()
}

/// Do ré mi ré do.
fn cantus() -> Vec<Pitch> {
    line(&[60, 62, 64, 62, 60])
}

#[test]
fn consonances_at_two_voices() {
    assert!(is_consonant(p(60), p(67)));
    assert!(is_consonant(p(60), p(76)), "la tierce à l'octave");
    assert!(!is_consonant(p(60), p(65)), "la quarte dissone à deux voix");
    assert!(!is_consonant(p(60), p(62)));
}

#[test]
fn a_correct_first_species_has_no_fault() {
    // Sol, si, do, si, do au-dessus : quinte, sixte, sixte, sixte, octave.
    assert_eq!(first_species(&cantus(), &line(&[67, 71, 72, 71, 72])), []);
}

#[test]
fn first_species_faults_are_found() {
    let faults = first_species(&cantus(), &line(&[67, 69, 72, 71, 72]));
    assert!(
        faults.contains(&Fault::ParallelPerfect(1)),
        "sol – la sur do – ré : {faults:?}"
    );
    let faults = first_species(&cantus(), &line(&[64, 71, 74, 71, 72]));
    assert!(faults.contains(&Fault::BadStart), "{faults:?}");
    assert!(faults.contains(&Fault::Dissonance(2)), "ré sur mi : {faults:?}");
    let faults = first_species(&cantus(), &line(&[67, 71, 72, 71, 67]));
    assert!(faults.contains(&Fault::BadEnd), "{faults:?}");
    let faults = first_species(&line(&[60, 62]), &line(&[67, 74]));
    assert!(
        faults.contains(&Fault::HiddenPerfect(1)),
        "octave directe par saut : {faults:?}"
    );
    let faults = first_species(&line(&[48, 50, 52]), &line(&[60, 66, 64]));
    assert!(faults.contains(&Fault::ForbiddenLeap(1)), "un triton : {faults:?}");
    let faults = first_species(&line(&[60, 64]), &line(&[67, 62]));
    assert!(faults.contains(&Fault::Crossing(1)), "{faults:?}");
}

#[test]
fn a_big_leap_must_turn_back_by_step() {
    let faults = first_species(&line(&[48, 50, 52, 53]), &line(&[60, 69, 71, 72]));
    assert!(faults.contains(&Fault::UnrecoveredLeap(1)), "{faults:?}");
}

#[test]
fn weak_beats_may_pass() {
    // Mi – fa – fa♯ : le fa (une quarte sur do) passe entre deux consonances.
    let faults = measured_species(&line(&[60, 62]), &line(&[64, 65, 66]), 2);
    assert!(!faults.contains(&Fault::Dissonance(1)), "{faults:?}");
    // Mi – fa – mi : une broderie, refusée en deuxième espèce, permise en troisième.
    let faults = measured_species(&line(&[60, 60]), &line(&[64, 65, 64]), 2);
    assert!(faults.contains(&Fault::Dissonance(1)), "{faults:?}");
    let faults = measured_species(&line(&[60, 62]), &line(&[64, 65, 64, 62, 66]), 4);
    assert!(!faults.contains(&Fault::Dissonance(1)), "{faults:?}");
}

#[test]
fn suspensions_resolve_down() {
    // Fa sur do (4) descend sur mi (3) ; sol sur ré (4) descend sur fa♯ (3).
    assert_eq!(fourth_species(&line(&[60, 62]), &line(&[65, 64, 67, 66])), []);
    assert_eq!(
        fourth_species(&line(&[60, 62]), &line(&[65, 67, 67, 66])),
        [Fault::BadSuspension(0)]
    );
}

#[test]
fn fugue_answers() {
    // Sol do si do ré en do : la tête (sol, do) répond do, sol ; le reste à la quinte.
    let subject = line(&[67, 72, 71, 72, 74]);
    assert_eq!(
        tonal_answer(&subject, pc(0)).map(|v| values(&v)),
        Some(vec![72, 79, 78, 79, 81])
    );
    assert_eq!(
        real_answer(&subject).map(|v| values(&v)),
        Some(vec![74, 79, 78, 79, 81])
    );
    let entries = exposition(3);
    assert_eq!(
        entries.iter().map(|e| e.answer).collect::<Vec<_>>(),
        [false, true, false]
    );
    assert_eq!(stretto(3, 2), [0, 2, 4]);
}

mod four_voices {
    use super::common::{p, pc};
    use tresi_theory::grammar::satb::{Satb, SatbFault, check_chord, check_progression};
    use tresi_theory::grammar::serial::{inversion, is_row, matrix, retrograde, retrograde_inversion};
    use tresi_theory::pitch::PitchClass;

    fn chord(b: u8, t: u8, a: u8, s: u8) -> Satb {
        Satb {
            voices: [p(b), p(t), p(a), p(s)],
        }
    }

    #[test]
    fn a_well_written_cadence() {
        // V – I en do : sol, ré, sol, si, puis do, do, sol, do ; la sensible (si) monte sur do.
        let v = chord(43, 62, 67, 71);
        let i = chord(48, 60, 67, 72);
        assert_eq!(check_progression(&v, &i, pc(0)), []);
    }

    #[test]
    fn four_voice_faults() {
        assert!(check_chord(&chord(43, 59, 62, 71), pc(0)).contains(&SatbFault::DoubledLeadingTone));
        assert!(
            check_chord(&chord(48, 52, 67, 72), pc(0)).contains(&SatbFault::Spacing(1)),
            "mi – sol à plus d'une octave"
        );
        assert!(check_chord(&chord(48, 67, 64, 72), pc(0)).contains(&SatbFault::Crossing(1)));
        assert!(check_chord(&chord(30, 60, 64, 72), pc(0)).contains(&SatbFault::OutOfRange(0)));
        let faults = check_progression(&chord(48, 55, 64, 72), &chord(50, 57, 65, 74), pc(0));
        assert!(faults.contains(&SatbFault::ParallelPerfect(0, 3)), "{faults:?}");
    }

    #[test]
    fn twelve_tone_rows() {
        // La série du Concerto à la mémoire d'un ange (Berg) : sol si♭ ré fa♯ la do mi sol♯ si do♯ mi♭ fa.
        let row: Vec<PitchClass> = [7, 10, 2, 6, 9, 0, 4, 8, 11, 1, 3, 5].iter().map(|&v| pc(v)).collect();
        assert!(is_row(&row));
        assert!(!is_row(&row[..11]));
        let i = inversion(&row);
        assert_eq!(i[0], pc(7));
        assert_eq!(i[1], pc(4), "la tierce mineure montante devient descendante");
        assert_eq!(retrograde(&row)[0], pc(5));
        assert_eq!(retrograde_inversion(&row)[11], pc(7));
        let square = matrix(&row);
        assert_eq!(square.len(), 12);
        assert_eq!(square[0], row);
        assert!(square.iter().all(|line| is_row(line)));
        let first_column: Vec<PitchClass> = square.iter().map(|line| line[0]).collect();
        assert_eq!(first_column, i);
    }
}
