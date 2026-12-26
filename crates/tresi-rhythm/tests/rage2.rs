//! La rage 2 : la charleston ouverte à une seule place pour toute la boucle (`docs/rythmes/RAGE.md`).

mod common;

use common::sha256;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

const STEP: u32 = 120;

fn loop_of(version: u32, seed: u64, energy: u32) -> Rhythm {
    let c = format!("rage-{version}-{}-145-{energy}-{}", seed * 7_919 + 3, seed % 12);
    generate(&parse_code(&c).unwrap_or_else(|e| panic!("{c} : {e}")))
}

fn starts(r: &Rhythm, key: TrackKey) -> Vec<u32> {
    r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect()
}

/// Une place par boucle (le 1, le 2 ou le contretemps du 2), jamais sur le clap, une à quatre ouvertes, et jamais
/// de charleston fermée sous une ouverte.
#[test]
fn open_hats_keep_one_place() {
    let mut once = 0;
    for energy in [15, 50, 85] {
        for seed in 0..300 {
            let r = loop_of(2, seed, energy);
            let opens = starts(&r, TrackKey::OpenHat);
            let mut places: Vec<u32> = opens.iter().map(|t| t / STEP % 16).collect();
            places.dedup();
            assert_eq!(places.len(), 1, "{seed} {energy} : {opens:?}");
            assert!([0, 4, 6].contains(&places[0]), "{seed} {energy} : {opens:?}");
            assert!((1..=4).contains(&opens.len()), "{seed} {energy} : {opens:?}");
            let hats = starts(&r, TrackKey::Hat);
            assert!(
                opens.iter().all(|o| !hats.iter().any(|h| (*o..o + STEP).contains(h))),
                "{seed} {energy}"
            );
            once += usize::from(opens.len() == 1);
        }
    }
    assert!((250..=480).contains(&once), "une seule ouverte : {once} sur 900");
}

/// Le kick, le clap, la snare, la perc et la 808 sont ceux de la rage 1.
#[test]
fn only_the_hats_change() {
    for seed in 0..300 {
        let (one, two) = (loop_of(1, seed, 50), loop_of(2, seed, 50));
        for key in [
            TrackKey::Kick,
            TrackKey::Clap,
            TrackKey::Snare,
            TrackKey::Perc,
            TrackKey::Bass808,
        ] {
            assert_eq!(one.track(key), two.track(key), "{seed} {key:?}");
        }
    }
}

#[test]
fn rage_2_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "rage-2-1-145-50-0",
            "f0fd26c84a0ca4fb9b57bf6368386438a150edebe504238a407b997fbc0f8ce3",
        ),
        (
            "rage-2-118743-130-20-7",
            "6a24fdeb4eeca54db850127dd32546ee81a31b5dfcf3828e8459ce33acb1738e",
        ),
        (
            "rage-2-99-170-90-11",
            "90b4284902b88cfd40a1f085ba77d755230815034eca61620ca4b632ccf85528",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
