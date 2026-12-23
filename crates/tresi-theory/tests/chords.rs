//! Les accords : le dictionnaire est cohérent, et les accords d'un degré sont ceux de la théorie.

mod common;

use common::pc;
use tresi_theory::chord::{dictionary, find, on_degree};
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::pitch::PitchClass;
use tresi_theory::scale::ScaleId;

#[test]
fn every_quality_is_unique_and_well_formed() {
    let all = dictionary();
    assert_eq!(all.len(), 139);
    for (index, quality) in all.iter().enumerate() {
        let classes = PitchClassSet::from_intervals(&quality.intervals);
        assert_eq!(classes.len() as usize, quality.intervals.len(), "{}", quality.key);
        assert!(quality.intervals.len() <= 8, "{}", quality.key);
        assert!(quality.intervals.windows(2).all(|w| w[0] < w[1]), "{}", quality.key);
        assert!(
            all[..index]
                .iter()
                .all(|q| q.key != quality.key && q.intervals != quality.intervals),
            "{}",
            quality.key
        );
    }
}

#[test]
fn common_chords_have_their_usual_names() {
    let check = |key: &str, symbol: &str, intervals: &[u8]| {
        let quality = find(key).unwrap_or_else(|| panic!("{key} manque"));
        assert_eq!(
            (quality.symbol.as_str(), quality.intervals.as_slice()),
            (symbol, intervals)
        );
    };
    check("maj", "maj", &[0, 4, 7]);
    check("min7", "m7", &[0, 3, 7, 10]);
    check("dom7", "7", &[0, 4, 7, 10]);
    check("maj7", "maj7", &[0, 4, 7, 11]);
    check("dimHalf7", "ø7", &[0, 3, 6, 10]);
    check("min7b9", "m7(♭9)", &[0, 3, 7, 10, 13]);
    check("addsharp11", "add(♯11)", &[0, 4, 7, 18]);
    check("power", "5", &[0, 7]);
}

#[test]
fn degree_chords_of_c_major() {
    let major = ScaleId::Major.scale();
    let named = |degree: usize, tones: usize| {
        let chord = on_degree(major, pc(0), degree, tones);
        (chord.root.value(), chord.quality().map(|q| q.key.as_str()))
    };
    assert_eq!(named(0, 3), (0, Some("maj")));
    assert_eq!(named(1, 3), (2, Some("min")));
    assert_eq!(named(4, 4), (7, Some("dom7")));
    assert_eq!(named(6, 3), (11, Some("dim")));
    assert_eq!(named(6, 4), (11, Some("dimHalf7")));
    assert_eq!(named(0, 4), (0, Some("maj7")));
}

#[test]
fn a_chord_knows_its_pitch_classes() {
    let chord = on_degree(ScaleId::Minor.scale(), pc(9), 0, 4);
    let classes: Vec<u8> = chord.classes().iter().map(PitchClass::value).collect();
    assert_eq!(classes, [0, 4, 7, 9], "la mineur septième : la, do, mi, sol");
    assert!(chord.contains(pc(7)));
    assert!(!chord.contains(pc(11)));
}

#[test]
fn every_common_kind_has_a_name_in_the_dictionary() {
    use tresi_theory::chord::ChordKind::{self, *};
    let kinds: [ChordKind; 18] = [
        Major,
        Minor,
        Diminished,
        Augmented,
        Sus2,
        Sus4,
        Power,
        Major7,
        Minor7,
        Dominant7,
        HalfDiminished7,
        Diminished7,
        MinorMajor7,
        Major9,
        Minor9,
        Dominant9,
        Add9,
        Minor6,
    ];
    for kind in kinds {
        assert!(kind.quality().is_some(), "{kind:?} n'est pas dans le dictionnaire");
    }
    assert_eq!(Minor7.quality().map(|q| q.symbol.as_str()), Some("m7"));
}
