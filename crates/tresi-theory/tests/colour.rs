//! Le jazz, l'harmonie négative, les tessitures, les maqamat, les rythmes du monde, la quarte et sixte de cadence.

mod common;

use common::{p, pc, values};
use tresi_theory::chord::{Chord, ChordKind};
use tresi_theory::grammar::chord;
use tresi_theory::grammar::jazz::{UpperStructure, chord_scale, coltrane_cycle, quartal, so_what, upper_structure};
use tresi_theory::grammar::negative::negative;
use tresi_theory::grammar::phrase::{cadential_six_four, pedal};
use tresi_theory::instrument::{Instrument, comfortable, compass, playable, written};
use tresi_theory::maqam::{MAQAMAT, find, pitch_bend, to_midi};
use tresi_theory::rhythm::{TALAS, euclidean, rotate, timeline};
use tresi_theory::scale::ScaleId;

fn ch(root: u8, kind: ChordKind) -> Chord {
    chord(pc(root), kind)
}

#[test]
fn each_chord_has_its_scale() {
    let s = |c: Chord| chord_scale(&c);
    assert_eq!(s(ch(2, ChordKind::Minor7)), Some(ScaleId::Dorian));
    assert_eq!(s(ch(7, ChordKind::Dominant7)), Some(ScaleId::Mixolydian));
    assert_eq!(s(ch(0, ChordKind::Major7)), Some(ScaleId::Major));
    assert_eq!(s(ch(11, ChordKind::HalfDiminished7)), Some(ScaleId::Locrian));
    assert_eq!(s(ch(0, ChordKind::Diminished7)), Some(ScaleId::DiminishedWH));
    assert_eq!(s(ch(0, ChordKind::MinorMajor7)), Some(ScaleId::MelodicMin));
    assert_eq!(s(ch(0, ChordKind::Augmented)), Some(ScaleId::WholeTone));
    let altered = Chord {
        root: pc(7),
        intervals: vec![0, 4, 7, 10, 13],
    };
    assert_eq!(s(altered), Some(ScaleId::Altered));
    let lydian_dominant = Chord {
        root: pc(7),
        intervals: vec![0, 4, 7, 10, 18],
    };
    assert_eq!(s(lydian_dominant), Some(ScaleId::LydianDominant));
    assert_eq!(s(ch(0, ChordKind::Power)), None);
}

#[test]
fn modern_voicings() {
    assert_eq!(quartal(p(52), 4).map(|v| values(&v)), Some(vec![52, 57, 62, 67]));
    assert_eq!(so_what(p(52)).map(|v| values(&v)), Some(vec![52, 57, 62, 67, 71]));
    let c7 = ch(0, ChordKind::Dominant7);
    assert_eq!(upper_structure(&c7, UpperStructure::Two), Some(ch(2, ChordKind::Major)));
    assert_eq!(
        upper_structure(&c7, UpperStructure::FlatSix),
        Some(ch(8, ChordKind::Major))
    );
    assert_eq!(upper_structure(&ch(0, ChordKind::Minor7), UpperStructure::Two), None);
    let roots: Vec<u8> = coltrane_cycle(pc(0)).iter().map(|c| c.root.value()).collect();
    assert_eq!(roots, [0, 3, 8, 11, 4, 7, 0]);
}

#[test]
fn negative_harmony_mirrors_the_key() {
    assert_eq!(
        negative(pc(0), &ch(0, ChordKind::Major)),
        ch(0, ChordKind::Minor),
        "I devient i"
    );
    assert_eq!(
        negative(pc(0), &ch(7, ChordKind::Dominant7)),
        ch(2, ChordKind::HalfDiminished7),
        "V7 devient iiø7"
    );
    assert_eq!(
        negative(pc(0), &ch(5, ChordKind::Major)),
        ch(7, ChordKind::Minor),
        "IV devient v"
    );
}

#[test]
fn every_instrument_has_a_sane_compass() {
    for instrument in Instrument::ALL {
        let c = compass(instrument);
        assert!(c.range.0 <= c.comfortable.0, "{instrument:?}");
        assert!(c.comfortable.0 < c.comfortable.1, "{instrument:?}");
        assert!(c.comfortable.1 <= c.range.1, "{instrument:?}");
    }
    assert!(playable(Instrument::Violin, &[p(55), p(100)]));
    assert!(!playable(Instrument::Violin, &[p(54)]), "sous le sol grave");
    assert!(!comfortable(Instrument::Soprano, &[p(84)]));
    assert_eq!(
        written(Instrument::Trumpet, p(60)),
        Some(p(62)),
        "la trompette en si♭ s'écrit un ton plus haut"
    );
    assert_eq!(written(Instrument::Horn, p(60)), Some(p(67)));
}

#[test]
fn maqamat_and_quarter_tones() {
    for maqam in MAQAMAT {
        assert_eq!(maqam.cents.len(), 7, "{}", maqam.name);
        assert_eq!(maqam.cents[0], 0);
        assert!(maqam.cents.windows(2).all(|w| w[0] < w[1]), "{}", maqam.name);
    }
    let rast = find("rast").expect("rast");
    assert_eq!(
        to_midi(p(60), rast.cents[2]),
        Some((p(63), 50)),
        "le mi demi-bémol : mi♭ plus 50 cents"
    );
    assert_eq!(pitch_bend(0, 2), 8192);
    assert_eq!(pitch_bend(50, 2), 10240);
    assert_eq!(pitch_bend(-200, 2), 0);
    assert_eq!(pitch_bend(200, 2), 16383);
}

fn hits(pattern: &[bool]) -> Vec<u8> {
    (0..u8::try_from(pattern.len()).unwrap_or(0))
        .filter(|&i| pattern[usize::from(i)])
        .collect()
}

fn is_rotation_of(pattern: &[bool], name: &str) -> bool {
    let t = timeline(name).expect("ligne du temps");
    (0..pattern.len()).any(|r| hits(&rotate(pattern, r)) == t.hits)
}

#[test]
fn world_rhythms() {
    assert_eq!(hits(&euclidean(3, 8)), timeline("tresillo").expect("tresillo").hits);
    assert!(is_rotation_of(&euclidean(5, 8), "cinquillo"));
    assert!(is_rotation_of(&euclidean(7, 12), "cloche bembé"));
    assert_eq!(euclidean(0, 4), [false; 4]);
    assert_eq!(
        TALAS.iter().map(tresi_theory::rhythm::Tala::beats).collect::<Vec<_>>(),
        [16, 7, 10, 12]
    );
}

#[test]
fn cadential_six_four_and_pedal() {
    let i64 = cadential_six_four(pc(0), false);
    assert_eq!((i64.chord, i64.bass), (ch(0, ChordKind::Major), pc(7)));
    let held = pedal(pc(7), &[ch(0, ChordKind::Major), ch(5, ChordKind::Major)]);
    assert!(held.iter().all(|s| s.bass == pc(7)));
}
