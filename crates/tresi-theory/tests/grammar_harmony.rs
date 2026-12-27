//! La grammaire de l'harmonie, les accords : fonctions, cadences, dominantes secondaires, substitutions, relance.

mod common;

use common::pc;
use tresi_theory::chord::{Chord, ChordKind};
use tresi_theory::grammar::cadence::{Cadence, cadence};
use tresi_theory::grammar::chord;
use tresi_theory::grammar::function::{Function, function, roman};
use tresi_theory::grammar::secondary::{secondary_dominant, secondary_leading_tone, two_five};
use tresi_theory::grammar::substitution::{borrowable, modal_interchange, relatives, tritone_substitute};
use tresi_theory::grammar::turnaround::{Turnaround, turnaround};
use tresi_theory::scale::{Scale, ScaleId};

const C: u8 = 0;

fn major() -> &'static Scale {
    ScaleId::Major.scale()
}

fn minor() -> &'static Scale {
    ScaleId::Minor.scale()
}

fn ch(root: u8, kind: ChordKind) -> Chord {
    chord(pc(root), kind)
}

fn names(chords: &[Chord]) -> Vec<String> {
    chords.iter().map(|c| roman(pc(C), c)).collect()
}

#[test]
fn degrees_have_their_function() {
    let f = |root, kind| function(major(), pc(C), &ch(root, kind));
    assert_eq!(f(0, ChordKind::Major), Some(Function::Tonic));
    assert_eq!(f(9, ChordKind::Minor), Some(Function::Tonic));
    assert_eq!(f(4, ChordKind::Minor), Some(Function::Tonic));
    assert_eq!(f(2, ChordKind::Minor7), Some(Function::Subdominant));
    assert_eq!(f(5, ChordKind::Major), Some(Function::Subdominant));
    assert_eq!(f(7, ChordKind::Dominant7), Some(Function::Dominant));
    assert_eq!(f(11, ChordKind::Diminished), Some(Function::Dominant));
    assert_eq!(f(3, ChordKind::Major), None, "♭III est un emprunt en do majeur");
    let penta = ScaleId::Pentatonic.scale();
    assert_eq!(function(penta, pc(C), &ch(0, ChordKind::Major)), None);
}

#[test]
fn roman_numerals_read_like_a_lead_sheet() {
    let chords = [
        ch(2, ChordKind::Minor7),
        ch(7, ChordKind::Dominant7),
        ch(0, ChordKind::Major7),
        ch(11, ChordKind::HalfDiminished7),
        ch(11, ChordKind::Diminished),
    ];
    assert_eq!(names(&chords), ["ii7", "V7", "Imaj7", "viiø7", "vii°"]);
    let minor_loop = [
        ch(0, ChordKind::Minor),
        ch(8, ChordKind::Major),
        ch(3, ChordKind::Major),
        ch(10, ChordKind::Major),
    ];
    assert_eq!(names(&minor_loop), ["i", "♭VI", "♭III", "♭VII"]);
    assert_eq!(names(&[ch(1, ChordKind::Dominant7)]), ["♭II7"]);
}

#[test]
fn cadences_are_named() {
    let c = |scale, before, last| cadence(scale, pc(C), &before, &last);
    let one = ch(0, ChordKind::Major);
    assert_eq!(
        c(major(), ch(7, ChordKind::Dominant7), one.clone()),
        Some(Cadence::Authentic)
    );
    assert_eq!(
        c(major(), ch(11, ChordKind::Diminished), one.clone()),
        Some(Cadence::Authentic)
    );
    assert_eq!(c(major(), ch(5, ChordKind::Major), one.clone()), Some(Cadence::Plagal));
    assert_eq!(
        c(minor(), ch(7, ChordKind::Minor), ch(0, ChordKind::Minor)),
        Some(Cadence::Modal)
    );
    assert_eq!(
        c(minor(), ch(10, ChordKind::Major), ch(0, ChordKind::Minor)),
        Some(Cadence::Modal)
    );
    assert_eq!(
        c(major(), ch(7, ChordKind::Dominant7), ch(9, ChordKind::Minor)),
        Some(Cadence::Deceptive)
    );
    assert_eq!(c(major(), one.clone(), ch(7, ChordKind::Major)), Some(Cadence::Half));
    assert_eq!(c(major(), one, ch(9, ChordKind::Minor)), None);
}

