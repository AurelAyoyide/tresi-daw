//! La super trap 3 : deux ou trois roulements de charleston par boucle, répartis (`docs/rythmes/SUPER-TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::critic::issues;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

const STEP: u32 = 120;

fn code(version: u32, seed: u64, energy: u32) -> String {
    format!("supertrap-{version}-{}-144-{energy}-{}", seed * 7_919 + 3, seed % 12)
}

fn loop_of(version: u32, seed: u64, energy: u32) -> Rhythm {
    let c = code(version, seed, energy);
    generate(&parse_code(&c).unwrap_or_else(|e| panic!("{c} : {e}")))
}

/// Les mesures (0 à 7) où la charleston roule.
fn rolled_bars(r: &Rhythm) -> Vec<u32> {
    let mut bars: Vec<u32> = r
        .track(TrackKey::Hat)
        .unwrap_or_default()
        .iter()
        .filter(|n| !n.start_tick.is_multiple_of(STEP))
        .map(|n| n.start_tick / (16 * STEP))
        .collect();
    bars.dedup();
    bars
}

/// Deux ou trois roulements, jamais deux dans la même cellule de deux mesures, et aucune erreur du contrôleur.
#[test]
fn two_or_three_rolls_spread_over_the_loop() {
    let mut three = 0;
    for energy in [15, 50, 85] {
        for seed in 0..300 {
            let r = loop_of(3, seed, energy);
            let bars = rolled_bars(&r);
            assert!((2..=3).contains(&bars.len()), "{} : {bars:?}", code(3, seed, energy));
            let mut cells: Vec<u32> = bars.iter().map(|b| b / 2).collect();
            cells.dedup();
            assert_eq!(cells.len(), bars.len(), "{} : {bars:?}", code(3, seed, energy));
            assert_eq!(issues(&r), Vec::<String>::new(), "{}", code(3, seed, energy));
            three += usize::from(bars.len() == 3);
        }
    }
    assert!((250..=650).contains(&three), "trois roulements : {three} sur 900");
}

/// Seule la charleston change : les autres pistes sont celles de la super trap 2.
#[test]
fn only_the_hats_change() {
    for seed in 0..300 {
        let (two, three) = (loop_of(2, seed, 50), loop_of(3, seed, 50));
        for (key, notes) in &two.tracks {
            if *key != TrackKey::Hat {
                assert_eq!(
                    three.track(*key),
                    Some(notes.as_slice()),
                    "{} {key:?}",
                    code(3, seed, 50)
                );
            }
        }
    }
}

#[test]
fn super_trap_3_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "supertrap-3-1-144-50-0",
            "f0281dd13c0f8aa7bca181491c69974537a5b775e16d34b1bee1b25efc1f1630",
        ),
        (
            "supertrap-3-118743-130-20-7",
            "cae947fddaf71411f5c7f013e4112484bf857fa0c835e0f0d9b024b38e0b1014",
        ),
        (
            "supertrap-3-99-170-90-11",
            "fc64fcbcff4f881b82e3e4b6ee71121bf31d4a40a1b8b2a932ea9e6556efb657",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
