//! Les règles de l'harmonie, vérifiées sur des centaines de graines pour chaque style.

use tresi_core::rng::Seed;
use tresi_harmony::place::chord_steps;
use tresi_harmony::{HarmonyPlan, plan};
use tresi_session::error::SessionError;
use tresi_session::groove::{Groove, Meter, Swing, Tempo};
use tresi_session::harmony::ChordEvent;
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::record::ChordPace;
use tresi_style::{Style, StyleId};
use tresi_theory::chord::{Chord, ChordKind, on_degree};
use tresi_theory::pitch::PitchClass;
use tresi_theory::scale::ScaleId;

const SEEDS: u64 = 300;

fn groove(style: &Style) -> Groove {
    let g = style.groove;
    let (tempo, swing) = (
        Tempo::new(g.tempo().default).expect("tempo"),
        Swing::new(g.swing.min).expect("swing"),
    );
    Groove::new(tempo, Meter::FOUR_FOUR, g.feel(), swing, 8).expect("groove")
}

fn request(style: &Style, seed: u64, ambiance: u32, key: Option<u8>, chords: ChordSource) -> Request {
    Request {
        style: StyleName::new(style.name).expect("nom"),
        seed: Seed::new(seed).expect("graine"),
        key: key.and_then(PitchClass::new),
        energy: Amount::MIDDLE,
        ambiance: Amount::new(ambiance).expect("ambiance"),
        start: StartFrom::Melody,
        chords,
    }
}

fn auto(style: &Style, seed: u64, ambiance: u32) -> HarmonyPlan {
    plan(
        style,
        &request(style, seed, ambiance, None, ChordSource::Automatic),
        groove(style),
    )
    .expect("harmonie")
}

#[test]
fn the_same_request_gives_the_same_harmony() {
    for id in StyleId::ALL {
        let style = id.style();
        assert_eq!(auto(style, 7, 30), auto(style, 7, 30), "{}", style.name);
    }
}

#[test]
fn chords_cover_the_whole_loop_end_to_end() {
    for id in StyleId::ALL {
        let style = id.style();
        let loop_steps = groove(style).loop_steps();
        for seed in 0..SEEDS {
            let p = auto(style, seed, 50);
            let chords = p.harmony.chords();
            assert_eq!(chords.first().map(|c| c.start), Some(0), "{} {seed}", style.name);
            assert!(
                chords.windows(2).all(|w| w[0].end() == w[1].start),
                "{} {seed}",
                style.name
            );
            assert_eq!(
                chords.last().map(ChordEvent::end),
                Some(loop_steps),
                "{} {seed}",
                style.name
            );
        }
    }
}

#[test]
fn a_chord_lasts_what_the_sheet_draws() {
    let trap = groove(StyleId::Trap.style());
    assert_eq!(
        chord_steps(trap, 4, ChordPace::MelodyBar),
        32,
        "mi-vitesse : deux mesures"
    );
    assert_eq!(chord_steps(trap, 4, ChordPace::DrumBar), 16, "une mesure de batterie");
    assert_eq!(
        chord_steps(trap, 1, ChordPace::Held),
        trap.loop_steps(),
        "tenu : toute la boucle"
    );
    let boombap = groove(StyleId::BoomBap.style());
    assert_eq!(chord_steps(boombap, 4, ChordPace::MelodyBar), 16, "normal : une mesure");
    assert_eq!(
        chord_steps(trap, 7, ChordPace::MelodyBar),
        16,
        "sept accords : raccourcis de moitié"
    );
}

/// La part (en %) des boucles dont la suite revient toutes les quatre mesures ou moins, et de celles qui tiennent un
/// seul accord.
fn paces(id: StyleId) -> (f64, f64) {
    let style = id.style();
    let (mut short, mut held) = (0.0, 0.0);
    for seed in 0..SEEDS {
        let chords = auto(style, seed, 50).harmony.chords().to_vec();
        if chords.len() == 1 {
            held += 1.0;
        } else if chords.iter().all(|c| c.length <= 16) {
            short += 1.0;
        }
    }
    let total = f64::from(u32::try_from(SEEDS).expect("petit"));
    (100.0 * short / total, 100.0 * held / total)
}

