//! La 808 de la drill 3 : mesurée sur 46 morceaux de UK drill (`docs/mesures/JAYSTACKS.md`). Elle seule change :
//! les autres pistes restent celles de la drill 2, validée à l'écoute.

use tresi_rhythm::{Note, Rhythm, TrackKey, generate, parse_code};

/// Pas d'une boucle (8 mesures de 16 pas) et ticks d'un pas.
const STEPS: u32 = 128;
const STEP: u32 = 120;
/// Une cellule de 2 mesures, en ticks.
const CELL: u32 = 32 * STEP;

fn rhythm(version: u32, seed: u32, energy: u32) -> Rhythm {
    let code = format!("drill-{version}-{seed}-140-{energy}-0");
    generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
}

fn loops() -> impl Iterator<Item = Rhythm> {
    [20, 50, 80]
        .into_iter()
        .flat_map(|e| (0..60).map(move |seed| rhythm(3, seed * 7_919 + 11, e)))
}

fn bass(r: &Rhythm) -> &[Note] {
    r.track(TrackKey::Bass808).unwrap_or_default()
}

#[test]
fn only_the_808_changes_from_drill_2() {
    for seed in 0..40 {
        let (two, three) = (rhythm(2, seed, 60), rhythm(3, seed, 60));
        for key in [TrackKey::Kick, TrackKey::Snare, TrackKey::Hat, TrackKey::Perc] {
            assert_eq!(two.track(key), three.track(key), "graine {seed}, {key:?}");
        }
    }
    assert!((0..40).any(|seed| bass(&rhythm(2, seed, 60)) != bass(&rhythm(3, seed, 60))));
}

#[test]
fn every_glide_goes_up_from_its_own_note_by_an_octave_at_most() {
    let mut glides = 0;
    for r in loops() {
        for n in bass(&r) {
            if let Some(from) = n.glide_from {
                glides += 1;
                assert!((1..=12).contains(&(n.midi - from)), "{n:?}");
                assert!(
                    n.start_tick % CELL >= 16 * STEP,
                    "glissé hors de la fin de cellule : {n:?}"
                );
            }
        }
    }
    assert!(glides > 0);
}

#[test]
fn the_808_stays_within_an_octave_above_its_root() {
    for energy in [20, 80] {
        for seed in 0..60 {
            for key in 0..12 {
                let code = format!("drill-3-{seed}-140-{energy}-{key}");
                let r = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
                // La première note de la boucle est la fondamentale de la 808.
                let root = bass(&r).first().expect("une 808").midi;
                for n in bass(&r) {
                    assert!((root..=root + 12).contains(&n.midi), "{code} : {n:?}");
                }
            }
        }
    }
}

/// Un compte en nombre réel (les comptes de notes tiennent largement dans un `u32`).
fn real(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

/// La part du temps où la 808 se tait, en %.
fn silence(notes: &[Note]) -> f64 {
    let mut sounding = [false; STEPS as usize];
    for n in notes {
        let (from, to) = (
            n.start_tick / STEP,
            ((n.start_tick + n.duration_ticks) / STEP).min(STEPS),
        );
        sounding[from as usize..to as usize].fill(true);
    }
    100.0 * real(sounding.iter().filter(|&&s| !s).count()) / f64::from(STEPS)
}

#[test]
fn the_808_matches_the_measured_kit() {
    let (mut notes, mut glides, mut silent, mut roots, mut count) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for r in loops() {
        let b = bass(&r);
        notes += real(b.len()) / 8.0;
        glides += real(b.iter().filter(|n| n.glide_from.is_some()).count()) / 8.0;
        silent += silence(b);
        let base = |n: &Note| n.glide_from.unwrap_or(n.midi);
        let on_root = b.iter().filter(|n| (base(n) - 60).rem_euclid(12) == 0).count();
        roots += 100.0 * real(on_root) / real(b.len());
        count += 1.0;
    }
    let mean = |v: f64| v / count;
    // Le kit : 2,4 notes par mesure, 0,5 glissé (médiane 0 : la moitié des morceaux ne glissent pas), 32 % de
    // silence, la fondamentale sur 58 % des notes.
    assert!((2.0..=3.0).contains(&mean(notes)), "notes par mesure : {}", mean(notes));
    assert!(
        (0.2..=0.7).contains(&mean(glides)),
        "glissés par mesure : {}",
        mean(glides)
    );
    assert!((18.0..=40.0).contains(&mean(silent)), "silence : {}", mean(silent));
    assert!((50.0..=68.0).contains(&mean(roots)), "fondamentale : {}", mean(roots));
}

#[test]
fn drill_2_codes_stay_drill_2() {
    let code = parse_code("drill-2-5-140-50-0").expect("code");
    assert_eq!(generate(&code).engine_version, 2);
    let code = parse_code("drill-3-5-140-50-0").expect("code");
    assert_eq!(generate(&code).engine_version, 3);
}
