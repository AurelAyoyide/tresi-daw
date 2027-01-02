//! La batterie seule d'un style du catalogue (`tresi_rhythm::world`), sans mélodie : la mélodie est mise de côté,
//! et ces styles n'ont pas encore de fiche de mélodie. Une boucle donne `complet.mid` (batterie et basse) et un
//! fichier par instrument, comme les boucles complètes.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use tresi_core::time::GLIDE_TICKS;
use tresi_melody::bass::SAMPLE_TO_PITCH;
use tresi_rhythm::{Note, Rhythm, RhythmCode, Style, TrackKey, generate, parse_code};
use tresi_session::layer::{Layer, LayerNote, Role};
use tresi_style::play::{Expression, Glide};
use tresi_theory::pitch::Pitch;

use crate::midi;
use crate::tracks;

/// Les Énergies essayées, l'une après l'autre.
const ENERGIES: [u32; 3] = [30, 50, 80];

/// Le jeu de la basse sans mélodie : le glissé, rien d'autre.
const SLIDE: Expression = Expression {
    glide: Some(Glide { ticks: GLIDE_TICKS }),
    ..Expression::DRY
};

/// La boucle numéro `index` du style, au tempo donné (celui du style sinon) : son code et sa batterie.
fn loop_of(style: Style, index: u64, tempo: Option<u32>) -> Result<(String, Rhythm), String> {
    let (text, code) = code_of(style, style.version(), index, tempo)?;
    Ok((text, generate(&code)))
}

/// Le code de la boucle numéro `index` d'une version, en texte et lu.
pub fn code_of(style: Style, version: u32, index: u64, tempo: Option<u32>) -> Result<(String, RhythmCode), String> {
    let energy = ENERGIES[usize::try_from(index % 3).map_err(|e| e.to_string())?];
    let tempo = tempo.unwrap_or(style.tempo().default);
    let (seed, key) = (1_000 + index * 7_919, (index * 5) % 12);
    let text = format!("{}-{version}-{seed}-{tempo}-{energy}-{key}", style.id());
    let code = parse_code(&text).map_err(|e| format!("{text} : {e}"))?;
    Ok((text, code))
}

/// Le modèle que tire la boucle numéro `index` (`tresi_rhythm::model_of`), s'il y en a.
pub fn model(style: Style, index: u64, tempo: Option<u32>) -> Option<usize> {
    code_of(style, style.version(), index, tempo)
        .ok()
        .and_then(|(_, code)| tresi_rhythm::model_of(&code))
}

/// Ce que risque la boucle numéro `index` à l'oreille, et ses erreurs connues.
pub fn risk(style: Style, index: u64, tempo: Option<u32>) -> Result<(u32, Vec<String>), String> {
    let (_, rhythm) = loop_of(style, index, tempo)?;
    Ok((
        tresi_rhythm::critic::risk(&rhythm),
        tresi_rhythm::critic::issues(&rhythm),
    ))
}

