//! La super trap 2 : des charlestons qui changent de hauteur, des coups graves, peu d'ouvertes et une seconde snare
//! (`docs/rythmes/SUPER-TRAP.md`).

mod common;

use common::sha256;
use tresi_rhythm::critic::issues;
use tresi_rhythm::{Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas ; la note d'un coup sans hauteur (do 5).
const STEP: u32 = 120;
const C5: i32 = 60;

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| {
        let code = format!("supertrap-2-{}-144-{energy}-{}", seed * 7_919 + 3, seed % 12);
        generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
    })
}

fn hats(r: &Rhythm) -> Vec<(u32, i32)> {
    r.track(TrackKey::Hat)
        .unwrap_or_default()
        .iter()
        .map(|n| (n.start_tick, n.midi))
        .collect()
}

#[test]
fn hats_change_pitch_and_sometimes_go_low() {
    let (mut moved, mut low, mut plain) = (0, 0, 0);
    for r in loops(50) {
        let h = hats(&r);
        moved += usize::from(h.iter().any(|&(_, m)| m != h[0].1));
        low += usize::from(h.iter().any(|&(_, m)| m <= C5 - 7));
        // Des croches simples : toutes sur la grille des croches, au moins dans la première cellule.
        plain += usize::from(
            h.iter()
                .filter(|&&(t, _)| t < 32 * STEP)
                .all(|&(t, _)| t.is_multiple_of(2 * STEP)),
        );
    }
    assert!(moved >= 270, "boucles où la hauteur change : {moved}");
    assert!((100..=280).contains(&low), "boucles avec des coups graves : {low}");
    assert!((40..=120).contains(&plain), "boucles en croches simples : {plain}");
}

/// Aucune erreur connue du contrôleur, même à l'Énergie la plus haute : les roulements partent d'une croche, rien
/// ne tombe hors des temps, pas de coup fort isolé sur un contretemps.
#[test]
fn no_known_mistake_even_at_high_energy() {
    for r in loops(95) {
        assert_eq!(issues(&r), Vec::<String>::new(), "{}", r.seed);
    }
}

#[test]
fn open_hats_stay_rare() {
    for r in loops(50) {
        let opens = r.track(TrackKey::OpenHat).unwrap_or_default().len();
        // Une figure fixe de 0 à 2 ouvertes par cellule, la même cellule jouée quatre fois.
        assert!(opens <= 8, "{} : {opens} ouvertes", r.seed);
    }
}

#[test]
fn super_trap_2_codes_replay_their_loop() {
    for (code, expected) in [
        (
            "supertrap-2-1-144-50-0",
            "2a525ce1b76063970d99bc94339671c1d38dc541934ddd0fb5b5f93657ae2f60",
        ),
        (
            "supertrap-2-118743-130-20-7",
            "5073e08fa952e201810a4afea02514ce29acc6fbec1b9999aaeaa459af538d9f",
        ),
        (
            "supertrap-2-99-170-90-11",
            "22539e03c0f8eee81276971cf92ce85629519605eb6577efc103790df503e08a",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
