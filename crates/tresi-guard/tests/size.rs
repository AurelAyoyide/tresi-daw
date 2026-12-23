//! Tous les fichiers Rust du workspace tiennent les règles de taille de `tresi-guard`.

use std::path::{Path, PathBuf};

use tresi_guard::check_file;

/// Les fichiers `.rs` sous `dir`, sans `target/`.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && path.file_name().is_some_and(|n| n != "target") {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn every_function_and_file_stays_small() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&crates, &mut files);
    assert!(
        files.len() > 50,
        "trop peu de fichiers trouvés sous {} : {}",
        crates.display(),
        files.len()
    );
    let mut problems = Vec::new();
    for file in &files {
        let found = check_file(file).unwrap_or_else(|e| panic!("{} : {e}", file.display()));
        let shown = file.strip_prefix(&crates).unwrap_or(file).display().to_string();
        problems.extend(found.into_iter().map(|v| format!("{shown} : {v}")));
    }
    assert!(
        problems.is_empty(),
        "règles de taille non tenues :\n{}",
        problems.join("\n")
    );
}
