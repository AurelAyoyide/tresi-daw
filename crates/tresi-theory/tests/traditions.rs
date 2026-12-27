//! Les ragas, les familles de maqamat, les accordages, la série harmonique et l'orchestration.

mod common;

use common::{p, values};
use tresi_theory::instrument::Instrument;
use tresi_theory::maqam::{MAQAMAT, family};
use tresi_theory::orchestration::{assign, low_interval_limit, muddy, suited};
use tresi_theory::raga::{NAMED_MELAKARTAS, RAGAS, THAATS, Time, at, find, follows, melakarta};
use tresi_theory::spectral::{partial, series, spectral_chord};
use tresi_theory::tuning::{PELOG, SLENDRO, Temperament, cents, offsets};

#[test]
fn thaats_and_ragas_are_well_formed() {
    for (name, notes) in THAATS {
        assert_eq!(notes[0], 0, "{name}");
        assert!(notes.windows(2).all(|w| w[0] < w[1]), "{name}");
    }
    for raga in RAGAS {
        assert!(THAATS.iter().any(|t| t.0 == raga.thaat), "{}", raga.name);
        assert_eq!((raga.aroha[0], raga.aroha.last()), (0, Some(&12)), "{}", raga.name);
        assert_eq!((raga.avaroha[0], raga.avaroha.last()), (12, Some(&0)), "{}", raga.name);
        let notes: Vec<u8> = raga.aroha.iter().chain(raga.avaroha).map(|n| n % 12).collect();
        assert!(
            notes.contains(&raga.vadi) && notes.contains(&raga.samvadi),
            "{}",
            raga.name
        );
    }
    assert_eq!(find("yaman").map(|r| r.aroha[3]), Some(6));
    let sunset: Vec<&str> = at(Time::Sunset).iter().map(|r| r.name).collect();
    assert_eq!(sunset, ["Marwa", "Puriya Dhanashri"]);
}

#[test]
fn a_line_follows_its_raga() {
    let bhupali = find("Bhupali").expect("raga connu");
    assert!(follows(bhupali, &[0, 2, 4, 7, 9, 12, 9, 7]));
    assert!(!follows(bhupali, &[0, 5]));
    let desh = find("Desh").expect("raga connu");
    assert!(!follows(desh, &[2, 4]), "le ga ne monte pas dans Desh");
    assert!(follows(desh, &[5, 4, 2, 0]), "il descend");
}

#[test]
fn the_seventy_two_melakartas_follow_their_rule() {
    let all: Vec<[u8; 7]> = (1..=72).map(|n| melakarta(n).expect("1 à 72")).collect();
    for (i, scale) in all.iter().enumerate() {
        assert!(scale.windows(2).all(|w| w[0] < w[1]), "{}", i + 1);
        assert!(!all[..i].contains(scale), "{}", i + 1);
    }
    assert_eq!((melakarta(0), melakarta(73)), (None, None));
    let named = |n: u8| melakarta(n).expect("connu");
    assert_eq!(named(29), [0, 2, 4, 5, 7, 9, 11]);
    assert_eq!(named(65), [0, 2, 4, 6, 7, 9, 11]);
    assert_eq!(named(8), [0, 1, 3, 5, 7, 8, 10]);
    assert_eq!(named(20), [0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(named(22), THAATS[2].1, "Kharaharapriya = Kafi");
    assert_eq!(named(28), THAATS[1].1, "Harikambhoji = Khamaj");
    assert_eq!(named(15), THAATS[5].1, "Mayamalavagowla = Bhairav");
    assert_eq!(NAMED_MELAKARTAS.len(), 7);
}

#[test]
fn maqamat_come_in_families() {
    for maqam in MAQAMAT {
        assert!(MAQAMAT.iter().any(|m| m.name == maqam.family), "{}", maqam.family);
    }
    let names = |f: &str| family(f).iter().map(|m| m.name).collect::<Vec<_>>();
    assert_eq!(names("sikah"), ["Sikah", "Huzam"]);
    assert_eq!(names("Nikriz"), ["Nikriz", "Nawa Athar"]);
    assert_eq!(names("Hijaz"), ["Hijaz", "Hijazkar"]);
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn temperaments_differ_from_equal_by_known_amounts() {
    assert!(near(cents(3, 2), 701.955));
    assert!(near(cents(2, 1), 1200.0));
    assert_eq!(offsets(Temperament::Equal), [0.0; 12]);
    for t in [Temperament::Pythagorean, Temperament::Meantone, Temperament::Just] {
        assert!(near(offsets(t)[0], 0.0));
    }
    assert!(near(offsets(Temperament::Pythagorean)[7], 1.955));
    assert!(near(offsets(Temperament::Pythagorean)[4], 7.82));
    assert!(near(offsets(Temperament::Pythagorean)[3], -5.865));
    let just_third = offsets(Temperament::Just)[4];
    assert!(near(just_third, -13.686), "{just_third}");
    assert!(
        (offsets(Temperament::Meantone)[4] - just_third).abs() < 0.01,
        "tierce pure du mésotonique"
    );
    assert!(SLENDRO.windows(2).all(|w| w[1] - w[0] == 240));
    assert!(PELOG.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn the_harmonic_series() {
    let c2 = p(36);
    assert_eq!(partial(c2, 1), Some((p(36), 0)));
    assert_eq!(partial(c2, 2), Some((p(48), 0)));
    assert_eq!(partial(c2, 3), Some((p(55), 2)));
    assert_eq!(partial(c2, 5), Some((p(64), -14)));
    assert_eq!(partial(c2, 7), Some((p(70), -31)));
    assert_eq!(partial(c2, 11), Some((p(78), -49)));
    assert_eq!(partial(c2, 0), None);
    assert_eq!(series(c2, 4).len(), 4);
    assert!(series(p(120), 10).len() < 10);
    assert_eq!(values(&spectral_chord(c2, &[4, 5, 6, 7])), [60, 64, 67, 70]);
}

#[test]
fn orchestration_keeps_low_chords_clear_and_gives_each_voice_an_instrument() {
    assert_eq!(low_interval_limit(4), 46);
    assert_eq!(low_interval_limit(0), 0);
    assert_eq!(muddy(&[p(36), p(40)]), [0]);
    assert_eq!(muddy(&[p(36), p(43), p(52), p(55)]), Vec::<usize>::new());
    assert_eq!(muddy(&[p(36), p(43), p(45)]), [1]);
    let line = [p(60), p(62), p(64)];
    assert!(suited(&line).contains(&Instrument::Piano));
    assert!(!suited(&[p(30)]).contains(&Instrument::Flute));
    let pool = [Instrument::Flute, Instrument::Viola, Instrument::Cello];
    assert_eq!(
        assign(&[p(79), p(36), p(64)], &pool),
        Some(vec![Instrument::Cello, Instrument::Viola, Instrument::Flute])
    );
    assert_eq!(assign(&[p(20)], &pool), None);
}
