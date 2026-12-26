//! Les règles musicales de chaque style, vérifiées sur des centaines de boucles. Les sorties de référence disent
//! « le MIDI diffère » ; ces tests disent quelle règle est cassée.

use tresi_rhythm::{Extras, Note, Rhythm, Style, TrackKey, generate, parse_code};

const BAR: u32 = 16 * 120;
const BEAT: u32 = 480;
/// La note des pistes de batterie (un échantillon par piste, joué à sa hauteur).
const DRUM_NOTE: i32 = 60;

/// Des boucles de chaque version de chaque style : graines, énergies et tonalités variées.
fn loops(style: Style, versions: &[u32]) -> Vec<(String, Rhythm)> {
    let mut out = Vec::new();
    for &v in versions {
        for (i, seed) in (0..40_u32).enumerate() {
            let (energy, key) = ([0, 50, 100][i % 3], seed % 12);
            let tempo = style.tempo().min + (seed * 7) % (style.tempo().max - style.tempo().min + 1);
            let code = format!("{}-{v}-{}-{tempo}-{energy}-{key}", style.id(), seed * 7919 + 1);
            let rhythm = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
            out.push((code, rhythm));
        }
    }
    out
}

/// La fiche d'un style du moteur commun, à la version de la boucle.
fn spec(r: &Rhythm) -> Option<&'static tresi_rhythm::world::spec::Spec> {
    match r.style {
        Style::World(w) => Some(w.meta().spec(r.engine_version)),
        _ => None,
    }
}

/// Vrai si la fiche promet un kick sur le premier pas (un poids de 100).
fn kick_on_one(r: &Rhythm) -> bool {
    spec(r).is_none_or(|s| s.parts.iter().any(|p| p.key == TrackKey::Kick && p.steps[0] == 100))
}

fn all_loops() -> Vec<(String, Rhythm)> {
    Style::ALL
        .iter()
        .flat_map(|&s| loops(s, s.accepted_versions()))
        .collect()
}

fn notes(r: &Rhythm, key: TrackKey) -> &[Note] {
    r.track(key).unwrap_or_default()
}

#[test]
fn every_loop_has_the_same_grid() {
    for (code, r) in all_loops() {
        assert_eq!((r.bars, r.ppq, r.loop_ticks), (8, 480, 8 * BAR), "{code}");
        let keys: Vec<TrackKey> = r.tracks.iter().map(|(k, _)| *k).collect();
        assert_eq!(keys, r.style.tracks(r.engine_version), "{code}");
    }
}

#[test]
fn drums_play_one_note_and_only_the_bass_glides() {
    for (code, r) in all_loops() {
        for (key, track) in &r.tracks {
            for n in track {
                if *key == TrackKey::Bass808 {
                    if let Some(from) = n.glide_from {
                        assert!(from != n.midi && (from - n.midi).abs() <= 12, "{code} : glissé {n:?}");
                    }
                } else if *key == TrackKey::Hat && r.style == Style::SuperTrap && r.engine_version >= 2 {
                    // Les charlestons de la super trap 2 changent de hauteur, d'une octave au plus.
                    assert!(
                        (n.midi - DRUM_NOTE).abs() <= 12 && n.glide_from.is_none(),
                        "{code} : {n:?}"
                    );
                } else {
                    assert_eq!((n.midi, n.glide_from), (DRUM_NOTE, None), "{code} {} : {n:?}", key.id());
                }
                // La marque « ouverte » n'existe que sur les pistes de charleston (la piste ouverte de la rage s'en passe).
                let may_open = matches!(key, TrackKey::Hat | TrackKey::OpenHat);
                assert!(may_open || !n.open, "{code} {} : ouverte hors du charleston", key.id());
            }
        }
    }
}

/// Tout tombe dans les temps : chaque note part sur une subdivision du temps (double, triple ou quadruple croche,
/// triolet, sextolet) : un multiple de 15 ticks (jusqu'à la 128e) ou de 20 (triolets et sextolets) à 480 par noire. Seuls le boom bap et les styles swingués du
/// catalogue s'en écartent, exprès : leur swing
/// retarde régulièrement les contretemps, le décalage voulu qui reste dans les temps. Vérifié sur les moteurs
/// actuels : les anciens codes rejouent leur boucle telle quelle.
#[test]
fn every_note_falls_on_a_subdivision_of_the_beat() {
    for (code, r) in all_loops()
        .into_iter()
        .filter(|(_, r)| r.style != Style::BoomBap && r.engine_version == r.style.version())
        .filter(|(_, r)| spec(r).is_none_or(|s| s.swing == 50))
    {
        for (key, track) in &r.tracks {
            for n in track {
                assert!(
                    n.start_tick.is_multiple_of(15) || n.start_tick.is_multiple_of(20),
                    "{code} {} : {n:?}",
                    key.id()
                );
            }
        }
    }
}

