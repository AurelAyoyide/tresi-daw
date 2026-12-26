//! La drill 4 : les roulements de snare partent d'une croche, sans coup doux dans leur passage ; deux roulements de
//! charleston qui se suivent sont courts et séparés (`docs/rythmes/DRILL.md`).

mod common;

use common::sha256;
use tresi_rhythm::critic::issues;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

fn loop_of(version: u32, seed: u64, energy: u32) -> Rhythm {
    let c = format!("drill-{version}-{}-140-{energy}-{}", seed * 7_919 + 3, seed % 12);
    generate(&parse_code(&c).unwrap_or_else(|e| panic!("{c} : {e}")))
}

fn snare_issues(r: &Rhythm) -> Vec<String> {
    issues(r).into_iter().filter(|i| i.starts_with("snare")).collect()
}

/// La drill 3 avait des roulements de snare partis d'un contretemps ; la drill 4 aucun, ni de roulement de charleston
/// de plus d'une noire.
#[test]
fn snare_rolls_start_on_an_eighth() {
    let mut before = 0;
    for energy in [15, 50, 85] {
        for seed in 0..300 {
            before += usize::from(!snare_issues(&loop_of(3, seed, energy)).is_empty());
            let r = loop_of(4, seed, energy);
            assert_eq!(snare_issues(&r), Vec::<String>::new(), "{seed} {energy}");
            assert!(
                !issues(&r).iter().any(|i| i.contains("plus d'une noire")),
                "{seed} {energy}"
            );
        }
    }
    assert!(
        before > 50,
        "la drill 3 devrait encore avoir le défaut (codes figés) : {before}"
    );
}

/// Dans un roulement de snare, les forces montent sans trou : plus de coup doux à sa place.
#[test]
fn snare_rolls_rise_without_a_dip() {
    for seed in 0..300 {
        let r = loop_of(4, seed, 85);
        let snare = r.track(TrackKey::Snare).unwrap_or_default();
        for w in snare.windows(2) {
            let close = w[1].start_tick - w[0].start_tick < 120;
            assert!(
                !close || w[1].velocity >= w[0].velocity,
                "{seed} : {} {}",
                w[0].start_tick,
                w[1].start_tick
            );
        }
    }
}

/// Une suite de coups de charleston serrés (moins d'une double croche d'écart) ne dure jamais plus d'une noire, et
/// deux roulements qui se suivent laissent au moins une double croche entre eux.
#[test]
fn hat_rolls_stay_short() {
    for energy in [15, 50, 85] {
        for seed in 0..300 {
            let r = loop_of(4, seed, energy);
            let hats: Vec<u32> = r
                .track(TrackKey::Hat)
                .unwrap_or_default()
                .iter()
                .map(|n| n.start_tick)
                .collect();
            let mut from = hats[0];
            for w in hats.windows(2) {
                if w[1] - w[0] >= 120 {
                    from = w[1];
                }
                assert!(w[1] - from <= 4 * 120, "{seed} {energy} : {from}");
            }
        }
    }
}

#[test]
fn drill_4_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "drill-4-1-140-50-0",
            "970dd961e2c9de6f05e72c913dd9754e83bf301f43c2456429d3823a8843da76",
        ),
        (
            "drill-4-118743-130-20-7",
            "5fc04fe944f2c832a94a9eca473c916799604786ce7c944b7728b0adc7f1e273",
        ),
        (
            "drill-4-99-150-90-11",
            "59548a02804b50cc56508803d2f160a5dbaf3dedccab61df29c3b4c38e16ee1f",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