/// La couche de basse à la hauteur que la rythmique lui donne, sans mélodie ni accords ; rien si la boucle n'a pas de
/// basse.
fn bass(rhythm: &Rhythm) -> Result<Option<Layer>, String> {
    let hits = rhythm.track(TrackKey::Bass808).unwrap_or_default();
    let notes: Option<Vec<LayerNote>> = hits.iter().map(layer_note).collect();
    let notes = notes.ok_or("une note de basse sort du clavier MIDI")?;
    if notes.is_empty() {
        return Ok(None);
    }
    Layer::new(rhythm.groove, Role::Bass, notes)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Un coup de basse de la rythmique, à sa hauteur réelle ; rien s'il sort du clavier MIDI.
fn layer_note(hit: &Note) -> Option<LayerNote> {
    let pitch = |midi: i32| Pitch::from_i32(midi + SAMPLE_TO_PITCH);
    Some(LayerNote {
        start: hit.start_tick,
        length: hit.duration_ticks,
        pitch: pitch(hit.midi)?,
        velocity: hit.velocity,
        glide_from: match hit.glide_from {
            Some(from) => Some(pitch(from)?),
            None => None,
        },
    })
}

/// Écrit la boucle numéro `index` dans `folder` et rend son chemin.
pub fn write(style: Style, index: u64, folder: &Path, tempo: Option<u32>) -> Result<PathBuf, String> {
    let (code, rhythm) = loop_of(style, index, tempo)?;
    let name = format!(
        "{}-{:02}-{}bpm-e{}-{}",
        style.id(),
        index + 1,
        rhythm.tempo,
        rhythm.energy,
        tracks::key_name(u64::from(rhythm.key))
    );
    let dir = folder.join(name);
    export(&rhythm, &dir)?;
    let path = dir.join("code.txt");
    std::fs::write(&path, format!("{code}\n")).map_err(|e| format!("{} : {e}", path.display()))?;
    Ok(dir)
}

/// Écrit la batterie et la basse d'une boucle dans `dir` : `complet.mid`, puis un fichier par instrument.
pub fn export(rhythm: &Rhythm, dir: &Path) -> Result<(), String> {
    let mut all = tracks::drums(rhythm);
    if let Some(layer) = bass(rhythm)? {
        all.push(tracks::bass(rhythm, &layer, SLIDE));
    }
    let fail = |path: &Path, e: std::io::Error| format!("{} : {e}", path.display());
    std::fs::create_dir_all(dir).map_err(|e| fail(dir, e))?;
    let complete = dir.join("complet.mid");
    std::fs::write(&complete, midi::file(rhythm.tempo, &all)).map_err(|e| fail(&complete, e))?;
    for (i, track) in all.iter().enumerate() {
        let path = dir.join(format!("{:02}-{}.mid", i + 1, track.name));
        std::fs::write(&path, midi::single(rhythm.tempo, track)).map_err(|e| fail(&path, e))?;
    }
    Ok(())
}

/// Le tableau des styles du catalogue pour `docs/ARCHITECTURE.md` : une ligne par style, avec son état.
pub fn rows() -> String {
    let mut out = String::new();
    for style in Style::ALL {
        let Style::World(w) = style else { continue };
        let m = w.meta();
        let t = m.tempo;
        let _ = writeln!(
            out,
            "| {} | {} : moteur commun, famille {}, `{}-{}-…`, {} à {} BPM ({} par défaut) ; {} | arrangement ; sons | `{}` |",
            m.label,
            m.validated_on.map_or_else(
                || "**BÊTA** (**PAS FINIE**)".to_owned(),
                |d| format!("**finie** le {d}")
            ),
            m.family,
            m.id,
            style.version(),
            t.min,
            t.max,
            t.default,
            m.missing,
            m.doc
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{SLIDE, bass, loop_of, write};
    use crate::midi::MidiNote;
    use crate::tracks;
    use tresi_melody::play::GRACE_TICKS;
    use tresi_rhythm::{Note, Style, TrackKey};

    #[test]
    fn every_catalogue_style_writes_its_drums() {
        let folder = std::env::temp_dir().join(format!("tresi-batterie-{}", std::process::id()));
        for style in Style::ALL.into_iter().filter(|s| matches!(s, Style::World(_))) {
            let dir = write(style, 0, &folder, None).expect("boucle");
            assert!(dir.join("complet.mid").is_file() && dir.join("code.txt").is_file());
        }
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// Vrai si la hauteur d'où `hit` glisse sonne encore quand sa propre hauteur commence, au plus [`GRACE_TICKS`]
    /// après le coup : c'est ce chevauchement qu'un canal en mono avec portamento joue en glissé.
    fn slides(hit: &Note, from: i32, notes: &[MidiNote]) -> bool {
        let at = |n: &MidiNote, midi: i32| i32::from(n.pitch) == midi;
        notes
            .iter()
            .filter(|n| at(n, hit.midi) && (hit.start_tick..=hit.start_tick + GRACE_TICKS).contains(&n.start))
            .any(|n| {
                let under = |p: &MidiNote| at(p, from) && p.start < n.start && p.start + p.length > n.start;
                notes.iter().any(under)
            })
    }

    /// Chaque glissé de la batterie seule s'entend, même après un silence.
    #[test]
    fn every_glide_overlaps_the_pitch_it_slides_from() {
        let (mut glides, mut after_silence) = (0, 0);
        for style in Style::ALL.into_iter().filter(|s| matches!(s, Style::World(_))) {
            for index in 0..6 {
                let (code, rhythm) = loop_of(style, index, None).expect("boucle");
                let Some(layer) = bass(&rhythm).expect("basse") else {
                    continue;
                };
                let track = tracks::bass(&rhythm, &layer, SLIDE);
                let hits = rhythm.track(TrackKey::Bass808).expect("basse");
                for (i, hit) in hits.iter().enumerate() {
                    let Some(from) = hit
                        .glide_from
                        .filter(|&f| f != hit.midi && hit.duration_ticks > GRACE_TICKS)
                    else {
                        continue;
                    };
                    assert!(slides(hit, from, &track.notes), "{code} : coup {i} sans glissé");
                    glides += 1;
                    let silent = i == 0 || hits[i - 1].start_tick + hits[i - 1].duration_ticks < hit.start_tick;
                    after_silence += u32::from(silent);
                }
            }
        }
        assert!(
            glides > 50 && after_silence > 10,
            "{glides} glissés, {after_silence} après un silence"
        );
    }
}
