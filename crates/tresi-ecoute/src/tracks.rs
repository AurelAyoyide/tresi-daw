//! Les pistes MIDI d'une boucle.

use crate::midi::{MidiNote, Track};
use tresi_melody::bass::SAMPLE_TO_PITCH;
use tresi_melody::play::{bends, legato, range};
use tresi_rhythm::{Rhythm, Style as RhythmStyle, TrackKey, track_name};
use tresi_session::groove::Groove;
use tresi_session::layer::{Layer, Role};
use tresi_style::play::{Expression, Play};

/// Le nom de chaque instrument de batterie ; la piste perc du hood trap porte ses effets.
const fn drum(key: TrackKey, style: RhythmStyle) -> Option<&'static str> {
    match key {
        TrackKey::Perc if matches!(style, RhythmStyle::HoodTrap) => Some("fx"),
        // Le gqom et le crunk y mettent leurs voix (« hey »).
        TrackKey::Perc if matches!(style.id().as_bytes(), b"gqom" | b"crunk") => Some("voix"),
        TrackKey::Kick => Some("kick"),
        TrackKey::Snare => Some("snare"),
        TrackKey::Clap => Some("clap"),
        TrackKey::Hat => Some("hihat"),
        TrackKey::OpenHat => Some("openhat"),
        TrackKey::Perc => Some("perc"),
        TrackKey::Rim => Some("rim"),
        TrackKey::Shaker => Some("shaker"),
        TrackKey::Conga => Some("conga"),
        TrackKey::Tom => Some("tom"),
        TrackKey::Cowbell => Some("cowbell"),
        TrackKey::Snap => Some("claquement"),
        TrackKey::Timbal => Some("timbal"),
        TrackKey::Bongo => Some("bongo"),
        TrackKey::Triangle => Some("triangle"),
        TrackKey::Tambourine => Some("tambourin"),
        TrackKey::Crash => Some("crash"),
        TrackKey::Stomp => Some("stomp"),
        TrackKey::Voice => Some("voix"),
        TrackKey::Fx => Some("fx"),
        TrackKey::Bass808 | TrackKey::Bass | TrackKey::LogDrum => None,
    }
}

/// Le nom de la piste grave : une 808 seulement là où le genre en a une, sinon une basse ou un log drum.
fn low(rhythm: &Rhythm) -> &'static str {
    let key = rhythm.tracks.iter().map(|t| t.0).find(|k| k.is_low());
    match track_name(rhythm.style, key.unwrap_or(TrackKey::Bass808)).as_bytes() {
        b"808" => "808",
        b"Log drum" => "log-drum",
        _ => "basse",
    }
}

/// Un one-shot de batterie se joue au do central (60, C5 dans FL Studio) : c'est la note où un échantillonneur ne le
/// transpose pas. Une variation voulue (un roulement de hihat qui monte ou descend) s'en écarte d'une octave au plus.
pub const SAMPLE_ROOT: u8 = 60;

/// Une piste par instrument de batterie, chaque coup à la hauteur que la rythmique lui donne (le do central, sauf
/// variation voulue).
pub fn drums(rhythm: &Rhythm) -> Vec<Track> {
    let tracks = rhythm
        .tracks
        .iter()
        .filter_map(|(key, notes)| drum(*key, rhythm.style).map(|name| (name, notes)));
    tracks
        .filter(|(_, notes)| !notes.is_empty())
        .map(|(name, notes)| {
            let hit = |n: &tresi_rhythm::Note| MidiNote {
                start: n.start_tick,
                length: n.duration_ticks,
                pitch: u8::try_from(n.midi.clamp(0, 127)).unwrap_or(SAMPLE_ROOT),
                velocity: n.velocity,
            };
            Track {
                name: name.into(),
                channel: 9,
                program: None,
                notes: notes.iter().map(hit).collect(),
                bends: Vec::new(),
                bend_range: 2,
            }
        })
        .collect()
}

/// Le nom d'une tonalité, sans dièse ni bémol écrit (« c », « cs » pour do dièse…).
pub fn key_name(key: u64) -> &'static str {
    ["c", "cs", "d", "ds", "e", "f", "fs", "g", "gs", "a", "as", "b"][usize::try_from(key % 12).unwrap_or(0)]
}

/// Toutes les pistes : un instrument de batterie par piste, la basse, la mélodie, puis les couches qui jouent. La
/// basse est écrite pour un échantillon accordé sur do (une 808, ou la basse du boom bap) ; la basse, la mélodie et sa
/// doublure sont jouées avec le jeu `play` du style.
pub fn all(rhythm: &Rhythm, bass: &Layer, lead: &Layer, layers: &[Layer], play: Play) -> Vec<Track> {
    let groove = rhythm.groove;
    let mut tracks = drums(rhythm);
    tracks.push(self::bass(rhythm, bass, play.bass));
    tracks.push(layer_track("melodie", 0, 0, lead, 0, play.lead, groove));
    for (layer, channel) in layers.iter().zip(2_u8..) {
        let (name, program) = role_name(layer.role());
        let expression = if layer.role() == Role::Double {
            play.lead
        } else {
            Expression::DRY
        };
        tracks.push(layer_track(name, channel, program, layer, 0, expression, groove));
    }
    tracks
}

/// La piste de basse d'une boucle, avec ou sans mélodie, jouée avec `play`.
pub fn bass(rhythm: &Rhythm, layer: &Layer, play: Expression) -> Track {
    let groove = rhythm.groove;
    let (layer, play) = legato_bass(layer, play, groove);
    layer_track(low(rhythm), 1, 38, &layer, -SAMPLE_TO_PITCH, play, groove)
}

