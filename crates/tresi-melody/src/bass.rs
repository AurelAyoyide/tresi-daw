//! La basse partagée : une seule basse pour la batterie et la mélodie.
//!
//! La rythmique décide quand la 808 frappe, combien de temps elle tient, à quelle force et quand elle glisse : ces
//! choix ont été validés à l'écoute. L'harmonie décide quelle note elle joue : chaque coup prend la note de l'accord
//! qui sonne, la plus proche de la figure d'origine. La 808 garde ainsi son dessin (octaves, quintes, glissés) mais ne
//! se cogne plus contre les accords.

use tresi_core::time::STEP_TICKS;
use tresi_rhythm::{Note, Rhythm, TrackKey};
use tresi_session::error::SessionError;
use tresi_session::groove::Groove;
use tresi_session::harmony::Harmony;
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_theory::chord::Chord;
use tresi_theory::pitch::{OCTAVE, Pitch, PitchClass};

/// La rythmique joue la 808 comme un échantillon accordé sur do, la note 60 donnant sa hauteur de base ; une 808
/// sonne en réalité deux octaves plus bas. Convention, à confirmer avec les sons du DAW.
pub const SAMPLE_TO_PITCH: i32 = -24;

/// La basse de `rhythm` sur l'harmonie `harmony`, dans le groove de la rythmique.
///
/// # Errors
///
/// [`SessionError::InvalidNote`] si une note sort de la boucle ou des notes MIDI.
pub fn shared_bass(rhythm: &Rhythm, harmony: &Harmony) -> Result<Layer, SessionError> {
    let groove: Groove = rhythm.groove;
    let key = PitchClass::wrap(i32::try_from(rhythm.key).map_err(|_| SessionError::InvalidNote)?);
    let hits = rhythm.track(TrackKey::Bass808).unwrap_or_default();
    let mut notes: Vec<LayerNote> = Vec::with_capacity(hits.len());
    for (index, hit) in hits.iter().enumerate() {
        let chord = chord_at(harmony, hit.start_tick);
        let glide_from = match hit.glide_from {
            Some(from) if index > 0 && hits[index - 1].midi == from => notes.last().map(|n| n.pitch),
            Some(from) => Some(follow(from, key, &chord, None)?),
            None => None,
        };
        // Un glissé de plus d'une octave n'existe pas : si aucune note de l'accord n'est à portée du glissé, la note
        // se joue sans glisser.
        let (pitch, glide_from) = match follow(hit.midi, key, &chord, glide_from) {
            Ok(pitch) => (pitch, glide_from),
            Err(_) if glide_from.is_some() => (follow(hit.midi, key, &chord, None)?, None),
            Err(error) => return Err(error),
        };
        notes.push(note(hit, pitch, glide_from));
    }
    Layer::new(groove, Role::Bass, notes)
}

fn note(hit: &Note, pitch: Pitch, glide_from: Option<Pitch>) -> LayerNote {
    LayerNote {
        start: hit.start_tick,
        length: hit.duration_ticks,
        pitch,
        velocity: hit.velocity,
        glide_from,
    }
}

/// L'accord qui sonne à ce tick ; sans accord, la tonique et sa quinte.
fn chord_at(harmony: &Harmony, tick: u32) -> Chord {
    harmony.chord_at(tick / STEP_TICKS).map_or_else(
        || Chord {
            root: harmony.tonic(),
            intervals: vec![0, 7],
        },
        |event| event.chord.clone(),
    )
}

/// La note de `chord` la plus proche de la figure `midi`, écrite dans la tonalité `key` : la figure est d'abord
/// transposée de la tonalité vers la fondamentale de l'accord (de −5 à +6 demi-tons), puis posée sur la note de
/// l'accord la plus proche (la fondamentale d'abord, puis la plus grave, à égalité). Un glissé de 808 couvre au plus
/// une octave (règle de la rythmique) : avec `glide_from`, seules les notes à une octave au plus de lui conviennent.
fn follow(midi: i32, key: PitchClass, chord: &Chord, glide_from: Option<Pitch>) -> Result<Pitch, SessionError> {
    let shifted = midi + signed(key.interval_to(chord.root)) + SAMPLE_TO_PITCH;
    let octave = i32::from(OCTAVE);
    let reachable = |p: &Pitch| glide_from.is_none_or(|from| from.distance(*p) <= OCTAVE);
    let rank = |p: &Pitch| {
        (
            p.value().abs_diff(u8::try_from(shifted.max(0)).unwrap_or(u8::MAX)),
            tone_rank(p.class(), chord),
            *p,
        )
    };
    (shifted - octave..=shifted + octave)
        .filter_map(Pitch::from_i32)
        .filter(|p| chord.contains(p.class()) && reachable(p))
        .min_by_key(rank)
        .ok_or(SessionError::InvalidNote)
}

/// Le rang d'une note dans l'accord : la fondamentale d'abord.
fn tone_rank(class: PitchClass, chord: &Chord) -> usize {
    chord
        .intervals
        .iter()
        .position(|&i| chord.root.transpose(i32::from(i)) == class)
        .unwrap_or(usize::MAX)
}

/// Un intervalle montant de 0 à 11 demi-tons, lu comme le mouvement le plus court (de −5 à +6).
fn signed(interval: u8) -> i32 {
    let up = i32::from(interval);
    if up > i32::from(OCTAVE / 2) {
        up - i32::from(OCTAVE)
    } else {
        up
    }
}
