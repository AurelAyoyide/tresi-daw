//! Les échantillons : le dossier `Packs` de FL Studio, les WAV d'un genre de son, et un WAV lu en mono.

use std::path::{Path, PathBuf};

use crate::kind::Kind;

/// Un échantillon lu : mono, à sa fréquence, et la note sur laquelle il est accordé : celle que dit son nom, sinon
/// celle qu'on mesure sur le son, sinon do 5.
#[derive(Clone, Debug)]
pub struct Sample {
    pub name: String,
    pub data: Vec<f64>,
    pub rate: u32,
    pub root: u8,
}

/// Le dossier `Packs` de FL Studio : `TRESI_PACKS` s'il est donné, sinon la version la plus récente installée.
pub fn find_packs() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("TRESI_PACKS") {
        return Some(PathBuf::from(dir));
    }
    let base = Path::new(r"C:\Program Files\Image-Line");
    let mut found: Vec<PathBuf> = std::fs::read_dir(base)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path().join("Data").join("Patches").join("Packs"))
        .filter(|p| p.is_dir())
        .collect();
    found.sort();
    found.pop()
}

/// Les WAV lisibles d'un genre de son : ceux du premier dossier qui en a, triés par nom.
pub fn files(packs: &Path, kind: Kind, boom_bap: bool) -> Vec<PathBuf> {
    for folder in kind.folders(boom_bap) {
        let (folder, word) = folder.split_once('#').unwrap_or((folder, ""));
        let mut out = Vec::new();
        wavs(&packs.join(folder), &mut out);
        out.retain(|p| readable(p) && named(p, word));
        if !out.is_empty() {
            out.sort();
            return out;
        }
    }
    Vec::new()
}

/// Vrai si le nom du fichier contient `word` (sans tenir compte des majuscules) ; un mot vide va à tous.
fn named(path: &Path, word: &str) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().to_lowercase().contains(&word.to_lowercase()))
}

pub fn wavs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for path in entries.filter_map(Result::ok).map(|e| e.path()) {
        if path.is_dir() {
            wavs(&path, out);
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav")) {
            out.push(path);
        }
    }
}

/// Lit un WAV en mono (la moyenne des canaux), de -1 à 1 : PCM ou compressé en Ogg Vorbis comme ceux de FL Studio.
/// La note d'une 808 vient de son nom, sinon de sa mesure, sinon do 5.
pub fn load(path: &Path) -> Result<Sample, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{} : {e}", path.display()))?;
    let (data, rate) = if crate::vorbis::is_vorbis(&bytes) {
        crate::vorbis::decode(&bytes)
    } else {
        pcm(&bytes)
    }
    .map_err(|e| format!("{} : {e}", path.display()))?;
    let name = path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let root = named_root(&name)
        .or_else(|| crate::pitch::root(&data, rate))
        .unwrap_or(60);
    Ok(Sample { name, data, rate, root })
}

/// Un WAV PCM (entiers ou flottants) en mono, et sa fréquence.
fn pcm(bytes: &[u8]) -> Result<(Vec<f64>, u32), String> {
    let mut reader = hound::WavReader::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let spec = reader.spec();
    let raw: Vec<f64> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().filter_map(Result::ok).map(f64::from).collect(),
        hound::SampleFormat::Int => {
            let full = f64::from(1u32 << (spec.bits_per_sample.clamp(8, 32) - 1));
            reader
                .samples::<i32>()
                .filter_map(Result::ok)
                .map(|s| f64::from(s) / full)
                .collect()
        }
    };
    let channels = usize::from(spec.channels.max(1));
    let scale = 1.0 / f64::from(spec.channels.max(1));
    Ok((
        raw.chunks(channels)
            .map(|frame| frame.iter().sum::<f64>() * scale)
            .collect(),
        spec.sample_rate,
    ))
}

/// Vrai si le fichier se lit : un WAV PCM, ou un WAV compressé en Ogg Vorbis.
fn readable(path: &Path) -> bool {
    hound::WavReader::open(path).is_ok() || std::fs::read(path).is_ok_and(|bytes| crate::vorbis::is_vorbis(&bytes))
}

/// La note d'accord d'un échantillon d'après son nom (« 808 Boom (F#) », « `Bass_G_` », « 808 - Am ») : la note la plus
/// proche du do 5, si le nom en dit une.
pub fn named_root(name: &str) -> Option<u8> {
    let chars: Vec<char> = name.chars().collect();
    let mut found = None;
    for (i, &c) in chars.iter().enumerate() {
        let before = i == 0 || !chars[i - 1].is_alphanumeric();
        let Some(pc) = "C D EF G A B".find(c) else { continue };
        if !before {
            continue;
        }
        let mut j = i + 1;
        let mut pc = i32::try_from(pc).unwrap_or_default();
        match chars.get(j) {
            Some('#') => (pc, j) = (pc + 1, j + 1),
            Some('b') => (pc, j) = (pc - 1, j + 1),
            _ => {}
        }
        while chars.get(j).is_some_and(|c| *c == 'm' || *c == 'i' || *c == 'n') {
            j += 1;
        }
        if chars.get(j).is_none_or(|c| !c.is_alphanumeric()) {
            found = Some(pc.rem_euclid(12));
        }
    }
    let pc = found?;
    u8::try_from(if pc <= 5 { 60 + pc } else { 48 + pc }).ok()
}

#[cfg(test)]
mod tests {
    use super::named_root;

    #[test]
    fn a_sample_name_can_tell_its_key() {
        assert_eq!(named_root("808 Boom (F#)"), Some(54));
        assert_eq!(named_root("Bass_G_hard"), Some(55));
        assert_eq!(named_root("808 - Am"), Some(57));
        assert_eq!(named_root("808 Db long"), Some(61));
        assert_eq!(named_root("Kick Big"), None);
        assert_eq!(named_root("Dark 808"), None, "« Dark » n'est pas un ré");
        assert_eq!(named_root("808 - Amen"), None, "« Amen » n'est pas un la");
    }
}
