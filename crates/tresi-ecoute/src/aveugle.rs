//! L'écoute à l'aveugle : deux versions d'un style, sur les mêmes graines, tempos, énergies et tonalités, mêlées sous des
//! noms neutres. Le corrigé va dans un fichier à part, hors du dossier d'écoute.

use std::fmt::Write as _;
use std::path::Path;
use std::process::ExitCode;

use tresi_core::rng::{Rng, Seed};
use tresi_rhythm::{Style, generate};

use crate::batterie::{code_of, export};
use crate::cote;

/// Ce qu'on compare.
pub struct Blind {
    style: Style,
    versions: [u32; 2],
}

impl Blind {
    /// Lit `trap:7:9` : un style et deux versions qu'il sait jouer.
    pub fn read(text: &str) -> Option<Self> {
        let (style, versions) = cote::read(text)?;
        let versions = versions.try_into().ok()?;
        Some(Self { style, versions })
    }
}

/// Les codes des `pairs` paires, mêlés. Les boucles sont les premières de la série : rien n'est trié ni choisi.
fn mixed(blind: &Blind, pairs: u64) -> Result<Vec<String>, String> {
    let mut codes = Vec::new();
    for index in 0..pairs {
        for version in blind.versions {
            codes.push(code_of(blind.style, version, index, None)?.0);
        }
    }
    let salt = u64::from(blind.versions[0]) * 1_009 + u64::from(blind.versions[1]);
    let mut rng = Rng::new(Seed::new(salt * 7_919 + pairs).ok_or("graine du mélange")?);
    for last in (1..codes.len()).rev() {
        let other = rng.next_u32() % u32::try_from(last + 1).map_err(|e| e.to_string())?;
        codes.swap(last, usize::try_from(other).map_err(|e| e.to_string())?);
    }
    Ok(codes)
}

/// Écrit les boucles dans `folder`, qui doit être nouveau ou vide, et le corrigé dans `key`.
pub fn write(blind: &Blind, pairs: u64, folder: &Path, key: &Path) -> Result<usize, String> {
    if key.starts_with(folder) {
        return Err("le corrigé ne peut pas être dans le dossier d'écoute".into());
    }
    if std::fs::read_dir(folder).is_ok_and(|mut d| d.next().is_some()) {
        return Err(format!("{} n'est pas vide : rien n'est effacé", folder.display()));
    }
    let codes = mixed(blind, pairs)?;
    let mut answers = String::new();
    for (i, text) in codes.iter().enumerate() {
        let name = format!("boucle-{:02}", i + 1);
        let code = tresi_rhythm::parse_code(text).map_err(|e| format!("{text} : {e}"))?;
        export(&generate(&code), &folder.join(&name))?;
        let _ = writeln!(answers, "{name} : {text}");
    }
    std::fs::write(key, answers).map_err(|e| format!("{} : {e}", key.display()))?;
    Ok(codes.len())
}

/// Compare des versions si `name` le demande : `aveugle:…` (puis le fichier du corrigé) ou `cote:…`.
pub fn compare(
    folder: &Path,
    loops: u64,
    name: Option<&str>,
    rest: &mut impl Iterator<Item = String>,
) -> Option<ExitCode> {
    if let Some(text) = name?.strip_prefix("cote:") {
        return Some(cote::run(folder, loops, text));
    }
    let versions = name?.strip_prefix("aveugle:")?;
    Some(run(folder, loops, versions, rest.next().as_deref()))
}

/// L'écoute à l'aveugle de deux versions.
fn run(folder: &Path, pairs: u64, versions: &str, key: Option<&str>) -> ExitCode {
    let (Some(blind), Some(key)) = (Blind::read(versions), key) else {
        eprintln!("attendu : aveugle:<style>:<version>:<version>, puis le fichier du corrigé");
        return ExitCode::FAILURE;
    };
    match write(&blind, pairs, folder, Path::new(key)) {
        Ok(many) => {
            println!("{many} boucles dans {}", folder.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Blind, mixed, write};

    #[test]
    fn only_known_versions_are_compared() {
        assert!(Blind::read("trap:7:9").is_some() && Blind::read("memphis:3:5").is_some());
        assert!(Blind::read("trap:7:8").is_none() && Blind::read("trap:7").is_none());
    }

    #[test]
    fn both_versions_play_the_same_seeds_in_a_mixed_order() {
        let codes = mixed(&Blind::read("trap:7:9").expect("trap"), 8).expect("codes");
        let of = |version: &str| {
            let mut rest: Vec<&str> = codes.iter().filter_map(|c| c.strip_prefix(version)).collect();
            rest.sort_unstable();
            rest
        };
        assert_eq!(of("trap-7-"), of("trap-9-"));
        assert_eq!(of("trap-7-").len(), 8);
        let halves = codes[..8].iter().filter(|c| c.starts_with("trap-7-")).count();
        assert!((1..8).contains(&halves), "l'ordre ne mélange rien : {codes:?}");
    }

    #[test]
    fn the_names_tell_nothing_and_nothing_is_erased() {
        let base = std::env::temp_dir().join(format!("tresi-aveugle-{}", std::process::id()));
        let (folder, key) = (base.join("ecoute"), base.join("corrige.txt"));
        let blind = Blind::read("memphis:3:5").expect("memphis");
        assert_eq!(write(&blind, 2, &folder, &key), Ok(4));
        assert!(folder.join("boucle-04").join("complet.mid").is_file());
        assert!(!folder.join("boucle-04").join("code.txt").exists());
        assert_eq!(std::fs::read_to_string(&key).expect("corrigé").lines().count(), 4);
        assert!(write(&blind, 2, &folder, &key).is_err_and(|e| e.contains("n'est pas vide")));
        assert!(write(&blind, 2, &folder, &folder.join("corrige.txt")).is_err());
        let _ = std::fs::remove_dir_all(&base);
    }
}
