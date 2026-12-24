//! Le journal des changements suit la version du dépôt : la version de `Cargo.toml` y a sa section et son lien.

use std::path::PathBuf;

/// Le texte d'un fichier à la racine du dépôt.
fn root_file(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} : {e}", path.display()))
}

/// La version du workspace, lue dans `[workspace.package]`.
fn workspace_version() -> String {
    let manifest = root_file("Cargo.toml");
    let section = manifest
        .split("[workspace.package]")
        .nth(1)
        .expect("une section [workspace.package]");
    let line = section
        .lines()
        .find(|l| l.trim_start().starts_with("version"))
        .expect("une version dans [workspace.package]");
    line.split('"').nth(1).expect("une version entre guillemets").to_owned()
}

#[test]
fn the_version_has_its_section_and_its_link() {
    let version = workspace_version();
    let changelog = root_file("CHANGELOG.md");
    assert!(
        changelog.lines().any(|l| l.starts_with(&format!("## [{version}] — "))),
        "CHANGELOG.md n'a pas de section « ## [{version}] — date »"
    );
    assert!(
        changelog.contains(&format!(
            "[{version}]: https://github.com/AurelAyoyide/tresi-daw/releases/tag/v{version}"
        )),
        "CHANGELOG.md n'a pas le lien de la version {version}"
    );
    assert!(
        changelog.contains("## [Non publié]"),
        "CHANGELOG.md n'a plus de section « Non publié »"
    );
}
