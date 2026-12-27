//! La grammaire de l'harmonie, les couleurs et les tonalités : accords rares, tonalité d'une mélodie, modulation.

mod common;

use common::{p, pc};
use tresi_theory::chord::{Chord, ChordKind};
use tresi_theory::grammar::chord;
use tresi_theory::grammar::chromatic::{
    AugmentedSixth, augmented_sixth, backdoor_dominant, chromatic_mediants, neapolitan, picardy_third,
};
use tresi_theory::grammar::function::roman;
use tresi_theory::grammar::key::{Key, key_of, rank};
use tresi_theory::grammar::modulation::{closely_related, modulate, pivot_chords, relative};

fn ch(root: u8, kind: ChordKind) -> Chord {
    chord(pc(root), kind)
}

#[test]
fn the_neapolitan_sits_on_its_third() {
    let n6 = neapolitan(pc(0));
    assert_eq!(n6.chord, ch(1, ChordKind::Major), "ré♭ majeur en do");
    assert_eq!(n6.bass, pc(5), "sur fa");
    assert_eq!(roman(pc(0), &n6.chord), "♭II");
}

#[test]
fn augmented_sixths_spread_onto_the_dominant() {
    let classes = |kind| -> Vec<u8> {
        let mut v: Vec<u8> = augmented_sixth(kind, pc(0))
            .classes()
            .iter()
            .map(tresi_theory::pitch::PitchClass::value)
            .collect();
        v.sort_unstable();
        v
    };
    // En do : la♭ (8), do (0), fa♯ (6) ; la française ajoute ré (2), l'allemande mi♭ (3).
    assert_eq!(classes(AugmentedSixth::Italian), [0, 6, 8]);
    assert_eq!(classes(AugmentedSixth::French), [0, 2, 6, 8]);
    assert_eq!(classes(AugmentedSixth::German), [0, 3, 6, 8]);
    assert_eq!(
        augmented_sixth(AugmentedSixth::German, pc(0)).root,
        pc(8),
        "la ♭6 à la basse"
    );
}

#[test]
fn other_colours() {
    let mediants: Vec<u8> = chromatic_mediants(&ch(0, ChordKind::Major))
        .iter()
        .map(|c| c.root.value())
        .collect();
    assert_eq!(mediants, [4, 8, 3, 9], "mi, la♭, mi♭ et la majeurs");
    assert_eq!(backdoor_dominant(pc(0)), ch(10, ChordKind::Dominant7));
    assert_eq!(picardy_third(pc(9)), ch(9, ChordKind::Major));
}

#[test]
fn a_c_major_melody_is_found_in_c_major() {
    // Do ré mi fa sol la si do, la tonique et la dominante plus longues.
    let line: Vec<_> = [
        (60, 2.0),
        (62, 1.0),
        (64, 1.0),
        (65, 1.0),
        (67, 2.0),
        (69, 1.0),
        (71, 1.0),
        (72, 2.0),
    ]
    .iter()
    .map(|&(n, d)| (p(n), d))
    .collect();
    assert_eq!(key_of(&line).map(|e| e.key), Some(Key::major(pc(0))));
}

#[test]
fn a_minor_melody_with_its_leading_tone_is_found_in_a_minor() {
    let line: Vec<_> = [
        (69, 2.0),
        (72, 1.0),
        (76, 2.0),
        (74, 1.0),
        (72, 1.0),
        (71, 1.0),
        (68, 1.0),
        (69, 3.0),
    ]
    .iter()
    .map(|&(n, d)| (p(n), d))
    .collect();
    let best = key_of(&line).expect("une tonalité");
    assert_eq!(best.key.name(), "Am");
    assert!(best.correlation > 0.5, "{}", best.correlation);
    assert_eq!(key_of(&[]), None);
    assert_eq!(rank(&[0.0; 12]).len(), 24);
}

#[test]
fn neighbour_keys_and_pivots() {
    let c = Key::major(pc(0));
    assert_eq!(relative(c), Key::minor(pc(9)));
    assert_eq!(relative(Key::minor(pc(9))), c);
    let names: Vec<String> = closely_related(c).iter().map(|k| k.name()).collect();
    assert_eq!(names, ["Am", "G", "Em", "F", "Dm"]);
    let pivots: Vec<String> = pivot_chords(c, Key::major(pc(7)))
        .iter()
        .map(|chord| roman(pc(0), chord))
        .collect();
    assert_eq!(pivots, ["I", "iii", "V", "vi"], "les accords communs à do et sol");
}

#[test]
fn modulating_uses_a_pivot_then_the_new_dominant() {
    let path = modulate(Key::major(pc(0)), Key::major(pc(7))).expect("do vers sol");
    // Le la mineur (vi de do, ii de sol), puis ré 7, puis sol.
    assert_eq!(
        path,
        [
            ch(9, ChordKind::Minor),
            ch(2, ChordKind::Dominant7),
            ch(7, ChordKind::Major)
        ]
    );
    let to_minor = modulate(Key::major(pc(0)), Key::minor(pc(9))).expect("do vers la mineur");
    assert_eq!(to_minor.last(), Some(&ch(9, ChordKind::Minor)));
    assert_eq!(to_minor[1], ch(4, ChordKind::Dominant7), "mi 7, avec la sensible sol♯");
    assert_eq!(
        modulate(Key::major(pc(0)), Key::major(pc(6))),
        None,
        "fa♯ majeur ne partage aucun accord"
    );
}
