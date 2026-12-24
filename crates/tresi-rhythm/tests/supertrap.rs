//! La super trap 1 face à ses mesures : le kit DEMON DRUMS de `YUNGVLONESMOK` (`docs/rythmes/SUPER-TRAP.md`). Les
//! chiffres du kit sont en commentaire de chaque borne.

mod common;

use common::sha256;
use tresi_rhythm::{Note, Rhythm, TrackKey, generate, parse_code, rhythm_midi};

/// Ticks d'un pas, et d'une cellule de deux mesures.
const STEP: u32 = 120;
const CELL: u32 = 32 * STEP;

fn rhythm(seed: u32, energy: u32, key: u32) -> Rhythm {
    let code = format!("supertrap-1-{seed}-144-{energy}-{key}");
    generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
}

fn loops(energy: u32) -> impl Iterator<Item = Rhythm> {
    (0..300).map(move |seed| rhythm(seed * 7_919 + 3, energy, seed % 12))
}

fn track(r: &Rhythm, key: TrackKey) -> &[Note] {
    r.track(key).unwrap_or_default()
}

fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// La hauteur de la fondamentale d'un code de tonalité `key` (do 4 à fa 4, puis fa dièse 3 à si 3).
fn root(key: u32) -> i32 {
    let k = i32::try_from(key).unwrap_or_default();
    60 + if k <= 5 { k } else { k - 12 }
}

#[test]
fn the_808_follows_the_kit() {
    let (mut bass, mut roots) = (0.0, 0.0);
    let mut lengths = Vec::new();
    for (i, r) in loops(50).enumerate() {
        let b = track(&r, TrackKey::Bass808);
        bass += real(b.len()) / 4.0;
        let home = root(u32::try_from(i).unwrap_or_default() % 12);
        roots += real(b.iter().filter(|n| n.midi == home).count()) / real(b.len());
        lengths.extend(b.iter().map(|n| n.duration_ticks));
    }
    lengths.sort_unstable();
    let median = f64::from(lengths[lengths.len() / 2]) / f64::from(STEP);
    // Kit : 6,25 notes de 808 par cellule (quartiles 5 et 7,75), la fondamentale sur 55 %, durée médiane 2 pas.
    assert!(
        (5.5..=7.5).contains(&(bass / 300.0)),
        "808 par cellule : {}",
        bass / 300.0
    );
    assert!(
        (0.5..=0.7).contains(&(roots / 300.0)),
        "fondamentale : {}",
        roots / 300.0
    );
    assert!((1.5..=2.5).contains(&median), "durée médiane de la 808 : {median}");
}

#[test]
fn hats_and_snare_follow_the_kit() {
    let (mut hats, mut rolls, mut gaps, mut snares) = (0.0, 0.0, 0.0, 0.0);
    for r in loops(50) {
        let h = track(&r, TrackKey::Hat);
        hats += real(h.len()) / 8.0;
        let steps: Vec<u32> = h.windows(2).map(|w| w[1].start_tick - w[0].start_tick).collect();
        rolls += real(steps.iter().filter(|&&g| g < STEP).count());
        gaps += real(steps.len());
        snares += real(track(&r, TrackKey::Snare).len()) / 8.0;
    }
    // Kit : 14 charlestons par mesure (quartiles 9 et 19), 43 % des écarts en roulement.
    assert!(
        (12.0..=19.0).contains(&(hats / 300.0)),
        "charlestons par mesure : {}",
        hats / 300.0
    );
    assert!((0.38..=0.6).contains(&(rolls / gaps)), "roulements : {}", rolls / gaps);
    // Kit : 3,2 coups de snare par mesure sur la phrase de 4 mesures.
    assert!(
        (2.6..=4.0).contains(&(snares / 300.0)),
        "snare par mesure : {}",
        snares / 300.0
    );
}

#[test]
fn the_clap_is_on_the_three_of_every_bar() {
    for r in loops(70) {
        let claps: Vec<u32> = track(&r, TrackKey::Clap).iter().map(|n| n.start_tick).collect();
        for bar in 0..8 {
            assert!(
                claps.contains(&(bar * 16 * STEP + 8 * STEP)),
                "mesure {bar} sans clap sur le 3"
            );
        }
    }
}

#[test]
fn every_cell_starts_on_its_root_and_kicks_follow_the_808() {
    for (i, r) in loops(50).enumerate() {
        let home = root(u32::try_from(i).unwrap_or_default() % 12);
        let bass = track(&r, TrackKey::Bass808);
        let kicks: Vec<u32> = track(&r, TrackKey::Kick).iter().map(|n| n.start_tick).collect();
        for c in 0..4 {
            let first = bass
                .iter()
                .find(|n| n.start_tick >= c * CELL)
                .expect("une 808 par cellule");
            assert_eq!((first.start_tick, first.midi), (c * CELL, home), "cellule {c}");
        }
        for k in &kicks {
            assert!(bass.iter().any(|n| n.start_tick == *k), "kick sans 808 au tick {k}");
            assert_ne!(k % (16 * STEP), 8 * STEP, "kick sur le clap");
        }
    }
}

#[test]
fn the_loop_plays_a_b_a_b() {
    for r in loops(50) {
        for key in [TrackKey::Kick, TrackKey::Hat, TrackKey::Bass808, TrackKey::OpenHat] {
            let cell = |c: u32| -> Vec<(u32, i32, u8)> {
                track(&r, key)
                    .iter()
                    .filter(|n| n.start_tick / CELL == c)
                    .map(|n| (n.start_tick % CELL, n.midi, n.velocity))
                    .collect()
            };
            assert_eq!(cell(0), cell(2), "{key:?} : cellules 1 et 3");
            assert_eq!(cell(1), cell(3), "{key:?} : cellules 2 et 4");
        }
    }
}

#[test]
fn super_trap_1_codes_keep_their_loop() {
    // Empreintes du MIDI complet, figées le 2026-12-24 : une boucle qui change demande une super trap 2.
    for (code, expected) in [
        (
            "supertrap-1-1-144-50-0",
            "b604af59c1bda088cb5dd0d11b0c8cb0bfd992aa75cbfb0b9db64ea314908899",
        ),
        (
            "supertrap-1-118743-150-20-7",
            "68e383e6b37f4e03a72337fe2bd742a9d7d6b56d92947efb1fa024c6a0aa2998",
        ),
        (
            "supertrap-1-99-170-90-11",
            "2e72d68c4b5c1b5aca9380bef6bbc9994be4a1c7006aabf8c78a5e8dcc455bfa",
        ),
    ] {
        let r = generate(&parse_code(code).unwrap_or_else(|e| panic!("{code} : {e}")));
        assert_eq!(sha256(&rhythm_midi(&r, None).expect("midi")), expected, "{code}");
    }
}