#[test]
fn notes_are_sorted_and_inside_the_loop() {
    for (code, r) in all_loops() {
        for (key, track) in &r.tracks {
            assert!(
                track.windows(2).all(|w| w[0].start_tick <= w[1].start_tick),
                "{code} {} : désordre",
                key.id()
            );
            for n in track {
                assert!(
                    n.start_tick < r.loop_ticks && n.duration_ticks >= 10,
                    "{code} {} : {n:?}",
                    key.id()
                );
                assert!((1..=127).contains(&n.velocity), "{code} {} : {n:?}", key.id());
            }
        }
    }
}

#[test]
fn bass_stays_near_the_key() {
    for (code, r) in all_loops() {
        let key = i32::try_from(r.key).unwrap_or_default();
        let root = 60 + if key <= 5 { key } else { key - 12 };
        for n in notes(&r, TrackKey::Bass808) {
            assert!(
                (root - 12..=root + 24).contains(&n.midi),
                "{code} : basse {} loin de {root}",
                n.midi
            );
        }
        let has_bass = r.style.tracks(r.engine_version).contains(&TrackKey::Bass808);
        assert_eq!(!notes(&r, TrackKey::Bass808).is_empty(), has_bass, "{code} : la basse");
    }
}

#[test]
fn every_loop_starts_on_a_kick() {
    for (code, r) in all_loops().into_iter().filter(|(_, r)| kick_on_one(r)) {
        assert_eq!(
            notes(&r, TrackKey::Kick).first().map(|n| n.start_tick),
            Some(0),
            "{code}"
        );
    }
}

fn has_clap_on_every_three(code: &str, claps: &[Note]) {
    for bar in 0..8 {
        assert!(
            claps.iter().any(|n| n.start_tick == bar * BAR + 2 * BEAT),
            "{code} : pas de clap sur le 3 de la mesure {}",
            bar + 1
        );
    }
}

#[test]
fn trap_claps_only_on_beat_three() {
    for (code, r) in loops(Style::Trap, Style::Trap.accepted_versions()) {
        let claps = notes(&r, TrackKey::Clap);
        has_clap_on_every_three(&code, claps);
        assert!(
            claps.iter().all(|n| n.start_tick % BAR == 2 * BEAT),
            "{code} : clap hors du 3"
        );
    }
}

#[test]
fn rage_claps_on_beat_three_and_adds_only_in_the_second_bar_of_a_cell() {
    for (code, r) in loops(Style::Rage, &[1]) {
        let claps = notes(&r, TrackKey::Clap);
        has_clap_on_every_three(&code, claps);
        for n in claps.iter().filter(|n| n.start_tick % BAR != 2 * BEAT) {
            assert_eq!(
                (n.start_tick / BAR) % 2,
                1,
                "{code} : clap en plus dans une 1re mesure : {n:?}"
            );
        }
    }
}

#[test]
fn trap_3_to_5_keep_the_kick_off_the_clap() {
    for (code, r) in loops(Style::Trap, &[3, 4, 5]) {
        for n in notes(&r, TrackKey::Kick) {
            assert_ne!(n.start_tick % BAR, 2 * BEAT, "{code} : kick sur le clap : {n:?}");
        }
    }
}

#[test]
fn trap_3_to_5_hold_each_808_until_the_next() {
    for (code, r) in loops(Style::Trap, &[3, 4, 5]) {
        let bass = notes(&r, TrackKey::Bass808);
        for w in bass.windows(2) {
            assert!(
                w[0].start_tick + w[0].duration_ticks <= w[1].start_tick + 1,
                "{code} : 808 qui chevauche : {w:?}"
            );
        }
    }
}

#[test]
fn style_settings_stay_in_their_range() {
    for (code, r) in all_loops() {
        match r.extras {
            Extras::BoomBap { swing } => assert!((51..=58).contains(&swing), "{code} : swing {swing}"),
            Extras::Rage { hat_mode } => assert!((0..=2).contains(&hat_mode), "{code} : manière {hat_mode}"),
            Extras::Drill { .. } | Extras::Trap | Extras::HoodTrap | Extras::SuperTrap | Extras::World => {}
        }
    }
}

#[test]
fn more_energy_means_more_notes() {
    for style in Style::ALL {
        let count = |energy: u32| -> usize {
            (0..30)
                .map(|seed| {
                    format!(
                        "{}-{}-{seed}-{}-{energy}-0",
                        style.id(),
                        style.version(),
                        style.tempo().default
                    )
                })
                .map(|code| generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}"))))
                .map(|r| r.tracks.iter().map(|(_, t)| t.len()).sum::<usize>())
                .sum()
        };
        assert!(count(100) > count(0), "{} : l'énergie ne change rien", style.id());
    }
}
