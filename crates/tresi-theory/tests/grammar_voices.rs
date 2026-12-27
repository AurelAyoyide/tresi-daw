//! La grammaire de l'harmonie, les voix : renversements, passage, dispositions, tension, contrepoint.

mod common;

use common::{p, pc, values};
use tresi_theory::chord::{Chord, ChordKind};
use tresi_theory::grammar::chord;
use tresi_theory::grammar::counterpoint::{leading_tone_resolves, parallel_perfects};
use tresi_theory::grammar::inversion::{Inversion, bass, inversion_of, smoothest};
use tresi_theory::grammar::passing::{passing_diminished, passing_inversion};
use tresi_theory::grammar::tension::{NoteRole, chord_tension, note_role, phrase_arc};
use tresi_theory::scale::{Scale, ScaleId};
use tresi_theory::voicing::{drop2, drop3, shell};

const C: u8 = 0;

const NO_PAIR: [(usize, usize); 0] = [];

fn major() -> &'static Scale {
    ScaleId::Major.scale()
}

fn ch(root: u8, kind: ChordKind) -> Chord {
    chord(pc(root), kind)
}

#[test]
fn inversions_put_another_note_in_the_bass() {
    let c7 = ch(0, ChordKind::Dominant7);
    assert_eq!(bass(&c7, Inversion::First), Some(pc(4)));
    assert_eq!(bass(&c7, Inversion::Third), Some(pc(10)));
    assert_eq!(bass(&ch(0, ChordKind::Major), Inversion::Third), None);
    assert_eq!(inversion_of(&c7, pc(7)), Some(Inversion::Second));
    assert_eq!(inversion_of(&c7, pc(2)), None);
    // Après un do grave (48), l'accord de la mineur se prend sur do (premier renversement) : la basse ne bouge pas.
    assert_eq!(
        smoothest(p(48), &ch(9, ChordKind::Minor)),
        Some((Inversion::First, p(48)))
    );
    // Après un do, sol majeur : si (un demi-ton) plutôt que sol (une quarte).
    assert_eq!(
        smoothest(p(48), &ch(7, ChordKind::Major)),
        Some((Inversion::First, p(47)))
    );
}

#[test]
fn passing_chords_make_the_bass_walk() {
    let one = ch(0, ChordKind::Major);
    let slash = passing_inversion(&one, &ch(5, ChordKind::Major)).expect("I – I/3 – IV");
    assert_eq!((slash.chord, slash.bass), (one.clone(), pc(4)));
    assert_eq!(passing_inversion(&one, &ch(7, ChordKind::Major)), None);
    assert_eq!(
        passing_diminished(&one, &ch(2, ChordKind::Minor)),
        Some(ch(1, ChordKind::Diminished7)),
        "I – ♯I°7 – ii"
    );
    assert_eq!(passing_diminished(&one, &ch(5, ChordKind::Major)), None);
}

#[test]
fn open_voicings_and_shells() {
    let cmaj7 = [p(60), p(64), p(67), p(71)];
    assert_eq!(values(&drop2(&cmaj7)), [55, 60, 64, 71], "le sol descend d'une octave");
    assert_eq!(values(&drop3(&cmaj7)), [52, 60, 67, 71], "le mi descend d'une octave");
    assert_eq!(values(&drop2(&[p(60), p(64)])), [60, 64], "trop peu de voix : inchangé");
    assert_eq!(shell(&ch(7, ChordKind::Dominant7)), Some([pc(7), pc(11), pc(5)]));
    assert_eq!(shell(&ch(0, ChordKind::Diminished7)), Some([pc(0), pc(3), pc(9)]));
    assert_eq!(shell(&ch(0, ChordKind::Major)), None);
    assert_eq!(
        shell(&ch(0, ChordKind::Minor6)),
        None,
        "la sixte n'est pas une septième"
    );
}

