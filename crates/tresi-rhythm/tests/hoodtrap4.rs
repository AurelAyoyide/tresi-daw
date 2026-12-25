//! Le hood trap 4 : le rebond du hood trap 3, une couche douce et des charlestons mesurées, de rares roulements de
//! snare et un impact sur le 1 (`docs/rythmes/HOOD-TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas, d'une mesure.
const STEP: u32 = 120;
const BAR: u32 = 16 * STEP;

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| {
        let code = format!("hoodtrap-4-{}-165-{energy}-{}", seed * 7_919 + 3, seed % 12);
        generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
    })
}

fn starts(r: &Rhythm, key: TrackKey) -> Vec<u32> {
    r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect()
}

/// Vrai si le tick tombe dans les quatre derniers pas de la 4e ou de la 8e mesure, où un roulement peut jouer.
fn in_roll_zone(tick: u32) -> bool {
    [4, 8]
        .iter()
        .any(|&bar| (bar * BAR - 4 * STEP..bar * BAR).contains(&tick))
}

#[test]
fn the_snare_follows_the_kick_outside_its_rare_rolls() {
    let mut rolled = 0;
    for r in loops(50) {
        let kicks = starts(&r, TrackKey::Kick);
        let snare = starts(&r, TrackKey::Snare);
        let outside = |v: &[u32]| v.iter().copied().filter(|&t| !in_roll_zone(t)).collect::<Vec<_>>();
        assert_eq!(outside(&snare), outside(&kicks), "{}", r.seed);
        // Un roulement joue en triples croches, hors de la grille des doubles croches.
        let roll = snare.iter().any(|&t| !t.is_multiple_of(STEP));
        assert!(snare.iter().all(|t| t.is_multiple_of(STEP / 2)), "{}", r.seed);
        rolled += usize::from(roll);
    }
    // Choisi : la 8e mesure dans une boucle sur quatre, la 4e dans une sur dix, soit environ une sur trois.
    assert!((60..=130).contains(&rolled), "boucles avec un roulement : {rolled}");
}

#[test]
fn an_impact_opens_the_loop() {
    for r in loops(50).take(100) {
        assert_eq!(starts(&r, TrackKey::Perc), [0], "{}", r.seed);
    }
}

#[test]
fn the_soft_layer_follows_the_six_loops() {
    let (mut none, mut hats) = (0, 0);
    for r in loops(50) {
        let soft = starts(&r, TrackKey::Clap);
        // Les pas permis : le 3 de chaque mesure, les pas 6 et 12 des mesures paires.
        for t in &soft {
            let (bar, step) = (t / BAR, t % BAR / STEP);
            assert!(
                step == 8 || (bar % 2 == 1 && [6, 12].contains(&step)),
                "{} : {t}",
                r.seed
            );
        }
        none += usize::from(soft.is_empty());
        hats += usize::from(!starts(&r, TrackKey::Hat).is_empty());
    }
    // Kit : 3 boucles sur 6 sans couche douce (un peu plus ici : le modèle « certaines mesures » peut n'en tirer
    // aucune) ; les charlestons dans une boucle sur trois (choisi).
    assert!((130..=190).contains(&none), "sans couche douce : {none}");
    assert!((70..=130).contains(&hats), "avec charlestons : {hats}");
}

#[test]
fn hood_trap_4_codes_keep_their_loop() {
    // Empreintes du MIDI complet, figées le 2026-12-26 : une boucle qui change demande un hood trap 5.
    for (code, expected) in [
        (
            "hoodtrap-4-1-165-50-0",
            "8b83b446b7f5d2e3c49042102181fef18d3a6070c3cf3ca0451fb4a33b10be62",
        ),
        (
            "hoodtrap-4-118743-150-20-7",
            "fd532fac868ad8ad90131bc80bafe968aeac24b16b18c681e6c030be8c00966b",
        ),
        (
            "hoodtrap-4-99-180-90-11",
            "1489df0936fc12a1407f6ecda1cf2c105c5d21fcc8e67eb5fe09b84d27f6035c",
        ),
    ] {
        let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
