//! La grammaire du morceau : formes, plan des tonalités, phrase classique, marches, accompagnement, notes étrangères.

mod common;

use common::{p, pc};
use tresi_theory::chord::ChordKind;
use tresi_theory::grammar::cadence::Cadence;
use tresi_theory::grammar::chord;
use tresi_theory::grammar::form::{Form, Section, energy, key_plan, sections, twelve_bar_blues};
use tresi_theory::grammar::function::roman;
use tresi_theory::grammar::key::Key;
use tresi_theory::grammar::nonchord::{NonChordTone, classify};
use tresi_theory::grammar::phrase::{PhraseForm, Sequence, alberti, parts, sequence, waltz};
use tresi_theory::pc_set::PitchClassSet;
use tresi_theory::scale::ScaleId;

fn bars(form: Form) -> u32 {
    sections(form).iter().map(|&(_, b)| u32::from(b)).sum()
}

#[test]
fn forms_have_their_length() {
    assert_eq!(bars(Form::Aaba), 32);
    assert_eq!(bars(Form::Rap), 64);
    assert_eq!(bars(Form::TwelveBarBlues), 12);
    assert_eq!(sections(Form::Rondo).iter().filter(|s| s.0 == Section::A).count(), 3);
    assert!(energy(Section::Chorus) > energy(Section::Verse));
    assert!(energy(Section::Verse) > energy(Section::Intro));
}

#[test]
fn a_sonata_leaves_home_and_comes_back() {
    let names = |home| -> Vec<String> { key_plan(Form::Sonata, home).iter().map(|k| k.name()).collect() };
    assert_eq!(names(Key::major(pc(0))), ["C", "C", "G", "Am", "C", "C", "C"]);
    assert_eq!(names(Key::minor(pc(9))), ["Am", "Am", "C", "C", "Am", "Am", "Am"]);
    let pop = key_plan(Form::Pop, Key::major(pc(0)));
    assert_eq!(pop[7], Key::major(pc(5)), "le pont à la sous-dominante");
}

#[test]
fn the_twelve_bar_blues() {
    let roots: Vec<u8> = twelve_bar_blues(pc(0)).iter().map(|c| c.root.value()).collect();
    assert_eq!(roots, [0, 0, 0, 0, 5, 5, 0, 0, 7, 5, 0, 7]);
}

#[test]
fn classical_phrases_end_on_cadences() {
    let period = parts(PhraseForm::Period);
    assert_eq!(
        period.iter().map(|p| p.cadence).collect::<Vec<_>>(),
        [Some(Cadence::Half), Some(Cadence::Authentic)]
    );
    let sentence = parts(PhraseForm::Sentence);
    assert_eq!(sentence.iter().map(|p| u32::from(p.bars)).sum::<u32>(), 8);
    assert_eq!(sentence.last().and_then(|p| p.cadence), Some(Cadence::Authentic));
}

#[test]
fn sequences_walk_through_the_scale() {
    let major = ScaleId::Major.scale();
    let names = |s, start, len| -> Vec<String> {
        sequence(major, pc(0), s, start, len)
            .iter()
            .map(|c| roman(pc(0), c))
            .collect()
    };
    assert_eq!(
        names(Sequence::DescendingFifths, 0, 8),
        ["I", "IV", "vii°", "iii", "vi", "ii", "V", "I"]
    );
    assert_eq!(names(Sequence::DescendingFifths, 5, 4), ["vi", "ii", "V", "I"]);
    assert_eq!(names(Sequence::DescendingThirds, 0, 4), ["I", "vi", "IV", "ii"]);
    assert_eq!(names(Sequence::AscendingSteps, 0, 4), ["I", "ii", "iii", "IV"]);
}

#[test]
fn piano_accompaniments() {
    assert_eq!(alberti(p(48), p(52), p(55)), [p(48), p(55), p(52), p(55)]);
    let [bass, two, three] = waltz(p(43), &[p(59), p(62), p(65)]);
    assert_eq!(bass, [p(43)]);
    assert_eq!(two, three);
}

#[test]
fn non_chord_tones_are_named() {
    let c = chord(pc(0), ChordKind::Major).classes();
    let g = chord(pc(7), ChordKind::Major).classes();
    let none = PitchClassSet::EMPTY;
    let k = |a, b, n, here, next| classify(p(a), p(b), p(n), here, next);
    assert_eq!(k(60, 62, 64, c, none), Some(NonChordTone::Passing), "do – ré – mi");
    assert_eq!(k(64, 65, 64, c, none), Some(NonChordTone::Neighbor), "mi – fa – mi");
    assert_eq!(
        k(65, 65, 64, c, none),
        Some(NonChordTone::Suspension),
        "le fa tenu descend sur mi (4 – 3)"
    );
    assert_eq!(
        k(57, 65, 64, c, none),
        Some(NonChordTone::Appoggiatura),
        "saut sur fa, résolu sur mi"
    );
    assert_eq!(
        k(64, 65, 60, c, none),
        Some(NonChordTone::Escape),
        "mi – fa, puis saut vers do"
    );
    assert_eq!(
        k(64, 62, 62, c, g),
        Some(NonChordTone::Anticipation),
        "le ré de sol, en avance"
    );
    assert_eq!(k(60, 64, 67, c, none), None, "mi est une note de do majeur");
}
