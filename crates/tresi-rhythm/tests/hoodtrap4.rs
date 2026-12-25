//! Le hood trap 4 : le rebond du hood trap 3, de rares roulements de snare et une piste d'effets
//! (`docs/rythmes/HOOD-TRAP.md`). Les fréquences des roulements et des impacts sont des choix.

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
fn an_impact_opens_the_loop_and_sometimes_its_middle() {
    let mut middle = 0;
    for r in loops(50) {
        let fx = starts(&r, TrackKey::Perc);
        assert_eq!(fx.first(), Some(&0), "{}", r.seed);
        assert!(fx == [0] || fx == [0, 4 * BAR], "{} : {fx:?}", r.seed);
        middle += usize::from(fx.len() == 2);
    }
    assert!((120..=180).contains(&middle), "impacts au milieu : {middle}");
}

#[test]
fn hood_trap_4_codes_keep_their_loop() {
    // Empreintes du MIDI complet, figées le 2026-12-26 : une boucle qui change demande un hood trap 5.
    for (code, expected) in [
        (
            "hoodtrap-4-1-165-50-0",
            "d727069d6bd750f2b9b06da935847f5bd428ee146f7f6b901375d3c6788afc38",
        ),
        (
            "hoodtrap-4-118743-150-20-7",
            "43523e4361f2f9feb4dcb7307a19c34ff5e0eb5ecd3c7f1bdbb12642c5c79233",
        ),
        (
            "hoodtrap-4-99-180-90-11",
            "951cb7612eae33a7551381e4c4d32f901729f936e5f2ded8f848512ff7f8ffd8",
        ),
    ] {
        let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
