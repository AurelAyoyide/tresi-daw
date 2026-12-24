//! Le hood trap 1 face à ses mesures : les 10 grooves complets à 171 BPM du kit `JayStacksBeats`
//! (`docs/rythmes/HOOD-TRAP.md`). Les chiffres du kit sont en commentaire de chaque borne.

mod common;

use common::sha256;
use tresi_rhythm::{Note, Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas, et d'une cellule de deux mesures.
const STEP: u32 = 120;
const CELL: u32 = 32 * STEP;
/// La force d'un accent de snare.
const ACCENT: u8 = 116;

fn rhythm(seed: u32, energy: u32, key: u32) -> Rhythm {
    let code = format!("hoodtrap-1-{seed}-171-{energy}-{key}");
    generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
}

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| rhythm(seed * 7_919 + 3, energy, seed % 12))
}

fn track(r: &Rhythm, key: TrackKey) -> &[Note] {
    r.track(key).unwrap_or_default()
}

/// Les notes de la première cellule.
fn first_cell(r: &Rhythm, key: TrackKey) -> Vec<Note> {
    track(r, key).iter().copied().filter(|n| n.start_tick < CELL).collect()
}

fn on_grid(n: &Note) -> bool {
    n.start_tick.is_multiple_of(STEP)
}

/// Moyennes par cellule à l'Énergie 50 : kicks, accents, fantômes, fermées sur la grille, ouvertes, accents sur un
/// kick (part), 808 sur un kick (part).
fn means() -> [f64; 7] {
    let mut sum = [0.0; 7];
    let mut n = 0.0;
    for r in loops(50) {
        let kicks: Vec<u32> = first_cell(&r, TrackKey::Kick).iter().map(|k| k.start_tick).collect();
        let snare = first_cell(&r, TrackKey::Snare);
        let accents: Vec<&Note> = snare.iter().filter(|s| s.velocity >= ACCENT && on_grid(s)).collect();
        let bass = first_cell(&r, TrackKey::Bass808);
        let roots: Vec<&Note> = bass.iter().filter(|b| b.glide_from.is_none()).collect();
        let ratio = |hits: usize, of: usize| {
            f64::from(u32::try_from(hits).unwrap_or(0)) / f64::from(u32::try_from(of.max(1)).unwrap_or(1))
        };
        let count = |v: usize| ratio(v, 1);
        let row = [
            count(kicks.len()),
            count(accents.len()),
            count(snare.iter().filter(|s| s.velocity < ACCENT && on_grid(s)).count()),
            count(first_cell(&r, TrackKey::Hat).iter().filter(|h| on_grid(h)).count()),
            count(first_cell(&r, TrackKey::OpenHat).len()),
            ratio(
                accents.iter().filter(|a| kicks.contains(&a.start_tick)).count(),
                accents.len(),
            ),
            ratio(
                roots.iter().filter(|b| kicks.contains(&b.start_tick)).count(),
                roots.len(),
            ),
        ];
        sum.iter_mut().zip(row).for_each(|(s, v)| *s += v);
        n += 1.0;
    }
    sum.map(|s| s / n)
}

#[test]
fn densities_follow_the_kit() {
    let [kicks, accents, ghosts, hats, opens, accent_on_kick, bass_on_kick] = means();
    // Kit : 5,9 kicks, 6,1 accents, 4,2 fantômes, 17,6 fermées sur la grille, 3,5 ouvertes par cellule.
    assert!((5.0..=7.0).contains(&kicks), "kicks : {kicks}");
    assert!((5.0..=7.0).contains(&accents), "accents : {accents}");
    assert!((3.0..=5.5).contains(&ghosts), "fantômes : {ghosts}");
    assert!((14.0..=21.0).contains(&hats), "fermées : {hats}");
    assert!((2.5..=4.5).contains(&opens), "ouvertes : {opens}");
    // Kit : 61 % des accents sur un kick ; la 808 part avec le kick (une cellule sur dix une double croche après).
    assert!(
        (0.5..=0.75).contains(&accent_on_kick),
        "accents sur un kick : {accent_on_kick}"
    );
    assert!(
        (0.85..=0.95).contains(&bass_on_kick),
        "808 sur un kick : {bass_on_kick}"
    );
}

#[test]
fn the_cell_repeats_and_only_the_last_snare_may_change() {
    for r in loops(80).take(60) {
        for key in [
            TrackKey::Kick,
            TrackKey::Hat,
            TrackKey::OpenHat,
            TrackKey::Bass808,
            TrackKey::Snare,
        ] {
            let cells: Vec<Vec<(u32, u32, i32, u8)>> = (0..4)
                .map(|c| {
                    track(&r, key)
                        .iter()
                        .filter(|n| n.start_tick / CELL == c)
                        // Un coup dure jusqu'au suivant : seule la 808 a une durée propre à la cellule.
                        .map(|n| {
                            let held = if key == TrackKey::Bass808 { n.duration_ticks } else { 0 };
                            (n.start_tick % CELL, held, n.midi, n.velocity)
                        })
                        .collect()
                })
                .collect();
            let repeated = if key == TrackKey::Snare { 3 } else { 4 };
            assert!(cells[..repeated].iter().all(|c| *c == cells[0]), "{} {key:?}", r.seed);
        }
    }
}

#[test]
fn every_cell_accents_its_one_and_its_step_28() {
    for r in loops(20).take(100) {
        for c in 0..4 {
            for step in [0, 28] {
                let at = c * CELL + step * STEP;
                let hit = track(&r, TrackKey::Snare)
                    .iter()
                    .any(|n| n.start_tick == at && n.velocity >= ACCENT);
                assert!(hit, "{} : pas d'accent au pas {step} de la cellule {c}", r.seed);
            }
        }
    }
}

#[test]
fn the_808_stays_on_its_root_and_glides_down() {
    let mut glides = 0;
    for r in loops(50) {
        let key = i32::try_from(r.key).unwrap_or_default();
        let root = 60 + if key <= 5 { key } else { key - 12 };
        for n in track(&r, TrackKey::Bass808) {
            match n.glide_from {
                None => assert_eq!(n.midi, root, "{} : {n:?}", r.seed),
                Some(from) => {
                    glides += 1;
                    assert_eq!(from, root, "{n:?}");
                    assert!([root - 12, root - 2].contains(&n.midi), "{n:?}");
                }
            }
        }
    }
    // Kit : trois cellules sur dix glissent ; la cellule se joue quatre fois.
    assert!((200..=500).contains(&glides), "glissés : {glides}");
}

#[test]
fn hood_trap_1_codes_keep_their_loop() {
    // Empreintes du MIDI complet, figées le 2026-12-24 : une boucle qui change demande un hood trap 2.
    for (code, expected) in [
        (
            "hoodtrap-1-1-171-50-0",
            "b07fd860d1183bc8bc29fb4aca6c3086c9bb9c3a98920c873d5eb7f8b4a2ca4b",
        ),
        (
            "hoodtrap-1-118743-150-20-7",
            "73cb18b660ab889aa3dcd8c3adfd4201c3eab4dd24679b54c91a22effa7f6907",
        ),
        (
            "hoodtrap-1-99-180-90-11",
            "de7068ec41d6b218f2426540c7f375f471cb810d809339ab6251d3a7b57c2eda",
        ),
    ] {
        let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
