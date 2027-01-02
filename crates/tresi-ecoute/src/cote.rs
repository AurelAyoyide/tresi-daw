//! L'écoute côte à côte : plusieurs versions d'un style, sur les mêmes graines, tempos, énergies et tonalités, sous des
//! noms clairs. Sert à comparer une nouvelle version avec la version validée, ou une basse avec et sans glissés.

use std::path::Path;
use std::process::ExitCode;

use tresi_rhythm::{Style, generate};

use crate::batterie::{code_of, export};

/// Lit `trap:7:9` : un style et au moins deux versions différentes qu'il sait jouer.
pub fn read(text: &str) -> Option<(Style, Vec<u32>)> {
    let mut parts = text.split(':');
    let style = Style::from_prefix(parts.next()?)?;
    let mut versions = Vec::new();
    for part in parts {
        let version = part.parse().ok().filter(|v| !versions.contains(v))?;
        versions.push(version);
    }
    let known = versions.iter().all(|v| style.accepted_versions().contains(v));
    (known && versions.len() >= 2).then_some((style, versions))
}

/// Écrit `loops` boucles de chaque version dans `folder/<style>`, qui doit être nouveau ou vide. Rend leur nombre.
fn write(style: Style, versions: &[u32], loops: u64, folder: &Path) -> Result<usize, String> {
    let folder = folder.join(style.id());
    if std::fs::read_dir(&folder).is_ok_and(|mut d| d.next().is_some()) {
        return Err(format!("{} n'est pas vide : rien n'est effacé", folder.display()));
    }
    let mut many = 0;
    for index in 0..loops {
        for &version in versions {
            let (text, code) = code_of(style, version, index, None)?;
            let dir = folder.join(format!("{:02}-version-{version}", index + 1));
            export(&generate(&code), &dir)?;
            let path = dir.join("code.txt");
            std::fs::write(&path, format!("{text}\n")).map_err(|e| format!("{} : {e}", path.display()))?;
            many += 1;
        }
    }
    Ok(many)
}

/// L'écoute côte à côte.
pub fn run(folder: &Path, loops: u64, text: &str) -> ExitCode {
    let Some((style, versions)) = read(text) else {
        eprintln!("attendu : cote:<style>:<version>:<version>…");
        return ExitCode::FAILURE;
    };
    match write(style, &versions, loops, folder) {
        Ok(many) => {
            println!("{many} boucles dans {}", folder.join(style.id()).display());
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
    use super::{read, write};

    #[test]
    fn only_different_known_versions_are_compared() {
        assert!(read("trap:7:9").is_some() && read("memphis:3:4:5").is_some());
        for wrong in ["trap:7", "trap:7:7", "trap:7:8", "trap:7:x", "inconnu:1:2"] {
            assert!(read(wrong).is_none(), "{wrong}");
        }
    }

    #[test]
    fn each_version_plays_the_same_loops_under_its_name() {
        let root = std::env::temp_dir().join(format!("tresi-cote-{}", std::process::id()));
        let (style, versions) = read("memphis:3:5").expect("memphis");
        assert_eq!(write(style, &versions, 2, &root), Ok(4));
        let code =
            |name: &str| std::fs::read_to_string(root.join("memphis").join(name).join("code.txt")).expect("code");
        let (old, new) = (code("02-version-3"), code("02-version-5"));
        assert_eq!(old.strip_prefix("memphis-3-"), new.strip_prefix("memphis-5-"));
        assert!(write(style, &versions, 2, &root).is_err_and(|e| e.contains("n'est pas vide")));
        let _ = std::fs::remove_dir_all(&root);
    }
}
