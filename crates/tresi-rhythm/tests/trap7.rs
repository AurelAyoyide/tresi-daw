//! La trap 7 : la charleston ouverte rare, à une seule place pour toute la boucle (`docs/rythmes/TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

const STEP: u32 = 120;

fn loop_of(version: u32, seed: u64, energy: u32) -> Rhythm {
    let c = format!("trap-{version}-{}-140-{energy}-{}", seed * 7_919 + 3, seed % 12);
    generate(&parse_code(&c).unwrap_or_else(|e| panic!("{c} : {e}")))
}

fn starts(r: &Rhythm, key: TrackKey) -> Vec<u32> {
    r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect()
}

/// Au plus quatre ouvertes (une mesure sur deux), toutes à la même place ; en moyenne bien moins d'une par mesure ;
/// aucune charleston fermée sous une ouverte.
#[test]
fn open_hats_are_rare_and_keep_one_place() {
    let mut total = 0;
    for energy in [15, 50, 85] {
        for seed in 0..300 {
            let r = loop_of(7, seed, energy);
            let opens = starts(&r, TrackKey::OpenHat);
            assert!(opens.len() <= 4, "{seed} {energy} : {opens:?}");
            let mut places: Vec<u32> = opens.iter().map(|t| t / STEP % 16).collect();
            places.dedup();
            assert!(places.len() <= 1, "{seed} {energy} : {opens:?}");
            let hats = starts(&r, TrackKey::Hat);
            assert!(opens.iter().all(|o| !hats.contains(o)), "{seed} {energy}");
            total += opens.len();
        }
    }
    // Sur 900 boucles de 8 mesures : de 0,2 à 0,4 ouverte par mesure.
    assert!((1_440..=2_880).contains(&total), "ouvertes : {total}");
}

/// Seules les charlestons et la perc changent : le kick, le clap, la snare et la 808 sont ceux de la trap 6 ; la perc
/// devient un ornement (voir plus bas).
#[test]
fn only_the_hats_change() {
    for seed in 0..300 {
        let (six, seven) = (loop_of(6, seed, 50), loop_of(7, seed, 50));
        for key in [TrackKey::Kick, TrackKey::Clap, TrackKey::Snare, TrackKey::Bass808] {
            assert_eq!(six.track(key), seven.track(key), "{seed} {key:?}");
        }
    }
}

/// La perc est un ornement : absente de 4 boucles sur 10, sinon de 1 à 4 coups dans la boucle, en fin de mesure.
#[test]
fn perc_is_a_rare_ear_candy() {
    let (mut empty, mut hits) = (0, 0);
    for seed in 0..300 {
        let r = loop_of(7, seed, 50);
        let perc = starts(&r, TrackKey::Perc);
        assert!(perc.len() <= 4, "{seed} : {perc:?}");
        assert!(perc.iter().all(|t| t / STEP % 16 >= 10), "{seed} : {perc:?}");
        empty += usize::from(perc.is_empty());
        hits += perc.len();
    }
    assert!((90..=150).contains(&empty), "boucles sans perc : {empty} sur 300");
    // Moins d'un coup toutes les deux mesures en moyenne.
    assert!(hits < 300 * 4, "coups de perc : {hits}");
}

#[test]
fn trap_7_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "trap-7-1-140-50-0",
            "64b3803f7fc2c7b354752d47ec9bfb982c95403acfe6355a9ecd0d4a11288196",
        ),
        (
            "trap-7-118743-130-20-7",
            "3619ed382df40f703348f86ed2621967137bfdbf15ab3c0989c2399e927856b0",
        ),
        (
            "trap-7-99-160-90-11",
            "3c393a1154468d3559d2a2486edee0803fa80ccc4cc665772ab1ca5babe0375b",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
