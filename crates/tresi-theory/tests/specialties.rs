//! La basse chiffrée et l'analyse de Schenker.

mod common;

use common::{p, pc, values};
use tresi_theory::grammar::figured::{Figure, parse, realize, realize_satb};
use tresi_theory::grammar::key::Key;
use tresi_theory::grammar::satb::{check_chord, check_progression};
use tresi_theory::grammar::schenker::{Weighted, bass_arpeggiation, reduce, urlinie};

fn notes(bass: u8, figure: &str, key: Key) -> Vec<u8> {
    values(&realize(p(bass), &parse(figure).expect("chiffre connu"), key).expect("basse dans la gamme"))
}

#[test]
fn figures_read_with_their_abbreviations() {
    let ints = |t: &str| parse(t).map(|f| f.iter().map(|f| f.interval).collect::<Vec<_>>());
    assert_eq!(ints(""), Some(vec![3, 5]));
    assert_eq!(ints("6"), Some(vec![3, 6]));
    assert_eq!(ints("6/4"), Some(vec![4, 6]));
    assert_eq!(ints("7"), Some(vec![3, 5, 7]));
    assert_eq!(ints("6/5"), Some(vec![3, 5, 6]));
    assert_eq!(ints("4/3"), Some(vec![3, 4, 6]));
    assert_eq!(ints("2"), Some(vec![2, 4, 6]));
    assert_eq!(ints("8"), None);
    assert_eq!(ints("x"), None);
    assert_eq!(parse("#").expect("dièse seul")[0], Figure { interval: 3, alter: 1 });
    assert_eq!(parse("b6").expect("sixte bémol")[1], Figure { interval: 6, alter: -1 });
}

#[test]
fn figures_become_notes_of_the_key() {
    let c = Key::major(pc(0));
    assert_eq!(notes(48, "", c), [52, 55]);
    assert_eq!(notes(43, "7", c), [47, 50, 53]);
    assert_eq!(notes(47, "6", c), [50, 55]);
    assert_eq!(notes(50, "6/4", c), [55, 59]);
    assert_eq!(notes(53, "4/2", c), [55, 59, 62]);
    // En la mineur, le dièse seul hausse la tierce de la dominante : sol devient sol dièse (la sensible).
    assert_eq!(notes(40, "#", Key::minor(pc(9))), [44, 47]);
    assert_eq!(realize(p(49), &parse("").expect("vide"), c), None);
}

#[test]
fn a_figured_bass_is_realized_in_four_clean_voices() {
    let c = Key::major(pc(0));
    let mut previous = None;
    for (bass, figure) in [(48, ""), (41, ""), (43, "7"), (48, "")] {
        let figures = parse(figure).expect("chiffre connu");
        let chord = realize_satb(p(bass), &figures, c, previous.as_ref()).expect("une réalisation existe");
        assert_eq!(chord.voices[0], p(bass));
        assert_eq!(check_chord(&chord, c.tonic), vec![]);
        let wanted = realize(p(bass), &figures, c).expect("notes");
        for note in wanted
            .iter()
            .filter(|n| figures.len() < 3 || n.class() != p(bass + 7).class())
        {
            assert!(
                chord.voices.iter().any(|v| v.class() == note.class()),
                "{bass} {figure} {chord:?}"
            );
        }
        if let Some(before) = previous {
            assert_eq!(check_progression(&before, &chord, c.tonic), vec![]);
            let moved: u8 = (1..4).map(|i| chord.voices[i].distance(before.voices[i])).sum();
            assert!(moved <= 9, "les voix du dessus bougent peu : {moved}");
        }
        previous = Some(chord);
    }
}

fn w(pitch: u8, weight: f64) -> Weighted {
    Weighted {
        pitch: p(pitch),
        weight,
    }
}

#[test]
fn reduction_removes_ornaments_lighter_than_their_neighbours() {
    let c = Key::major(pc(0));
    // mi, fa (broderie légère), mi, ré, do.
    assert_eq!(
        reduce(&[w(64, 2.0), w(65, 0.5), w(64, 1.0), w(67, 2.0), w(60, 4.0)], c),
        [0, 2, 3, 4]
    );
    // do, ré (passage léger), mi : ré part ; un ré lourd reste.
    assert_eq!(reduce(&[w(60, 2.0), w(62, 1.0), w(64, 2.0)], c), [0, 2]);
    assert_eq!(reduce(&[w(60, 2.0), w(62, 3.0), w(64, 2.0)], c), [0, 1, 2]);
}

#[test]
fn the_fundamental_line_descends_to_the_tonic() {
    let c = Key::major(pc(0));
    let line = |v: &[u8]| v.iter().map(|&x| p(x)).collect::<Vec<_>>();
    let found = |v: &[u8]| urlinie(&line(v), c).map(|u| (u.head, u.places));
    assert_eq!(found(&[64, 62, 60]), Some((3, vec![0, 1, 2])));
    assert_eq!(found(&[67, 69, 65, 64, 62, 60]), Some((5, vec![0, 2, 3, 4, 5])));
    assert_eq!(found(&[72, 71, 69, 67, 65, 64, 62, 60]).map(|f| f.0), Some(8));
    assert_eq!(found(&[64, 62, 60, 62]), Some((3, vec![0, 1, 2])));
    assert_eq!(found(&[62, 64]), None);
    assert!(bass_arpeggiation(&line(&[48, 53, 55, 48]), c));
    assert!(!bass_arpeggiation(&line(&[48, 55]), c));
    assert!(!bass_arpeggiation(&line(&[48, 53, 48]), c));
}
