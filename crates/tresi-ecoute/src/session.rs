//! Une boucle complète : la batterie de la rythmique, puis l'harmonie, la basse et la mélodie sur le même groove.

use std::path::{Path, PathBuf};

use tresi_core::rng::Seed;
use tresi_harmony::plan;
use tresi_melody::bass::shared_bass;
use tresi_melody::ensemble::ensemble;
use tresi_melody::lead::lead;
use tresi_melody::support::Ctx;
use tresi_rhythm::{Style as RhythmStyle, generate, parse_code};
use tresi_session::layer::Layer;
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;
use tresi_theory::pitch::PitchClass;

use crate::{midi, tracks};

/// Les Énergies essayées, l'une après l'autre.
const ENERGIES: [u32; 3] = [30, 50, 80];

fn rhythm_style(id: StyleId) -> RhythmStyle {
    match id {
        StyleId::UkDrill => RhythmStyle::UkDrill,
        StyleId::BoomBap => RhythmStyle::BoomBap,
        StyleId::Trap => RhythmStyle::Trap,
        StyleId::HoodTrap => RhythmStyle::HoodTrap,
        StyleId::SuperTrap => RhythmStyle::SuperTrap,
        StyleId::Rage => RhythmStyle::Rage,
    }
}

/// La demande d'une boucle d'écoute : accords automatiques, ambiance moyenne.
fn request(style: &str, seed: u64, key: u64, energy: u32) -> Result<Request, String> {
    Ok(Request {
        style: StyleName::new(style).map_err(|e| e.to_string())?,
        seed: Seed::new(seed).ok_or("graine nulle")?,
        key: PitchClass::new(u8::try_from(key).map_err(|e| e.to_string())?),
        energy: Amount::new(energy).map_err(|e| e.to_string())?,
        ambiance: Amount::MIDDLE,
        start: StartFrom::Melody,
        chords: ChordSource::Automatic,
    })
}

/// La batterie du style `id`, jouée par la version actuelle de son moteur : c'est elle qu'on écoute (les anciennes
/// sont gardées par les tests).
fn drums(id: StyleId, seed: u64, tempo: u32, energy: u32, key: u64) -> Result<tresi_rhythm::Rhythm, String> {
    let rhythm_style = rhythm_style(id);
    let code = format!(
        "{}-{}-{seed}-{tempo}-{energy}-{key}",
        rhythm_style.id(),
        rhythm_style.version()
    );
    Ok(generate(&parse_code(&code).map_err(|e| format!("{code} : {e}"))?))
}

/// Écrit la boucle numéro `index` du style `id` dans `folder` et rend son chemin.
pub fn write(id: StyleId, index: u64, folder: &Path) -> Result<PathBuf, String> {
    let style = id.style();
    let energy = ENERGIES[usize::try_from(index % 3).map_err(|e| e.to_string())?];
    let (seed, key, tempo) = (1_000 + index * 7_919, (index * 5) % 12, style.groove.default_tempo);
    let rhythm = drums(id, seed, tempo, energy, key)?;
    let request = request(style.name, seed, key, energy)?;
    let harmony = plan(style, &request, rhythm.groove).map_err(|e| e.to_string())?;
    let bass = shared_bass(&rhythm, &harmony.harmony).map_err(|e| e.to_string())?;
    let (melody, layers) = tunes(style, &request, &rhythm, &harmony)?;
    let name = format!(
        "{}-{:02}-{}-e{energy}-{}",
        style.name,
        index + 1,
        harmony.progression.unwrap_or("manuel"),
        tracks::key_name(key)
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

/// La mélodie principale, qui entend la batterie de `rhythm`, et les couches qui l'accompagnent.
fn tunes(
    style: &tresi_style::Style,
    request: &Request,
    rhythm: &tresi_rhythm::Rhythm,
    harmony: &tresi_harmony::HarmonyPlan,
) -> Result<(Layer, Vec<Layer>), String> {
    let (groove, scale) = (rhythm.groove, harmony.melody_scale);
    let melody = lead(style, request, groove, &rhythm.drums(), &harmony.harmony, scale).map_err(|e| e.to_string())?;
    let cx = Ctx {
        style,
        request,
        groove,
        harmony: &harmony.harmony,
        melody_scale: scale,
    };
    let layers = ensemble(&cx, &melody).map_err(|e| e.to_string())?;
    Ok((melody, layers))
}

/// Les couches d'une boucle.
struct Parts<'a> {
    rhythm: &'a tresi_rhythm::Rhythm,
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
            let dir = write(id, 0, &folder).expect("boucle");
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
        let dir = write(StyleId::Trap, 1, &folder).expect("boucle");
        std::fs::write(dir.join("99-ancienne.mid"), b"MThd").expect("vieux fichier");
        std::fs::write(dir.join("notes.txt"), b"garde-moi").expect("note");
        assert_eq!(write(StyleId::Trap, 1, &folder).expect("boucle"), dir);
        assert!(!dir.join("99-ancienne.mid").exists(), "le vieux MIDI part");
        assert!(dir.join("notes.txt").exists(), "un fichier qui n'est pas un MIDI reste");
        assert!(dir.join("complet.mid").exists());
    }
}
