//! La super trap 2 : des charlestons qui changent de hauteur, des coups graves, peu d'ouvertes et une seconde snare
//! (`docs/rythmes/SUPER-TRAP.md`).

mod common;

use common::sha256;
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

/// La snare et la 808 ne roulent que vers une croche : la note qui suit un coup hors de la grille tombe sur un pas pair.
#[test]
fn rolls_land_on_an_eighth() {
    for r in loops(80) {
        for key in [TrackKey::Snare, TrackKey::Bass808] {
            let t: Vec<u32> = r.track(key).unwrap_or_default().iter().map(|n| n.start_tick).collect();
            for (i, &tick) in t.iter().enumerate() {
                if !tick.is_multiple_of(STEP) {
                    let next = t[i + 1..].iter().find(|x| x.is_multiple_of(STEP));
                    assert!(
                        next.is_some_and(|x| x.is_multiple_of(2 * STEP)),
                        "{} {} : {tick}",
                        r.seed,
                        key.id()
                    );
                }
            }
        }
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
            "107c5974254e5fb72fedaf3a2a518c6ed98705171e24ab250cdc90d6d6d432eb",
        ),
        (
            "supertrap-2-118743-130-20-7",
            "709b5bc7f1567de35138af26b46371308a77bf9777ddeb9a148d469263e6a4b6",
        ),
        (
            "supertrap-2-99-170-90-11",
            "1c239dfd39b48f68ecebad7c70c43f53b14489e76cf12e195f93692c68908c77",
        ),
    ] {
        let r = generate(&parse_code(code).expect("code"));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
