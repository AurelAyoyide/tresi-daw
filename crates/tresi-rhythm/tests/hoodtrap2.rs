//! Le hood trap 2 face à ses mesures : les 15 MIDI de 8 mesures du dossier HOODTRAP de `JSewell` Beats
//! (`docs/mesures/KITS-2026-12-26.md`). Les chiffres du kit sont en commentaire de chaque borne.

mod common;

use common::sha256;
use tresi_rhythm::{Note, Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas, d'une mesure.
const STEP: u32 = 120;
const BAR: u32 = 16 * STEP;

fn rhythm(seed: u32, energy: u32, key: u32) -> Rhythm {
    let code = format!("hoodtrap-2-{seed}-166-{energy}-{key}");
    generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
}

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| rhythm(seed * 7_919 + 3, energy, seed % 12))
}

fn track(r: &Rhythm, key: TrackKey) -> &[Note] {
    r.track(key).unwrap_or_default()
}

/// Les pas joués par une piste dans une mesure.
fn steps(r: &Rhythm, key: TrackKey, bar: u32) -> Vec<u32> {
    track(r, key)
        .iter()
        .filter(|n| n.start_tick / BAR == bar)
        .map(|n| n.start_tick % BAR / STEP)
        .collect()
}

#[test]
fn every_odd_bar_plays_the_bounce() {
    // Kit : 60 mesures impaires sur 60 jouent les pas 0, 6 et 12.
    for energy in [0, 50, 100] {
        for r in loops(energy).take(100) {
            for bar in (0..8).step_by(2) {
                let s = steps(&r, TrackKey::Kick, bar);
                assert!(
                    [0, 6, 12].iter().all(|x| s.contains(x)),
                    "{} mesure {bar} : {s:?}",
                    r.seed
                );
            }
        }
    }
}

#[test]
fn the_whole_bounce_is_common_and_even_bars_vary() {
    let (mut full, mut same, mut n) = (0, 0, 0);
    for r in loops(50) {
        let even: Vec<Vec<u32>> = (1..8).step_by(2).map(|b| steps(&r, TrackKey::Kick, b)).collect();
        full += even.iter().filter(|s| s.contains(&4) && s.contains(&10)).count();
        same += usize::from(even.iter().all(|s| *s == even[0]));
        n += 1;
    }
    // Kit : 57 % des cellules de 808 jouent le rebond entier (100 % des percussions) ; 4 fichiers sur 15 rejouent la
    // même mesure paire quatre fois.
    let full = f64::from(u32::try_from(full).unwrap_or(0)) / f64::from(4 * n);
    let same = f64::from(u32::try_from(same).unwrap_or(0)) / f64::from(n);
    assert!((0.45..=0.8).contains(&full), "rebond entier : {full}");
    assert!((0.15..=0.4).contains(&same), "mesures paires toutes pareilles : {same}");
}

#[test]
fn the_808_starts_with_the_kick_on_its_root_or_octave() {
    for r in loops(50).take(100) {
        let key = i32::try_from(r.key).unwrap_or_default();
        let root = 60 + if key <= 5 { key } else { key - 12 };
        let kicks: Vec<u32> = track(&r, TrackKey::Kick).iter().map(|k| k.start_tick).collect();
        for n in track(&r, TrackKey::Bass808).iter().filter(|n| n.glide_from.is_none()) {
            assert!(kicks.contains(&n.start_tick), "{} : {n:?}", r.seed);
            assert!([root, root + 12].contains(&n.midi), "{} : {n:?}", r.seed);
        }
    }
}

#[test]
fn the_clap_hits_beat_three_in_some_loops() {
    let mut with = 0;
    for r in loops(50) {
        let claps: Vec<u32> = track(&r, TrackKey::Clap).iter().map(|c| c.start_tick).collect();
        if !claps.is_empty() {
            with += 1;
            assert_eq!(
                claps,
                (0..8).map(|b| b * BAR + 8 * STEP).collect::<Vec<_>>(),
                "{}",
                r.seed
            );
        }
    }
    // Choisi : quatre boucles sur dix (les claps du kit de JayStacks sur le 3, ses grooves complets sans clap).
    assert!((90..=150).contains(&with), "boucles avec clap : {with}");
}

#[test]
fn hood_trap_2_codes_keep_their_loop() {
    // Empreintes du MIDI complet, figées le 2026-12-26 : une boucle qui change demande un hood trap 3.
    for (code, expected) in [
        (
            "hoodtrap-2-1-166-50-0",
            "b2a3b2f45f934f6300ebf90e015bc1f44aca81e8e1b6b3284d036e5463a3d44e",
        ),
        (
            "hoodtrap-2-118743-150-20-7",
            "35b636a883ef9e6a558f120c90cfb0bf31c009a15bd55e27163506d1c14893d3",
        ),
        (
            "hoodtrap-2-99-180-90-11",
            "cba0040e79260857dcc1f8882ae7394705661227b1d57d7dd499cec673192f2b",
        ),
    ] {
        let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
