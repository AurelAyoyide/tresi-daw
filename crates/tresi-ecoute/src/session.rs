//! Une boucle complète : la batterie de la rythmique, puis l'harmonie, la basse et la mélodie sur le même groove.

use std::path::{Path, PathBuf};

use tresi_core::rng::Seed;
use tresi_harmony::plan;
use tresi_melody::bass::shared_bass;
use tresi_melody::ensemble::ensemble;
use tresi_melody::lead::lead;
use tresi_melody::support::Ctx;
use tresi_rhythm::{Style as RhythmStyle, generate, parse_code};
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;
use tresi_theory::pitch::PitchClass;

use crate::{midi, tracks};

/// Les Énergies essayées, l'une après l'autre.
const ENERGIES: [u32; 3] = [30, 50, 80];

fn rhythm_style(id: StyleId) -> RhythmStyle {
    match id {
        StyleId::Drill => RhythmStyle::Drill,
        StyleId::BoomBap => RhythmStyle::BoomBap,
        StyleId::Trap => RhythmStyle::Trap,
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

/// Écrit la boucle numéro `index` du style `id` dans `folder` et rend son chemin.
pub fn write(id: StyleId, index: u64, folder: &Path) -> Result<PathBuf, String> {
    let style = id.style();
    let rhythm_style = rhythm_style(id);
    let versions = rhythm_style.accepted_versions();
    let version = versions[usize::try_from(index).map_err(|e| e.to_string())? % versions.len()];
    let energy = ENERGIES[usize::try_from(index % 3).map_err(|e| e.to_string())?];
    let seed = 1_000 + index * 7_919;
    let key = (index * 5) % 12;
    let tempo = style.groove.default_tempo;
    let code = format!("{}-{version}-{seed}-{tempo}-{energy}-{key}", rhythm_style.id());
    let rhythm = generate(&parse_code(&code).map_err(|e| format!("{code} : {e}"))?);
    let request = request(style.name, seed, key, energy)?;
    let harmony = plan(style, &request, rhythm.groove).map_err(|e| e.to_string())?;
    let bass = shared_bass(&rhythm, &harmony.harmony).map_err(|e| e.to_string())?;
    let melody =
        lead(style, &request, rhythm.groove, &harmony.harmony, harmony.melody_scale).map_err(|e| e.to_string())?;
    let cx = Ctx {
        style,
        request: &request,
        groove: rhythm.groove,
        harmony: &harmony.harmony,
        melody_scale: harmony.melody_scale,
    };
    let layers = ensemble(&cx, &melody).map_err(|e| e.to_string())?;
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
    let all = tracks::all(p.rhythm, p.bass, p.lead, p.layers, p.play);
    let complete = dir.join("complet.mid");
    std::fs::write(&complete, midi::file(tempo, &all)).map_err(|e| fail(&complete, e))?;
    for (i, track) in all.iter().enumerate() {
        let path = dir.join(format!("{:02}-{}.mid", i + 1, track.name));
        std::fs::write(&path, midi::single(tempo, track)).map_err(|e| fail(&path, e))?;
    }
    Ok(dir.to_path_buf())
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

    /// La 808 de la drill et de la trap glisse (son amplitude de 12 demi-tons est écrite) ; la mélodie reste droite.
    #[test]
    fn the_808_glides_and_the_melody_stays_straight() {
        let folder = std::env::temp_dir().join("tresi-ecoute-glisse");
        let _ = std::fs::remove_dir_all(&folder);
        for id in [StyleId::Drill, StyleId::Trap] {
            let mut glided = 0;
            for index in 0..6 {
                let dir = write(id, index, &folder).expect("boucle");
                for file in std::fs::read_dir(&dir)
                    .expect("dossier")
                    .map(|e| e.expect("fichier").path())
                {
                    let (name, bytes) = (file.display().to_string(), std::fs::read(&file).expect("fichier"));
                    let range = bytes.windows(3).any(|w| w[0] & 0xf0 == 0xb0 && w[1] == 6 && w[2] == 12);
                    if name.ends_with("808.mid") {
                        glided += usize::from(range);
                    } else if name.ends_with("melodie.mid") {
                        assert!(
                            !bytes.windows(2).any(|w| w[0] & 0xf0 == 0xb0 && w[1] == 6),
                            "{name} : droite"
                        );
                    }
                }
            }
            assert!(
                glided >= 1,
                "{} : la 808 glisse dans {glided} boucles sur 6",
                id.style().name
            );
        }
    }
}
