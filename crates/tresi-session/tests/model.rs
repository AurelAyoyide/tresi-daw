//! Le modèle de session : harmonie, couches, demande, session.

use tresi_core::rng::Seed;
use tresi_session::error::SessionError;
use tresi_session::groove::{Feel, Groove, Meter, Swing, Tempo};
use tresi_session::harmony::{ChordEvent, Harmony};
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_session::session::Session;
use tresi_theory::chord::on_degree;
use tresi_theory::pitch::{Pitch, PitchClass};
use tresi_theory::scale::ScaleId;

fn groove() -> Groove {
    Groove::new(
        Tempo::new(140).expect("tempo"),
        Meter::FOUR_FOUR,
        Feel::HalfTime,
        Swing::STRAIGHT,
        8,
    )
    .expect("groove")
}

fn chord(start: u32, length: u32, degree: usize) -> ChordEvent {
    let tonic = PitchClass::new(9).expect("la");
    ChordEvent {
        start,
        length,
        chord: on_degree(ScaleId::Minor.scale(), tonic, degree, 3),
    }
}

fn harmony(chords: Vec<ChordEvent>) -> Result<Harmony, SessionError> {
    Harmony::new(groove(), PitchClass::new(9).expect("la"), ScaleId::Minor, chords)
}

fn note(start: u32, pitch: u8, velocity: u8) -> LayerNote {
    LayerNote {
        start,
        length: 240,
        pitch: Pitch::new(pitch).expect("note"),
        velocity,
        glide_from: None,
    }
}

#[test]
fn chords_are_placed_in_order_without_overlap() {
    let h = harmony(vec![chord(0, 32, 0), chord(32, 32, 5), chord(64, 64, 6)]).expect("harmonie");
    assert_eq!(
        h.chord_at(40).map(|e| e.chord.root.value()),
        Some(5),
        "fa, le 6e degré de la mineur"
    );
    assert_eq!(h.chord_at(127).map(|e| e.start), Some(64));
    assert_eq!(h.chord_at(128), None);
    assert_eq!(
        harmony(vec![chord(0, 40, 0), chord(32, 32, 5)]),
        Err(SessionError::InvalidChord)
    );
    assert_eq!(harmony(vec![chord(120, 16, 0)]), Err(SessionError::InvalidChord));
    assert_eq!(harmony(vec![chord(0, 0, 0)]), Err(SessionError::InvalidChord));
}

#[test]
fn layers_sort_their_notes_and_refuse_bad_ones() {
    let layer = Layer::new(groove(), Role::Lead, vec![note(960, 72, 90), note(0, 69, 100)]).expect("couche");
    assert_eq!(layer.notes().iter().map(|n| n.start).collect::<Vec<_>>(), [0, 960]);
    assert_eq!(
        Layer::new(groove(), Role::Lead, vec![note(0, 60, 0)]),
        Err(SessionError::InvalidNote)
    );
    assert_eq!(
        Layer::new(groove(), Role::Lead, vec![note(15_360, 60, 90)]),
        Err(SessionError::InvalidNote)
    );
}

#[test]
fn request_values_are_checked() {
    assert!(StyleName::new("boombap").is_ok());
    assert_eq!(StyleName::new("Boom bap"), Err(SessionError::InvalidStyle));
    assert_eq!(StyleName::new(""), Err(SessionError::InvalidStyle));
    assert_eq!(Amount::new(101), Err(SessionError::InvalidAmount));
}

#[test]
fn a_session_gathers_its_layers_by_role() {
    let request = Request {
        style: StyleName::new("trap").expect("style"),
        seed: Seed::new(42).expect("graine"),
        key: None,
        energy: Amount::MIDDLE,
        ambiance: Amount::new(20).expect("ambiance"),
        start: StartFrom::Rhythm,
        chords: ChordSource::Automatic,
    };
    let h = harmony(vec![chord(0, 128, 0)]).expect("harmonie");
    let lead = Layer::new(groove(), Role::Lead, vec![note(0, 76, 90)]).expect("mélodie");
    let double = Layer::new(groove(), Role::Double, vec![note(0, 88, 70)]).expect("doublure");
    let session = Session::new(request, groove(), h)
        .with_layer(lead)
        .with_layer(double.clone())
        .with_layer(double);
    assert_eq!(session.layers().len(), 3);
    assert_eq!(session.layers_of(Role::Double).count(), 2);
    assert_eq!(session.layers_of(Role::Pad).count(), 0);
    assert_eq!(session.groove().felt_tempo(), 70.0);
}
