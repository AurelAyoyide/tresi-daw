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
/// est celle de la trap 6, ou absente dans 4 boucles sur 10.
#[test]
fn only_the_hats_change() {
    for seed in 0..300 {
        let (six, seven) = (loop_of(6, seed, 50), loop_of(7, seed, 50));
        for key in [TrackKey::Kick, TrackKey::Clap, TrackKey::Snare, TrackKey::Bass808] {
            assert_eq!(six.track(key), seven.track(key), "{seed} {key:?}");
        }
    }
}

#[test]
fn perc_is_absent_from_four_loops_in_ten() {
    let mut empty = 0;
    for seed in 0..300 {
        let (six, seven) = (loop_of(6, seed, 50), loop_of(7, seed, 50));
        let perc = seven.track(TrackKey::Perc).unwrap_or_default();
        assert!(perc.is_empty() || six.track(TrackKey::Perc) == Some(perc), "{seed}");
        empty += usize::from(perc.is_empty());
    }
    assert!((90..=150).contains(&empty), "boucles sans perc : {empty} sur 300");
}

#[test]
fn trap_7_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "trap-7-1-140-50-0",
            "2c2e0e4499fa8d287dce4415f577fde895df7fadf8a494e16baaf465fa045365",
        ),
        (
            "trap-7-118743-130-20-7",
            "77d6a61444319054b86240622a95018b7f7e5e4eabd48fcd0d6912d299b577b5",
        ),
        (
            "trap-7-99-160-90-11",
            "11dd75656f8829c40e727525306ab371f86ab9417b7a3343b8ff73867d6c6351",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
