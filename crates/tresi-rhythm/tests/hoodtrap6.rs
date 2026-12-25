//! Le hood trap 6 : le hood trap 5 retouché d'après l'écoute (`docs/rythmes/HOOD-TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas, d'une mesure.
const STEP: u32 = 120;
const BAR: u32 = 16 * STEP;

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| {
        let code = format!("hoodtrap-6-{}-165-{energy}-{}", seed * 7_919 + 3, seed % 12);
        generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
    })
}

fn starts(r: &Rhythm, key: TrackKey) -> Vec<u32> {
    r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect()
}

/// Les coups d'une piste dans une page de deux mesures, ramenés au début de la page.
fn page(v: &[u32], p: u32) -> Vec<u32> {
    v.iter()
        .filter(|&&t| t / (2 * BAR) == p)
        .map(|&t| t % (2 * BAR))
        .collect()
}

#[test]
fn every_loop_has_some_clap_and_few_have_too_much() {
    let mut loud = 0;
    for r in loops(50) {
        let clap = starts(&r, TrackKey::Clap);
        assert!(!clap.is_empty(), "{} : pas de clap", r.seed);
        loud += usize::from((0..8).all(|bar| clap.contains(&(bar * BAR + 8 * STEP))));
    }
    // Choisi : le coup sur chaque 3 dans trois boucles sur dix (plus le modèle doux de JSewell).
    assert!((90..=170).contains(&loud), "coup sur chaque 3 : {loud}");
}

#[test]
fn the_pages_of_a_loop_differ_more_often() {
    let mut differ = 0;
    for r in loops(50) {
        let snare = starts(&r, TrackKey::Snare);
        let kick = starts(&r, TrackKey::Kick);
        differ += usize::from(page(&snare, 0) != page(&snare, 1) || page(&kick, 0) != page(&kick, 2));
    }
    assert!(differ >= 200, "boucles dont les pages diffèrent : {differ}");
}

#[test]
fn hats_never_roll_and_open_hats_stay_rare() {
    let mut open = 0;
    for r in loops(50) {
        assert!(
            starts(&r, TrackKey::Hat).iter().all(|t| t.is_multiple_of(STEP)),
            "{}",
            r.seed
        );
        open += usize::from(!starts(&r, TrackKey::OpenHat).is_empty());
    }
    assert!((60..=120).contains(&open), "charleston ouverte : {open}");
}

#[test]
fn hood_trap_6_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "hoodtrap-6-1-165-50-0",
            "f3ec276985e24d8ebffc16098370dff6b2fce4126d56017edfe7dd4e659b2db8",
        ),
        (
            "hoodtrap-6-118743-150-20-7",
            "b3defd64960e8453935b5efd811373ec91e9f4498f9003290377872a275cbb1f",
        ),
        (
            "hoodtrap-6-99-180-90-11",
            "6f2f42965ad59ab151b928135405f0be4f71a6c8fac93a148db5262478ecc905",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
