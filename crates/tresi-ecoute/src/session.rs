//! Une boucle complète : la batterie de la rythmique, puis l'harmonie, la basse et la mélodie sur le même groove.

use std::path::{Path, PathBuf};

use tresi_core::rng::Seed;
use tresi_harmony::plan;
use tresi_melody::bass::shared_bass;
use tresi_melody::duo::pair;
use tresi_melody::ensemble::ensemble;
use tresi_melody::support::Ctx;
use tresi_rhythm::{Rhythm, RhythmCode, Style as RhythmStyle, generate, parse_code};
use tresi_session::layer::Layer;
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;
use tresi_theory::pitch::PitchClass;

use crate::{midi, tracks};

/// Les Énergies essayées, l'une après l'autre.
const ENERGIES: [u32; 3] = [30, 50, 80];

/// La rythmique du style `id` : celle de même préfixe de code (`drill` pour la UK drill, le préfixe d'avant les
/// sous-genres).
fn rhythm_style(id: StyleId) -> Result<RhythmStyle, String> {
    let prefix = if id == StyleId::UkDrill {
        "drill"
    } else {
        id.style().name
    };
    RhythmStyle::from_prefix(prefix).ok_or_else(|| format!("{prefix} : aucune rythmique"))
}

/// La demande d'une boucle d'écoute, dans l'ordre `start` : accords automatiques, ambiance moyenne.
fn request(style: &str, seed: u64, key: u64, energy: u32, start: StartFrom) -> Result<Request, String> {
    Ok(Request {
        style: StyleName::new(style).map_err(|e| e.to_string())?,
        seed: Seed::new(seed).ok_or("graine nulle")?,
        key: PitchClass::new(u8::try_from(key).map_err(|e| e.to_string())?),
        energy: Amount::new(energy).map_err(|e| e.to_string())?,
        ambiance: Amount::MIDDLE,
        start,
        chords: ChordSource::Automatic,
    })
}

/// Le code de rythme du style `id`, pour la version actuelle de son moteur : c'est elle qu'on écoute (les
/// anciennes sont gardées par les tests).
fn code(id: StyleId, seed: u64, tempo: u32, energy: u32, key: u64) -> Result<RhythmCode, String> {
    let rhythm_style = rhythm_style(id)?;
    let text = format!(
        "{}-{}-{seed}-{tempo}-{energy}-{key}",
        rhythm_style.id(),
        rhythm_style.version()
    );
    parse_code(&text).map_err(|e| format!("{text} : {e}"))
}

/// Dans quel ordre s'écrit la boucle numéro `index` : la batterie d'abord pour les boucles impaires (1, 3…), la
/// mélodie d'abord pour les paires ; et le mot qui le dit dans le nom de la boucle.
const fn order(index: u64) -> (StartFrom, &'static str) {
    if index.is_multiple_of(2) {
        (StartFrom::Rhythm, "batterie-d-abord")
    } else {
        (StartFrom::Melody, "melodie-d-abord")
    }
}

/// Écrit la boucle numéro `index` du style `id` dans `folder`, au tempo donné (celui du style sinon), et rend son
/// Ce que risque la batterie de la boucle numéro `index` à l'oreille (`tresi_rhythm::critic::risk`), et ses erreurs
/// connues (`critic::issues`, aucune pour un moteur actuel).
pub fn risk(id: StyleId, index: u64, tempo: Option<u32>) -> Result<(u32, Vec<String>), String> {
    let style = id.style();
    let energy = ENERGIES[usize::try_from(index % 3).map_err(|e| e.to_string())?];
    let tempo = tempo.unwrap_or(style.groove.default_tempo);
    let (seed, key) = (1_000 + index * 7_919, (index * 5) % 12);
    let code = code(id, seed, tempo, energy, key)?;
    let (start, _) = order(index);
    let request = request(style.name, seed, key, energy, start)?;
    // La batterie écrite : quand la mélodie part d'abord, la batterie est choisie pour elle, pas celle du code.
    let harmony = plan(style, &request, generate(&code).groove).map_err(|e| e.to_string())?;
    let (rhythm, _, _) = tunes(style, &request, &code, &harmony)?;
    Ok((
        tresi_rhythm::critic::risk(&rhythm),
        tresi_rhythm::critic::issues(&rhythm),
    ))
}

/// chemin.
pub fn write(id: StyleId, index: u64, folder: &Path, tempo: Option<u32>) -> Result<PathBuf, String> {
    let style = id.style();
    let energy = ENERGIES[usize::try_from(index % 3).map_err(|e| e.to_string())?];
    let tempo = tempo.unwrap_or(style.groove.default_tempo);
    let (seed, key) = (1_000 + index * 7_919, (index * 5) % 12);
    let code = code(id, seed, tempo, energy, key)?;
    let (start, said) = order(index);
    let request = request(style.name, seed, key, energy, start)?;
    let harmony = plan(style, &request, generate(&code).groove).map_err(|e| e.to_string())?;
    let (rhythm, melody, layers) = tunes(style, &request, &code, &harmony)?;
    let bass = shared_bass(&rhythm, &harmony.harmony).map_err(|e| e.to_string())?;
    let (progression, key) = (harmony.progression.unwrap_or("manuel"), tracks::key_name(key));
    let name = format!(
        "{}-{:02}-{tempo}bpm-{said}-{progression}-e{energy}-{key}",
        style.name,
        index + 1
    );
    let parts = Parts {
        rhythm: &rhythm,
        bass: &bass,
        layers: &layers,
        play: style.play,
        lead: &melody,
    };
    save(&folder.join(name), tempo, &parts)
}