#[test]
fn tension_grows_away_from_the_tonic() {
    let t = |c: Chord| chord_tension(major(), pc(C), &c);
    let tonic = t(ch(0, ChordKind::Major));
    let sub = t(ch(5, ChordKind::Major));
    let dom = t(ch(7, ChordKind::Major));
    let dom7 = t(ch(7, ChordKind::Dominant7));
    assert_eq!(tonic, 0);
    assert!(tonic < sub && sub < dom && dom < dom7, "{tonic} {sub} {dom} {dom7}");
    assert!(t(ch(0, ChordKind::Major7)) > tonic, "la septième majeure frotte un peu");
}

#[test]
fn notes_over_a_chord_have_a_role() {
    let r = |c: Chord, note| note_role(major(), pc(C), &c, pc(note));
    let one = ch(0, ChordKind::Major);
    assert_eq!(r(one.clone(), 4), NoteRole::ChordTone);
    assert_eq!(r(one.clone(), 2), NoteRole::Tension, "la 9e");
    assert_eq!(r(one.clone(), 9), NoteRole::Tension, "la 13e");
    assert_eq!(r(one.clone(), 5), NoteRole::Avoid, "la 11e d'un accord majeur");
    assert_eq!(r(one, 3), NoteRole::Outside);
    assert_eq!(
        r(ch(9, ChordKind::Minor7), 5),
        NoteRole::Avoid,
        "la ♭13 d'un accord mineur"
    );
    assert_eq!(
        r(ch(9, ChordKind::Minor7), 2),
        NoteRole::Tension,
        "la 11e d'un accord mineur"
    );
    let harmonic = ScaleId::Harmonic.scale();
    assert_eq!(
        note_role(harmonic, pc(C), &ch(7, ChordKind::Dominant7), pc(8)),
        NoteRole::Tension,
        "le ♭9 de la dominante en mineur harmonique"
    );
}

#[test]
fn a_phrase_rises_then_comes_to_rest() {
    assert_eq!(phrase_arc(0), Vec::<u8>::new());
    assert_eq!(phrase_arc(1), [0]);
    assert_eq!(phrase_arc(2), [100, 0]);
    assert_eq!(phrase_arc(4), [0, 50, 100, 0]);
    let arc = phrase_arc(8);
    let peak = arc.iter().position(|&v| v == 100).expect("un sommet");
    assert_eq!(peak, 5, "{arc:?}");
    assert_eq!((arc[0], arc[7]), (0, 0));
    assert!(arc[..=peak].windows(2).all(|w| w[0] <= w[1]));
    assert!(arc[peak..].windows(2).all(|w| w[0] >= w[1]));
}

#[test]
fn parallel_fifths_and_octaves_are_found() {
    // Do – sol à la quinte, puis ré – la : quintes parallèles.
    assert_eq!(parallel_perfects(&[p(48), p(55)], &[p(50), p(57)]), [(0, 1)]);
    // Do – do à l'octave, puis ré – ré : octaves parallèles.
    assert_eq!(parallel_perfects(&[p(48), p(60)], &[p(50), p(62)]), [(0, 1)]);
    // Quintes par mouvement contraire (sol grave, ré aigu) : la règle ne compte que le mouvement semblable.
    assert_eq!(parallel_perfects(&[p(48), p(55)], &[p(43), p(62)]), NO_PAIR);
    // Une voix tenue : pas de parallèle.
    assert_eq!(parallel_perfects(&[p(48), p(55)], &[p(48), p(55)]), NO_PAIR);
    // C → F en conduite des voix minimale : rien.
    assert_eq!(
        parallel_perfects(&[p(48), p(64), p(67)], &[p(53), p(65), p(69)]),
        NO_PAIR
    );
}

#[test]
fn the_leading_tone_rises() {
    let g7 = [p(43), p(59), p(62), p(65)];
    assert_eq!(
        leading_tone_resolves(&g7, &[p(48), p(60), p(64), p(64)], pc(C)),
        Some(true)
    );
    assert_eq!(
        leading_tone_resolves(&g7, &[p(48), p(55), p(64), p(64)], pc(C)),
        Some(false)
    );
    assert_eq!(leading_tone_resolves(&[p(48), p(55)], &[p(48), p(55)], pc(C)), None);
}
