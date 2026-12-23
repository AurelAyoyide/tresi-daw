//! Même code, même boucle ; graines voisines, boucles différentes ; chaque note dans la boucle.

use tresi_rhythm::{Style, generate, parse_code, rhythm_midi};

fn codes() -> Vec<String> {
    Style::ALL
        .iter()
        .flat_map(|s| s.accepted_versions().iter().map(move |v| (s, *v)))
        .flat_map(|(s, v)| {
            (0..20).map(move |seed| format!("{}-{v}-{seed}-{}-{}-{}", s.id(), s.tempo().default, seed * 5, seed % 12))
        })
        .collect()
}

#[test]
fn same_code_same_loop() {
    for code in codes() {
        let parsed = parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}"));
        assert_eq!(generate(&parsed), generate(&parsed), "{code}");
        assert_eq!(
            rhythm_midi(&generate(&parsed), None),
            rhythm_midi(&generate(&parsed), None),
            "{code}"
        );
    }
}

#[test]
fn neighbouring_seeds_differ() {
    for style in Style::ALL {
        let loops: Vec<_> = (0..10)
            .map(|seed| {
                generate(
                    &parse_code(&format!(
                        "{}-{}-{seed}-{}-50-0",
                        style.id(),
                        style.version(),
                        style.tempo().default
                    ))
                    .unwrap_or_else(|e| panic!("{e}")),
                )
            })
            .map(|r| r.tracks)
            .collect();
        let distinct = loops
            .iter()
            .enumerate()
            .filter(|(i, l)| loops[..*i].iter().all(|o| o != *l))
            .count();
        assert!(distinct >= 9, "{} : {distinct} boucles différentes sur 10", style.id());
    }
}

#[test]
fn notes_stay_inside_the_loop() {
    for code in codes() {
        let rhythm = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{e}")));
        for (key, notes) in &rhythm.tracks {
            for n in notes {
                assert!(n.start_tick < rhythm.loop_ticks, "{code} {} : {n:?}", key.id());
                assert!(
                    (1..=127).contains(&n.velocity) && n.duration_ticks >= 10,
                    "{code} {} : {n:?}",
                    key.id()
                );
            }
        }
    }
}
