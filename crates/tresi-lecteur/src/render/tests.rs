use std::sync::Arc;

use super::{Voice, render};
use crate::kind::Kind;
use crate::library::Sample;
use crate::song::{Note, Part, Song};

/// Une boucle d'une mesure à 120 BPM (480 ticks par noire : 2 s), une piste.
fn song(name: &str, notes: Vec<Note>) -> Song {
    Song {
        bpm: 120.0,
        ppq: 480,
        ticks: 4 * 480,
        parts: vec![Part {
            name: name.into(),
            notes,
        }],
    }
}

fn note(start: u32, len: u32, key: u8) -> Note {
    Note {
        start,
        len,
        key,
        vel: 127,
    }
}

/// Un clic : un seul échantillon à 1, à 1 000 Hz.
fn click(root: u8, len: usize) -> Arc<Sample> {
    let mut data = vec![0.0; len];
    data[0] = 1.0;
    Arc::new(Sample {
        name: "clic".into(),
        data,
        rate: 1_000,
        root,
    })
}

fn voice(kind: Kind, sample: Arc<Sample>) -> Voice {
    Voice {
        kind,
        sample: Some(sample),
        instrument: None,
        gain: 1.0,
        audible: true,
    }
}

#[test]
fn a_kick_sounds_where_its_note_starts() {
    let s = song("kick", vec![note(480, 10, 60)]);
    let out = render(&s, &[voice(Kind::Kick, click(60, 100))], 1_000);
    assert_eq!(out.len(), 2_000, "une mesure de 2 s à 1 000 Hz");
    let loudest = out
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
        .map(|p| p.0);
    assert_eq!(loudest, Some(500), "la noire tombe à 0,5 s");
}

#[test]
fn a_muted_track_is_silent() {
    let s = song("kick", vec![note(0, 10, 60)]);
    let mut v = voice(Kind::Kick, click(60, 100));
    v.audible = false;
    assert!(render(&s, &[v], 1_000).iter().all(|x| *x == 0.0));
}

#[test]
fn an_808_an_octave_up_plays_twice_as_fast() {
    let mut data = vec![0.0; 400];
    data[200] = 1.0;
    let ramp = Arc::new(Sample {
        name: "808".into(),
        data,
        rate: 1_000,
        root: 48,
    });
    let s = song("808", vec![note(0, 960, 60)]);
    let out = render(&s, &[voice(Kind::Bass808, ramp)], 1_000);
    let peak = out
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
        .map(|p| p.0);
    assert_eq!(peak, Some(100), "l'impulsion du pas 200 arrive deux fois plus tôt");
}

#[test]
fn a_hit_near_the_end_rings_over_the_start() {
    let mut data = vec![0.0; 100];
    data[50] = 1.0;
    let s = song("perc", vec![note(4 * 480 - 24, 10, 60)]);
    let out = render(
        &s,
        &[voice(
            Kind::Perc,
            Arc::new(Sample {
                name: "p".into(),
                data,
                rate: 1_000,
                root: 60,
            }),
        )],
        1_000,
    );
    assert!(out[25].abs() > 0.5, "la queue du coup revient au début : {}", out[25]);
}
