//! La 808 de la trap 5 : mesurée sur les 24 MIDI de 808 du kit de `ProofOnTheTrack` (`docs/mesures/PROOF-SINISTER.md`).
//! Seuls la 808 et le kick changent : les autres pistes restent celles de la trap 4, validée à l'écoute.

mod common;

use common::sha256;
use tresi_rhythm::{Note, Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Une cellule de deux mesures, en ticks.
const CELL: u32 = 32 * 120;

fn rhythm(version: u32, seed: u32, energy: u32, key: u32) -> Rhythm {
    let code = format!("trap-{version}-{seed}-140-{energy}-{key}");
    generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
}

fn track(r: &Rhythm, key: TrackKey) -> &[Note] {
    r.track(key).unwrap_or_default()
}

fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

#[test]
fn only_the_808_and_the_kick_change_from_trap_4() {
    for seed in 0..40 {
        let (four, five) = (rhythm(4, seed, 60, 0), rhythm(5, seed, 60, 0));
        for key in [
            TrackKey::Clap,
            TrackKey::Snare,
            TrackKey::Hat,
            TrackKey::OpenHat,
            TrackKey::Perc,
        ] {
            assert_eq!(four.track(key), five.track(key), "graine {seed}, {key:?}");
        }
    }
}

#[test]
fn the_808_plays_as_often_as_in_the_kit() {
    let (mut bass, mut kicks, mut roots, mut cells) = (0.0, 0.0, 0.0, 0.0);
    for seed in 0..300 {
        let r = rhythm(5, seed * 7_919 + 1, 50, 0);
        let b = track(&r, TrackKey::Bass808);
        bass += real(b.len());
        roots += real(b.iter().filter(|n| n.midi == 60).count());
        kicks += real(track(&r, TrackKey::Kick).len());
        cells += 4.0;
    }
    // Kit : 5,2 notes de 808 par cellule, la fondamentale sur 63 % des notes ; 4,5 kicks par cellule chez KC Supreme
    // (125 à 170 BPM).
    assert!(
        (4.8..=6.0).contains(&(bass / cells)),
        "808 par cellule : {}",
        bass / cells
    );
    assert!(
        (0.6..=0.76).contains(&(roots / bass)),
        "fondamentale : {}",
        roots / bass
    );
    assert!(
        (4.3..=5.3).contains(&(kicks / cells)),
        "kicks par cellule : {}",
        kicks / cells
    );
}

#[test]
fn every_cell_starts_on_its_root() {
    for seed in 0..100 {
        let key = seed % 12;
        let r = rhythm(5, seed, 50, key);
        let k = i32::try_from(key).unwrap_or_default();
        let root = 60 + if k <= 5 { k } else { k - 12 };
        for c in 0..4 {
            let first = track(&r, TrackKey::Bass808).iter().find(|n| n.start_tick >= c * CELL);
            let first = first.unwrap_or_else(|| panic!("graine {seed} : cellule {c} sans 808"));
            assert_eq!(
                (first.start_tick, first.midi),
                (c * CELL, root),
                "graine {seed}, cellule {c}"
            );
        }
    }
}

#[test]
fn trap_4_codes_stay_trap_4() {
    assert_eq!(rhythm(4, 5, 50, 0).engine_version, 4);
    assert_eq!(rhythm(5, 5, 50, 0).engine_version, 5);
}

#[test]
fn trap_5_codes_keep_their_loop() {
    // Empreintes du MIDI complet, figées le 2026-12-24 : une boucle qui change demande une trap 6.
    for (code, expected) in [
        (
            "trap-5-1-140-50-0",
            "563800b7f93fd9a5d1590fcad94b54daf34608ea300e7bfe93ff0bb8cbfe3b92",
        ),
        (
            "trap-5-118743-140-50-0",
            "cac1c21ff97c5b55b012638a86480c411ebf696a5da1aedf6fe0f43d87be01df",
        ),
        (
            "trap-5-77-155-85-9",
            "a0c7a00baf1e6cbaec772fbc4943fb3c314a62c09d61b0c1286263d8c7b47232",
        ),
    ] {
        let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