/// La basse avec ses glissés écrits en notes liées (la note d'où elle glisse passe sous la suivante), et le reste de
/// son jeu : un séquenceur glisse alors d'une note à l'autre sur un canal en mono avec portamento, sans dépendre de
/// l'amplitude de pitch bend qu'il lit.
fn legato_bass(bass: &Layer, play: Expression, groove: Groove) -> (Layer, Expression) {
    let Some(glide) = play.glide else {
        return (bass.clone(), play);
    };
    let rest = Expression { glide: None, ..play };
    Layer::new(groove, Role::Bass, legato(bass, glide)).map_or_else(|_| (bass.clone(), play), |layer| (layer, rest))
}

/// Le nom de fichier d'une couche et son instrument General MIDI.
const fn role_name(role: Role) -> (&'static str, u8) {
    match role {
        Role::Chords => ("accords", 4),
        Role::Counter => ("contre-melodie", 11),
        Role::Pad => ("nappe", 89),
        Role::Arp => ("arpege", 9),
        Role::Double => ("doublure", 98),
        Role::Lead => ("melodie", 0),
        Role::Bass => ("basse", 38),
        Role::Drums => ("batterie", 0),
    }
}

/// La piste d'une couche, transposée de `shift`, jouée avec `expression` (les courbes de hauteur en pitch bend).
fn layer_track(
    name: &str,
    channel: u8,
    program: u8,
    layer: &Layer,
    shift: i32,
    expression: Expression,
    groove: Groove,
) -> Track {
    let notes = layer
        .notes()
        .iter()
        .map(|n| MidiNote {
            start: n.start,
            length: n.length,
            pitch: u8::try_from((i32::from(n.pitch.value()) + shift).clamp(0, 127)).unwrap_or(0),
            velocity: n.velocity,
        })
        .collect();
    let curve = bends(layer, expression, groove);
    Track {
        name: name.into(),
        channel,
        program: Some(program),
        notes,
        bend_range: range(&curve),
        bends: curve.iter().map(|b| (b.tick, b.cents)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{SAMPLE_ROOT, all};
    use tresi_session::layer::{Layer, Role};

    /// Toutes les versions de rythme de chaque style : chaque coup reste autour du C5 (une octave au plus, pour une
    /// variation voulue). Aujourd'hui, la rythmique ne joue aucune variation de hauteur : tous sont au C5.
    #[test]
    fn every_drum_hit_stays_around_c5() {
        for style in [
            tresi_rhythm::Style::UkDrill,
            tresi_rhythm::Style::BoomBap,
            tresi_rhythm::Style::Trap,
        ] {
            for &version in style.accepted_versions() {
                for seed in 1..20_u32 {
                    let tempo = if style == tresi_rhythm::Style::BoomBap { 90 } else { 140 };
                    let code = format!("{}-{version}-{seed}-{tempo}-{}-0", style.id(), (seed * 13) % 101);
                    let rhythm = tresi_rhythm::generate(&tresi_rhythm::parse_code(&code).expect("code"));
                    let empty = |role| Layer::new(rhythm.groove, role, Vec::new()).expect("couche");
                    let (bass, lead) = (empty(Role::Bass), empty(Role::Lead));
                    for track in all(&rhythm, &bass, &lead, &[], tresi_style::play::RAP)
                        .iter()
                        .filter(|t| t.channel == 9)
                    {
                        let around = track.notes.iter().all(|n| n.pitch.abs_diff(SAMPLE_ROOT) <= 12);
                        assert!(around, "{code} : {} loin du C5", track.name);
                        let on = track.notes.iter().all(|n| n.pitch == SAMPLE_ROOT);
                        assert!(on, "{code} : {} hors du C5", track.name);
                    }
                }
            }
        }
    }

    /// La 808 de la drill et de la trap glisse en notes liées, sans pitch bend ; la mélodie reste droite.
    #[test]
    fn the_808_glides_in_overlapping_notes() {
        for (style, name) in [
            (tresi_style::StyleId::UkDrill, "drill"),
            (tresi_style::StyleId::Trap, "trap"),
        ] {
            let mut overlaps = 0;
            for seed in 1..12_u64 {
                let code = format!("{name}-1-{}-140-50-0", seed * 7_919);
                let rhythm = tresi_rhythm::generate(&tresi_rhythm::parse_code(&code).expect("code"));
                let request = tresi_session::request::Request {
                    style: tresi_session::request::StyleName::new(name).expect("nom"),
                    seed: tresi_core::rng::Seed::new(seed).expect("graine"),
                    key: None,
                    energy: tresi_session::request::Amount::MIDDLE,
                    ambiance: tresi_session::request::Amount::MIDDLE,
                    start: tresi_session::request::StartFrom::Rhythm,
                    chords: tresi_session::request::ChordSource::Automatic,
                };
                let harmony = tresi_harmony::plan(style.style(), &request, rhythm.groove)
                    .expect("harmonie")
                    .harmony;
                let bass = tresi_melody::bass::shared_bass(&rhythm, &harmony).expect("basse");
                let lead = Layer::new(rhythm.groove, Role::Lead, Vec::new()).expect("couche");
                let tracks = all(&rhythm, &bass, &lead, &[], style.style().play);
                let track = tracks.iter().find(|t| t.name == "808").expect("808");
                assert!(track.bends.is_empty(), "{code} : pas de pitch bend");
                overlaps += track
                    .notes
                    .windows(2)
                    .filter(|w| w[0].start + w[0].length > w[1].start)
                    .count();
            }
            assert!(overlaps > 5, "{name} : {overlaps} glissés liés");
        }
    }
}
