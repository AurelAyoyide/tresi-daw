//! Le moteur JavaScript est gelé (moteur 47) : les références de parité viennent de ces fichiers exacts. Si l'un change,
//! les références ne prouvent plus rien.

mod common;

use common::{repo_dir, rust_dir, sha256, text};

#[test]
fn javascript_engine_is_frozen() {
    let path = rust_dir().join("fixtures").join("frozen-js.json");
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default()).unwrap_or_default();
    let files = manifest.as_array().cloned().unwrap_or_default();
    assert!(files.len() >= 7, "manifeste du gel vide : {}", path.display());
    for entry in &files {
        let file = text(entry, "file");
        let source = std::fs::read_to_string(repo_dir().join(file))
            .unwrap_or_default()
            .replace('\r', "");
        assert_eq!(
            sha256(source.as_bytes()),
            text(entry, "sha256"),
            "{file} a changé depuis le gel"
        );
    }
}
