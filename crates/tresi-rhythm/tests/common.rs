//! Lecture des sorties de référence (`fixtures/`), partagée par les tests.
// Aide de test, pas une API : chaque test n'en utilise qu'une partie, et une référence absente doit faire échouer.
#![allow(dead_code, missing_docs, clippy::must_use_candidate, clippy::missing_panics_doc)]

use std::path::PathBuf;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// La racine du dépôt (le workspace).
pub fn rust_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Les lignes JSON d'un fichier de références.
pub fn jsonl(path: &PathBuf) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
}

/// SHA-256 en hexadécimal.
pub fn sha256(data: &[u8]) -> String {
    use std::fmt::Write;
    Sha256::digest(data)
        .iter()
        .fold(String::with_capacity(64), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

/// Un champ texte d'une ligne de références.
pub fn text<'a>(line: &'a Value, key: &str) -> &'a str {
    line[key]
        .as_str()
        .unwrap_or_else(|| panic!("champ {key} absent : {line}"))
}

/// Ce que le rap UK underground garde des morceaux qu'il rejoue et que le contrôleur signale : les dix roulements de
/// charleston de « Prague » (ce message et aucun autre de la charleston).
pub const PRAGUE_ROLLS: &str = "hat : 10 roulements en 8 mesures";
/// Les boucles de deux mesures répétées de bout en bout (« Cali Man »).
pub const TWO_BAR_SONGS: &str = "les quatre cellules";
