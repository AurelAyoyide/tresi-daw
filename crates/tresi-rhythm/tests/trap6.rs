//! La trap 6 : la trap 5, sans deux coups de snare au même instant (`docs/rythmes/TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::{TrackKey, generate, parse_code, rhythm_midi};

fn same_tick_snares(version: u32) -> usize {
    (0..1000u64)
        .map(|seed| {
            let energy = [15, 50, 85][usize::try_from(seed % 3).unwrap_or_default()];
            let code = format!("trap-{version}-{}-140-{energy}-{}", seed * 7_919 + 11, seed % 12);
            let r = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
            let snare = r.track(TrackKey::Snare).unwrap_or_default();
            usize::from(snare.windows(2).any(|w| w[0].start_tick == w[1].start_tick))
        })
        .sum()
}

/// La trap 5 jouait deux snares au même tick dans environ une boucle sur quinze ; la trap 6 jamais, et le reste de
/// la boucle ne change pas.
#[test]
fn no_two_snares_on_the_same_tick() {
    assert!(
        same_tick_snares(5) > 30,
        "la trap 5 devrait encore avoir le défaut (codes figés)"
    );
    assert_eq!(same_tick_snares(6), 0);
    for seed in 0..300u64 {
        let code = |v: u32| format!("trap-{v}-{}-140-50-{}", seed * 7_919 + 3, seed % 12);
        let (five, six) = (
            generate(&parse_code(&code(5)).expect("5")),
            generate(&parse_code(&code(6)).expect("6")),
        );
        for key in [
            TrackKey::Kick,
            TrackKey::Clap,
            TrackKey::Hat,
            TrackKey::OpenHat,
            TrackKey::Perc,
            TrackKey::Bass808,
        ] {
            assert_eq!(five.track(key), six.track(key), "{} {key:?}", code(6));
        }
    }
}

#[test]
fn trap_6_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "trap-6-1-140-50-0",
            "00050736d140ca376d044b41c50956ee2e9a7ddd5e59df08c832384007549b3a",
        ),
        (
            "trap-6-118743-130-20-7",
            "d9f76fa0c2690fc53132a87aae83fec7ae220c9d7ddacb1ec8fbbb4d6e409f67",
        ),
        (
            "trap-6-99-160-90-11",
            "c34012118b872e702a6e1d81dd7018ff73613a86cb2311813566bdba61d589b8",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
