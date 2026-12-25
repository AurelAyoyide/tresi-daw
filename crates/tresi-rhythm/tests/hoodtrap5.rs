//! Le hood trap 5 : le hood trap 4 et les variations de trois vidéos de recette (`docs/rythmes/HOOD-TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas, d'une mesure.
const STEP: u32 = 120;
const BAR: u32 = 16 * STEP;

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| {
        let code = format!("hoodtrap-5-{}-165-{energy}-{}", seed * 7_919 + 3, seed % 12);
        generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
    })
}

fn starts(r: &Rhythm, key: TrackKey) -> Vec<u32> {
    r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect()
}

#[test]
fn the_kick_plays_the_bounce_or_a_part_of_it() {
    let mut lighter = 0;
    for r in loops(50) {
        let kicks = starts(&r, TrackKey::Kick);
        let snare = starts(&r, TrackKey::Snare);
        // Hors la levée du pas 14 des mesures impaires, chaque coup de grosse caisse tombe avec la snare (sauf dans
        // un roulement, qui la remplace).
        for &t in &kicks {
            let pickup = (t / BAR).is_multiple_of(2) && t % BAR == 14 * STEP;
            let rolled = (t % (4 * BAR)) >= 4 * BAR - 4 * STEP;
            assert!(pickup || rolled || snare.contains(&t), "{} : {t}", r.seed);
        }
        // Allégée : la grosse caisse manque un coup de la snare au premier temps de la boucle (pas 6 ou 12).
        let first = |v: &[u32]| v.iter().filter(|&&t| t > 0 && t < BAR && t != 14 * STEP).count();
        lighter += usize::from(first(&kicks) < first(&snare));
    }
    // Choisi : quatre boucles sur dix ne jouent pas tout le rebond.
    assert!((90..=150).contains(&lighter), "grosses caisses allégées : {lighter}");
}

#[test]
fn the_variations_of_the_videos_show_up() {
    let (mut backbeat, mut open, mut hats) = (0, 0, 0);
    for r in loops(50) {
        let clap = starts(&r, TrackKey::Clap);
        backbeat += usize::from((0..8).all(|bar| clap.contains(&(bar * BAR + 8 * STEP))));
        open += usize::from(!starts(&r, TrackKey::OpenHat).is_empty());
        hats += usize::from(!starts(&r, TrackKey::Hat).is_empty());
        let fx = starts(&r, TrackKey::Perc);
        assert!(fx == [0] || fx == [0, 4 * STEP, 2 * BAR + 4 * STEP, 4 * BAR + 4 * STEP, 6 * BAR + 4 * STEP]);
    }
    // Choisis : le coup sur chaque 3 dans plus de quatre boucles sur dix (les vidéos, plus une boucle de JSewell),
    // la charleston ouverte dans une sur deux, les charlestons dans une sur deux.
    assert!((120..=200).contains(&backbeat), "coup sur chaque 3 : {backbeat}");
    assert!((120..=180).contains(&open), "charleston ouverte : {open}");
    assert!((120..=180).contains(&hats), "charlestons : {hats}");
}

#[test]
fn hood_trap_5_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "hoodtrap-5-1-165-50-0",
            "60d1cf8ce0a0aae5a05f5f3997dcc33524119f18277f114eb3eb4ee26016110f",
        ),
        (
            "hoodtrap-5-118743-150-20-7",
            "6f8ab6ce14f24ed80d1cbb8a7a5608ba87ac0b3d361f8ed8b7b8ff3b51342b1c",
        ),
        (
            "hoodtrap-5-99-180-90-11",
            "a31cab45fe26c3ba746cff0ea2ee8a45e33042c5807fbde799b485dc01580a27",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