#[test]
fn secondary_dominants_aim_at_a_chord() {
    let ii = ch(2, ChordKind::Minor);
    assert_eq!(secondary_dominant(&ii), Some(ch(9, ChordKind::Dominant7)), "V7/ii = A7");
    assert_eq!(
        secondary_dominant(&ch(7, ChordKind::Major)),
        Some(ch(2, ChordKind::Dominant7)),
        "V7/V = D7"
    );
    assert_eq!(secondary_dominant(&ch(11, ChordKind::Diminished)), None);
    assert_eq!(
        secondary_leading_tone(&ch(7, ChordKind::Major)),
        Some(ch(6, ChordKind::Diminished7)),
        "vii°7/V = F#°7"
    );
    assert_eq!(
        two_five(&ch(0, ChordKind::Major)),
        Some([ch(2, ChordKind::Minor7), ch(7, ChordKind::Dominant7)])
    );
    assert_eq!(
        two_five(&ch(9, ChordKind::Minor)),
        Some([ch(11, ChordKind::HalfDiminished7), ch(4, ChordKind::Dominant7)]),
        "vers un accord mineur, le ii est demi-diminué"
    );
}

#[test]
fn substitutions_keep_the_function() {
    assert_eq!(
        tritone_substitute(&ch(7, ChordKind::Dominant7)),
        Some(ch(1, ChordKind::Dominant7)),
        "G7 → D♭7"
    );
    assert_eq!(tritone_substitute(&ch(7, ChordKind::Minor7)), None);
    let rel = relatives(major(), pc(C), &ch(0, ChordKind::Major));
    assert_eq!(names(&rel), ["vi", "iii"]);
    let rel = relatives(major(), pc(C), &ch(5, ChordKind::Major));
    assert_eq!(names(&rel), ["ii", "vi"]);
    assert_eq!(relatives(major(), pc(C), &ch(1, ChordKind::Major)), Vec::<Chord>::new());
}

#[test]
fn the_parallel_scale_lends_its_chords() {
    let iv = ch(5, ChordKind::Major);
    assert_eq!(
        modal_interchange(major(), minor(), pc(C), &iv),
        Some(ch(5, ChordKind::Minor)),
        "le iv mineur emprunté"
    );
    assert_eq!(
        modal_interchange(major(), minor(), pc(C), &ch(7, ChordKind::Diminished)),
        Some(ch(7, ChordKind::Minor))
    );
    let lent: Vec<String> = borrowable(major(), minor(), pc(C), 3)
        .iter()
        .map(|(_, c)| roman(pc(C), c))
        .collect();
    assert_eq!(lent, ["i", "ii°", "♭III", "iv", "v", "♭VI", "♭VII"]);
    let dorian = ScaleId::Dorian.scale();
    assert_eq!(
        modal_interchange(minor(), dorian, pc(C), &ch(5, ChordKind::Minor)),
        Some(ch(5, ChordKind::Major)),
        "le IV majeur du dorien dans un morceau en mineur"
    );
}

#[test]
fn turnarounds_lead_back_to_the_first_chord() {
    let first = ch(0, ChordKind::Minor);
    assert_eq!(
        turnaround(Turnaround::Dominant, &first),
        Some(vec![ch(7, ChordKind::Dominant7)])
    );
    assert_eq!(
        turnaround(Turnaround::TwoFive, &first),
        Some(vec![ch(2, ChordKind::HalfDiminished7), ch(7, ChordKind::Dominant7)])
    );
    assert_eq!(
        turnaround(Turnaround::Tritone, &first),
        Some(vec![ch(1, ChordKind::Dominant7)])
    );
    assert_eq!(turnaround(Turnaround::Dominant, &ch(0, ChordKind::Diminished)), None);
}
