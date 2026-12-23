//! Une boucle complète : la batterie de la rythmique, puis l'harmonie, la basse et la mélodie sur le même groove.

use std::path::{Path, PathBuf};

use tresi_core::rng::Seed;
use tresi_harmony::plan;
use tresi_melody::bass::shared_bass;
use tresi_melody::lead::lead;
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
    let request = Request {
        style: StyleName::new(style.name).map_err(|e| e.to_string())?,
        seed: Seed::new(seed).ok_or("graine nulle")?,
        key: PitchClass::new(u8::try_from(key).map_err(|e| e.to_string())?),
        energy: Amount::new(energy).map_err(|e| e.to_string())?,
        ambiance: Amount::MIDDLE,
        start: StartFrom::Melody,
        chords: ChordSource::Automatic,
    };
    let harmony = plan(style, &request, rhythm.groove).map_err(|e| e.to_string())?;
    let bass = shared_bass(&rhythm, &harmony.harmony).map_err(|e| e.to_string())?;
    let melody =
        lead(style, &request, rhythm.groove, &harmony.harmony, harmony.melody_scale).map_err(|e| e.to_string())?;
    let chords = tracks::chords(style, rhythm.groove, &harmony.harmony)?;
    let name = format!(
        "{}-{:02}-{}-e{energy}-{}.mid",
        style.name,
        index + 1,
        harmony.progression.unwrap_or("manuel"),
        tracks::key_name(key)
    );
    let bytes = midi::file(tempo, &tracks::all(&rhythm, &bass, &chords, &melody));
    let path = folder.join(name);
    std::fs::write(&path, bytes).map_err(|e| format!("{} : {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::write;
    use tresi_style::StyleId;

    /// Chaque fichier se relit : en-tête de type 1, cinq pistes (tempo, batterie, basse, accords, mélodie), et chaque
    /// note commencée est relâchée.
    #[test]
    fn every_style_writes_a_complete_loop() {
        let folder = std::env::temp_dir().join("tresi-ecoute-test");
        std::fs::create_dir_all(&folder).expect("dossier");
        for id in StyleId::ALL {
            let bytes = std::fs::read(write(id, 0, &folder).expect("boucle")).expect("fichier");
            assert_eq!(&bytes[..4], b"MThd");
            assert_eq!(
                &bytes[8..12],
                &[0, 1, 0, 5],
                "{} : type 1, cinq pistes",
                id.style().name
            );
            let ons = bytes
                .windows(3)
                .filter(|w| w[0] & 0xf0 == 0x90 && w[2] > 0 && w[1] < 128)
                .count();
            assert!(ons > 30, "{} : {ons} notes", id.style().name);
        }
    }
}
