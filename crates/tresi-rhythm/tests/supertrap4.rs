//! La super trap 4 : la perc en ornement, une ouverte au plus par cellule (`docs/rythmes/SUPER-TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::critic::issues;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

const STEP: u32 = 120;

fn loop_of(version: u32, seed: u64, energy: u32) -> Rhythm {
    let c = format!("supertrap-{version}-{}-144-{energy}-{}", seed * 7_919 + 3, seed % 12);
    generate(&parse_code(&c).unwrap_or_else(|e| panic!("{c} : {e}")))
}

fn starts(r: &Rhythm, key: TrackKey) -> Vec<u32> {
    r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect()
}

/// Au plus quatre ouvertes (une par cellule), jamais sur une charleston fermée ; de 0 à 4 coups de perc, en fin de
/// mesure ; aucune erreur du contrôleur.
#[test]
fn open_hats_and_perc_stay_rare() {
    let mut no_perc = 0;
    for energy in [15, 50, 85] {
        for seed in 0..300 {
            let r = loop_of(4, seed, energy);
            let (opens, hats) = (starts(&r, TrackKey::OpenHat), starts(&r, TrackKey::Hat));
            assert!(opens.len() <= 4, "{seed} {energy} : {opens:?}");
            assert!(opens.iter().all(|o| !hats.contains(o)), "{seed} {energy}");
            let perc = starts(&r, TrackKey::Perc);
            assert!(
                perc.len() <= 4 && perc.iter().all(|t| t / STEP % 16 >= 10),
                "{seed} {energy} : {perc:?}"
            );
            no_perc += usize::from(perc.is_empty());
            assert_eq!(issues(&r), Vec::<String>::new(), "{seed} {energy}");
        }
    }
    assert!((270..=450).contains(&no_perc), "boucles sans perc : {no_perc} sur 900");
}

/// Le kick, le clap, la snare et la 808 sont ceux de la super trap 3.
#[test]
fn only_the_highs_change() {
    for seed in 0..300 {
        let (three, four) = (loop_of(3, seed, 50), loop_of(4, seed, 50));
        for key in [TrackKey::Kick, TrackKey::Clap, TrackKey::Snare, TrackKey::Bass808] {
            assert_eq!(three.track(key), four.track(key), "{seed} {key:?}");
        }
    }
}

#[test]
fn super_trap_4_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "supertrap-4-1-144-50-0",
            "25b67f8bd12a08a5adbf20e48a6c1d70043e4f58bd4a7d1a148bf8f7a781da75",
        ),
        (
            "supertrap-4-118743-130-20-7",
            "6eb7e3ccc96a46124a2213252f345315211da0203b7ea751c526ec6f29583f64",
        ),
        (
            "supertrap-4-99-170-90-11",
            "81b68e239b005507136f89a744ede57dcd824f4ef3a07a798529e47cfb407072",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
