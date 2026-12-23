//! La basse partagée : le rythme de la 808 validé à l'écoute, les notes des accords.

use tresi_core::rng::Seed;
use tresi_harmony::plan;
use tresi_melody::bass::{SAMPLE_TO_PITCH, shared_bass};
use tresi_rhythm::{Rhythm, Style as RhythmStyle, TrackKey, generate, parse_code};
use tresi_session::harmony::Harmony;
use tresi_session::layer::{Layer, Role};
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;
use tresi_theory::pitch::PitchClass;

/// Une boucle de chaque version de rythme du style, avec l'harmonie de sa fiche sur la même tonalité.
fn sessions(id: StyleId, rhythm_style: RhythmStyle) -> Vec<(String, Rhythm, Harmony, Layer)> {
    let style = id.style();
    let mut out = Vec::new();
    for &version in rhythm_style.accepted_versions() {
        for seed in 0..60_u32 {
            let (key, energy) = (seed % 12, (seed * 17) % 101);
            let tempo = style.groove.tempo.min + (seed * 3) % (style.groove.tempo.max - style.groove.tempo.min + 1);
            let code = format!(
                "{}-{version}-{}-{tempo}-{energy}-{key}",
                rhythm_style.id(),
                seed * 7_919 + 11
            );
            let rhythm = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
            let request = Request {
                style: StyleName::new(style.name).expect("nom"),
                seed: Seed::new(u64::from(seed)).expect("graine"),
                key: PitchClass::new(u8::try_from(key).expect("tonalité")),
                energy: Amount::new(energy).expect("énergie"),
                ambiance: Amount::new((seed * 29) % 101).expect("ambiance"),
                start: StartFrom::Rhythm,
                chords: ChordSource::Automatic,
            };
            let harmony = plan(style, &request, rhythm.groove).expect("harmonie").harmony;
            let bass = shared_bass(&rhythm, &harmony).unwrap_or_else(|e| panic!("{code} : {e}"));
            out.push((code, rhythm, harmony, bass));
        }
    }
    out
}

fn all() -> Vec<(String, Rhythm, Harmony, Layer)> {
    [
        (StyleId::UkDrill, RhythmStyle::UkDrill),
        (StyleId::BoomBap, RhythmStyle::BoomBap),
        (StyleId::Trap, RhythmStyle::Trap),
    ]
    .into_iter()
    .flat_map(|(id, rhythm)| sessions(id, rhythm))
    .collect()
}

#[test]
fn the_bass_keeps_the_rhythm_it_was_validated_with() {
    for (code, rhythm, _, bass) in all() {
        let hits = rhythm.track(TrackKey::Bass808).unwrap_or_default();
        assert_eq!(bass.role(), Role::Bass);
        let timing = |n: &tresi_session::layer::LayerNote| (n.start, n.length, n.velocity);
        let expected: Vec<_> = hits
            .iter()
            .map(|h| (h.start_tick, h.duration_ticks, h.velocity))
            .collect();
        assert_eq!(bass.notes().iter().map(timing).collect::<Vec<_>>(), expected, "{code}");
    }
}

#[test]
fn every_bass_note_is_a_tone_of_the_chord_that_sounds() {
    for (code, _, harmony, bass) in all() {
        for note in bass.notes() {
            let step = note.start / 120;
            let event = harmony
                .chord_at(step)
                .unwrap_or_else(|| panic!("{code} : pas d'accord au pas {step}"));
            assert!(
                event.chord.contains(note.pitch.class()),
                "{code} : {} hors de l'accord au pas {step}",
                note.pitch
            );
        }
    }
}

#[test]
fn glides_keep_their_origin_within_an_octave() {
    let mut glides = 0;
    for (code, rhythm, _, bass) in all() {
        let hits = rhythm.track(TrackKey::Bass808).unwrap_or_default();
        for (i, (note, hit)) in bass.notes().iter().zip(hits).enumerate() {
            assert_eq!(note.glide_from.is_some(), hit.glide_from.is_some(), "{code} : note {i}");
            if let Some(from) = note.glide_from {
                glides += 1;
                if i > 0 && hit.glide_from == Some(hits[i - 1].midi) {
                    assert_eq!(from, bass.notes()[i - 1].pitch, "{code} : note {i}");
                }
                assert!(
                    from.distance(note.pitch) <= 12,
                    "{code} : glissé de plus d'une octave, note {i}"
                );
            }
        }
    }
    assert!(glides > 50, "des glissés sont bien vérifiés ({glides})");
}

#[test]
fn the_bass_stays_low_and_close_to_its_figure() {
    for (code, rhythm, _, bass) in all() {
        let hits = rhythm.track(TrackKey::Bass808).unwrap_or_default();
        for (note, hit) in bass.notes().iter().zip(hits) {
            let moved = (i32::from(note.pitch.value()) - SAMPLE_TO_PITCH - hit.midi).abs();
            assert!(moved <= 12, "{code} : la figure bouge de {moved} demi-tons");
            assert!(
                (12..=60).contains(&note.pitch.value()),
                "{code} : {} hors du grave",
                note.pitch
            );
        }
    }
}