/// La batterie et la mélodie principale dans l'ordre de `request`, et les couches qui accompagnent la mélodie.
fn tunes(
    style: &tresi_style::Style,
    request: &Request,
    code: &RhythmCode,
    harmony: &tresi_harmony::HarmonyPlan,
) -> Result<(Rhythm, Layer, Vec<Layer>), String> {
    let (rhythm, melody) =
        pair(style, request, code, &harmony.harmony, harmony.melody_scale).map_err(|e| e.to_string())?;
    let cx = Ctx {
        style,
        request,
        groove: rhythm.groove,
        harmony: &harmony.harmony,
        melody_scale: harmony.melody_scale,
    };
    let layers = ensemble(&cx, &melody).map_err(|e| e.to_string())?;
    Ok((rhythm, melody, layers))
}

/// Les couches d'une boucle.
struct Parts<'a> {
    rhythm: &'a Rhythm,
    bass: &'a tresi_session::layer::Layer,
    layers: &'a [tresi_session::layer::Layer],
    play: tresi_style::play::Play,
    lead: &'a tresi_session::layer::Layer,
}

/// Le dossier d'une boucle : `complet.mid` (tout, une piste par instrument), puis un fichier par instrument, prêt à
/// glisser sur un canal d'échantillon (FL Studio…). Mêmes hauteurs partout. Rend le chemin du dossier.
fn save(dir: &Path, tempo: u32, p: &Parts<'_>) -> Result<PathBuf, String> {
    let fail = |path: &Path, e: std::io::Error| format!("{} : {e}", path.display());
    std::fs::create_dir_all(dir).map_err(|e| fail(dir, e))?;
    clear(dir).map_err(|e| fail(dir, e))?;
    let all = tracks::all(p.rhythm, p.bass, p.lead, p.layers, p.play);
    let complete = dir.join("complet.mid");
    std::fs::write(&complete, midi::file(tempo, &all)).map_err(|e| fail(&complete, e))?;
    for (i, track) in all.iter().enumerate() {
        let path = dir.join(format!("{:02}-{}.mid", i + 1, track.name));
        std::fs::write(&path, midi::single(tempo, track)).map_err(|e| fail(&path, e))?;
    }
    Ok(dir.to_path_buf())
}

/// Retire les MIDI d'une écriture précédente : une boucle qui a moins de pistes qu'avant ne doit pas garder un
/// ancien fichier (une piste d'une autre version, glissée par erreur dans FL Studio). Seuls les `.mid` partent.
fn clear(dir: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("mid")) {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::write;
    use tresi_style::StyleId;

    fn tracks_of(bytes: &[u8]) -> u16 {
        assert_eq!(&bytes[..4], b"MThd");
        u16::from_be_bytes([bytes[10], bytes[11]])
    }

    /// Chaque boucle donne un fichier complet (tempo, batterie piste par piste, 808, accords, mélodie) et un fichier
    /// d'une seule piste par instrument, qui porte son tempo.
    #[test]
    fn every_style_writes_a_complete_loop_and_one_file_per_instrument() {
        let folder = std::env::temp_dir().join("tresi-ecoute-test");
        let _ = std::fs::remove_dir_all(&folder);
        for id in StyleId::ALL {
            let dir = write(id, 0, &folder, None).expect("boucle");
            let mut files: Vec<_> = std::fs::read_dir(&dir)
                .expect("dossier")
                .map(|e| e.expect("fichier").path())
                .collect();
            files.sort();
            let complete = std::fs::read(dir.join("complet.mid")).expect("complet");
            assert_eq!(
                usize::from(tracks_of(&complete)),
                files.len(),
                "{} : une piste par fichier, plus le tempo",
                id.style().name
            );
            for file in files.iter().filter(|f| !f.ends_with("complet.mid")) {
                let bytes = std::fs::read(file).expect("fichier");
                assert_eq!(tracks_of(&bytes), 1, "{}", file.display());
                assert!(
                    bytes.windows(3).any(|w| w == [0xff, 0x51, 0x03]),
                    "{} : tempo",
                    file.display()
                );
                assert!(
                    bytes.windows(1).any(|w| w[0] & 0xf0 == 0x90),
                    "{} : des notes",
                    file.display()
                );
            }
        }
    }

    /// Réécrire une boucle retire les MIDI qui ne lui appartiennent plus, et seulement eux.
    #[test]
    fn rewriting_a_loop_drops_stale_midi_files() {
        let folder = std::env::temp_dir().join("tresi-ecoute-stale");
        let _ = std::fs::remove_dir_all(&folder);
        let dir = write(StyleId::Trap, 1, &folder, None).expect("boucle");
        std::fs::write(dir.join("99-ancienne.mid"), b"MThd").expect("vieux fichier");
        std::fs::write(dir.join("notes.txt"), b"garde-moi").expect("note");
        assert_eq!(write(StyleId::Trap, 1, &folder, None).expect("boucle"), dir);
        assert!(!dir.join("99-ancienne.mid").exists(), "le vieux MIDI part");
        assert!(dir.join("notes.txt").exists(), "un fichier qui n'est pas un MIDI reste");
        assert!(dir.join("complet.mid").exists());
    }
}
