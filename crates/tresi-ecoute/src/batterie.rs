//! La batterie seule d'un style du catalogue (`tresi_rhythm::world`), sans mélodie : la mélodie est mise de côté,
//! et ces styles n'ont pas encore de fiche de mélodie. Une boucle donne `complet.mid` (batterie et basse) et un
//! fichier par instrument, comme les boucles complètes.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use tresi_core::time::GLIDE_TICKS;
use tresi_rhythm::{Rhythm, RhythmCode, Style, generate, parse_code};

use crate::midi::{self, MidiNote, Track};
use crate::tracks;

/// Les Énergies essayées, l'une après l'autre.
const ENERGIES: [u32; 3] = [30, 50, 80];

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

/// La basse en notes MIDI : une note qui glisse vers la suivante se prolonge sous elle, comme dans FL Studio
/// (canal en mono, Porta coché).
fn bass(rhythm: &Rhythm) -> Option<Track> {
    let notes = rhythm.track(tresi_rhythm::TrackKey::Bass808)?;
    let midi: Vec<MidiNote> = notes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let glides = notes.get(i + 1).is_some_and(|m| m.glide_from.is_some());
            let length = if glides {
                n.duration_ticks + GLIDE_TICKS
            } else {
                n.duration_ticks
            };
            MidiNote {
                start: n.start_tick,
                length,
                pitch: u8::try_from(n.midi.clamp(0, 127)).unwrap_or(48),
                velocity: n.velocity,
            }
        })
        .collect();
    (!midi.is_empty()).then(|| Track {
        name: tracks::low(rhythm.style).into(),
        channel: 1,
        program: Some(38),
        notes: midi,
        bends: Vec::new(),
        bend_range: 2,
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
    all.extend(bass(rhythm));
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
    use super::write;
    use tresi_rhythm::Style;

    #[test]
    fn every_catalogue_style_writes_its_drums() {
        let folder = std::env::temp_dir().join(format!("tresi-batterie-{}", std::process::id()));
        for style in Style::ALL.into_iter().filter(|s| matches!(s, Style::World(_))) {
            let dir = write(style, 0, &folder, None).expect("boucle");
            assert!(dir.join("complet.mid").is_file() && dir.join("code.txt").is_file());
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
}