/// Mesuré sur les kits (`docs/mesures/MELODIES-REPRISES.md`) : la suite revient toutes les 4 mesures ou moins dans
/// 66 % des boucles de trap et 63 % de UK drill ; un seul accord dans 10 % et 37 %.
#[test]
fn chords_turn_as_often_as_in_the_kits() {
    let (short, held) = paces(StyleId::Trap);
    assert!(
        (56.0..=76.0).contains(&short) && (4.0..=17.0).contains(&held),
        "trap : {short:.0} % / {held:.0} %"
    );
    let (short, held) = paces(StyleId::UkDrill);
    assert!(
        (53.0..=73.0).contains(&short) && (27.0..=47.0).contains(&held),
        "UK drill : {short:.0} % / {held:.0} %"
    );
}

#[test]
fn the_melody_scale_holds_every_chord_tone_that_is_not_borrowed() {
    for id in StyleId::ALL {
        let style = id.style();
        for seed in 0..SEEDS {
            let p = auto(style, seed, u32::try_from(seed % 101).expect("petit"));
            let (tonic, harmony_scale) = (p.harmony.tonic(), p.harmony.scale().scale().classes(p.harmony.tonic()));
            let melody = p.melody_scale.scale().classes(tonic);
            for event in p.harmony.chords() {
                let classes = event.chord.classes();
                if classes.iter().all(|c| harmony_scale.contains(c)) {
                    assert!(
                        classes.iter().all(|c| melody.contains(c)),
                        "{} {seed} : {:?}",
                        style.name,
                        p.melody_scale
                    );
                }
            }
        }
    }
}

#[test]
fn every_progression_can_be_drawn_and_the_key_is_kept() {
    for id in StyleId::ALL {
        let style = id.style();
        for progression in style.progressions {
            assert!(
                (0..SEEDS).any(|s| auto(style, s, 50).progression == Some(progression.name)),
                "{}",
                progression.name
            );
        }
        let keyed = request(style, 3, 50, Some(5), ChordSource::Automatic);
        assert_eq!(
            plan(style, &keyed, groove(style))
                .expect("harmonie")
                .harmony
                .tonic()
                .value(),
            5
        );
    }
}

#[test]
fn a_dark_ambiance_leans_toward_minor() {
    let trap = StyleId::Trap.style();
    let bright = |ambiance| {
        (0..SEEDS)
            .filter(|&s| auto(trap, s, ambiance).progression == Some("lydian_lift"))
            .count()
    };
    let (dark, light) = (bright(0), bright(100));
    assert!(
        dark * 2 < light,
        "suite majeure : {dark} en sombre, {light} en lumineux"
    );
}

/// La mineur septième puis ré mineur septième, quatre mesures chacun.
fn written() -> Vec<ChordEvent> {
    let am7 = on_degree(ScaleId::Minor.scale(), PitchClass::new(9).expect("la"), 0, 4);
    let dm7 = Chord {
        root: PitchClass::new(2).expect("ré"),
        intervals: ChordKind::Minor7.intervals().to_vec(),
    };
    vec![
        ChordEvent {
            start: 0,
            length: 64,
            chord: am7,
        },
        ChordEvent {
            start: 64,
            length: 64,
            chord: dm7,
        },
    ]
}

fn manual(events: Vec<ChordEvent>) -> Result<HarmonyPlan, SessionError> {
    let style = StyleId::BoomBap.style();
    plan(
        style,
        &request(style, 1, 50, None, ChordSource::Manual(events)),
        groove(style),
    )
}

#[test]
fn written_chords_are_played_as_written() {
    let events = written();
    let p = manual(events.clone()).expect("harmonie");
    assert_eq!(
        (p.harmony.chords(), p.progression, p.harmony.tonic().value()),
        (events.as_slice(), None, 9)
    );
}

#[test]
fn badly_written_chords_are_refused() {
    let events = written();
    let overlap = vec![
        events[0].clone(),
        ChordEvent {
            start: 32,
            ..events[1].clone()
        },
    ];
    assert_eq!(manual(overlap), Err(SessionError::InvalidChord));
    assert_eq!(manual(Vec::new()), Err(SessionError::InvalidChord));
}
