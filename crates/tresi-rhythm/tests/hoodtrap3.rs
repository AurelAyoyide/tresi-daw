//! Le hood trap 3 face à ses mesures : les 6 boucles audio « Hoodtrapper Drum Loop » de `JSewell` Beats
//! (`docs/rythmes/HOOD-TRAP.md`). Les chiffres du kit sont en commentaire de chaque borne.

mod common;

use common::sha256;
use tresi_rhythm::{Note, Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas, d'une mesure.
const STEP: u32 = 120;
const BAR: u32 = 16 * STEP;

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| {
        let code = format!("hoodtrap-3-{}-165-{energy}-{}", seed * 7_919 + 3, seed % 12);
        generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
    })
}

fn starts(r: &Rhythm, key: TrackKey) -> Vec<u32> {
    r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect()
}

#[test]
fn the_whole_kit_hits_together_on_the_bounce() {
    // Kit : les graves, les médiums et les aigus frappent aux mêmes pas, sans charleston entre les coups.
    for energy in [0, 50, 100] {
        for r in loops(energy).take(100) {
            let kicks = starts(&r, TrackKey::Kick);
            assert_eq!(starts(&r, TrackKey::Snare), kicks, "{}", r.seed);
            for bar in (0..8).step_by(2) {
                for step in [0, 6, 12] {
                    assert!(
                        kicks.contains(&(bar * BAR + step * STEP)),
                        "{} mesure {bar} pas {step}",
                        r.seed
                    );
                }
            }
        }
    }
}

#[test]
fn a_cell_plays_about_five_hits() {
    let (mut hits, mut cells) = (0, 0);
    for r in loops(50) {
        hits += starts(&r, TrackKey::Kick).len();
        cells += 4;
    }
    // Kit : de 5 à 7 coups par paire de mesures dans les 6 boucles.
    let mean = f64::from(u32::try_from(hits).unwrap_or(0)) / f64::from(cells);
    assert!((4.5..=7.0).contains(&mean), "coups par cellule : {mean}");
}

#[test]
fn the_soft_three_is_soft_and_rare() {
    let mut with = 0;
    for r in loops(50) {
        let claps: Vec<&Note> = r.track(TrackKey::Clap).unwrap_or_default().iter().collect();
        if !claps.is_empty() {
            with += 1;
            let at: Vec<u32> = claps.iter().map(|c| c.start_tick).collect();
            assert_eq!(at, [0, 2, 4, 6].map(|b| b * BAR + 8 * STEP), "{}", r.seed);
            assert!(claps.iter().all(|c| c.velocity <= 72), "{}", r.seed);
        }
    }
    // Kit : 2 boucles sur 6.
    assert!((70..=130).contains(&with), "boucles avec le coup doux : {with}");
}

#[test]
fn hood_trap_3_codes_keep_their_loop() {
    // Empreintes du MIDI complet, figées le 2026-12-26 : une boucle qui change demande un hood trap 4.
    for (code, expected) in [
        (
            "hoodtrap-3-1-165-50-0",
            "4c7c2d5d4f37b222ac00cc068bd493d2e09cf7e0aed9f641868ac8cf7b01403b",
        ),
        (
            "hoodtrap-3-118743-150-20-7",
            "fcd4e80c67629b398ec6753f5b8d82c46d8bb376c15c61ba92abf2e8861b297a",
        ),
        (
            "hoodtrap-3-99-180-90-11",
            "c856be6610647bb24b974dbda738cf7d27a4e9caedbad2499b7a055dbaa52843",
        ),
    ] {
        let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
