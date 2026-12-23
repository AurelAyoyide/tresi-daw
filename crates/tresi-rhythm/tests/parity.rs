//! Parité avec le moteur JavaScript gelé : pour chaque code des références, la même boucle (JSON.stringify), le même
//! fichier MIDI octet par octet (complet et piste par piste), les mêmes noms de fichiers, ou le même refus.
//!
//! Références : `node rust/parity/dump-rhythm.mjs` (empreintes, dans git). Avec `--full`, les références en clair
//! (`rust/fixtures/full/`, hors de git) permettent de montrer le premier octet qui diffère.

mod common;

use std::collections::{BTreeMap, HashMap};

use common::{jsonl, rust_dir, sha256, text};
use serde_json::Value;
use tresi_rhythm::{TrackKey, format_code, generate, parse_code, rhythm_file_name, rhythm_json, rhythm_midi};

/// Les références en clair, par code, si elles ont été écrites.
fn full_references() -> HashMap<String, Value> {
    let path = rust_dir()
        .join("fixtures")
        .join("full")
        .join("rhythm-parity-full.jsonl");
    if !path.exists() {
        return HashMap::new();
    }
    jsonl(&path)
        .into_iter()
        .map(|l| (text(&l, "code").to_owned(), l))
        .collect()
}

fn first_difference(ours: &str, theirs: &str) -> String {
    let at = ours
        .bytes()
        .zip(theirs.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or(ours.len().min(theirs.len()));
    let from = at.saturating_sub(60);
    let cut = |s: &str| s.get(from..(at + 60).min(s.len())).unwrap_or("").to_owned();
    format!("à l'octet {at} :\n  Rust : …{}…\n  JS   : …{}…", cut(ours), cut(theirs))
}

/// Compare un code à sa référence ; rend les écarts trouvés.
fn check(line: &Value, full: &HashMap<String, Value>) -> Vec<String> {
    let code = text(line, "code");
    let parsed = parse_code(code);
    if let Some(error) = line.get("error") {
        return match parsed {
            Err(e) if e.to_string() == error.as_str().unwrap_or_default() => Vec::new(),
            other => vec![format!("{code:?} : attendu le refus {error}, obtenu {other:?}")],
        };
    }
    let parsed = match parsed {
        Ok(p) => p,
        Err(e) => return vec![format!("{code:?} : refusé ({e}), le JavaScript l'accepte")],
    };
    let rhythm = generate(&parsed);
    let mut errors = Vec::new();
    let mut expect = |what: &str, ours: String, theirs: &str| {
        if ours != theirs {
            errors.push(format!("{code:?} : {what} diffère (Rust {ours}, JS {theirs})"));
        }
    };
    expect("le code canonique", format_code(&parsed), text(line, "canonical"));
    expect("le nom de fichier", rhythm_file_name(&rhythm, None), text(line, "file"));
    let json = rhythm_json(&rhythm);
    expect("la boucle (JSON)", sha256(json.as_bytes()), text(line, "json"));
    let midi = rhythm_midi(&rhythm, None).unwrap_or_default();
    expect("le MIDI complet", sha256(&midi), text(line, "midi"));
    let tracks = line["tracks"].as_array().cloned().unwrap_or_default();
    let keys: Vec<&str> = rhythm.tracks.iter().map(|(k, _)| k.id()).collect();
    let theirs: Vec<&str> = tracks.iter().map(|t| text(t, "key")).collect();
    expect("la liste des pistes", keys.join(","), &theirs.join(","));
    for t in &tracks {
        let key = TrackKey::from_id(text(t, "key")).unwrap_or(TrackKey::Kick);
        let one = rhythm_midi(&rhythm, Some(&[key])).unwrap_or_default();
        expect(
            &format!("le MIDI de la piste {}", key.id()),
            sha256(&one),
            text(t, "midi"),
        );
        expect(
            &format!("le nom de la piste {}", key.id()),
            rhythm_file_name(&rhythm, Some(key)),
            text(t, "file"),
        );
    }
    if let (false, Some(reference)) = (errors.is_empty(), full.get(code)) {
        errors.push(format!("boucle {}", first_difference(&json, text(reference, "json"))));
    }
    errors
}

#[test]
fn rhythm_matches_javascript_byte_for_byte() {
    let lines = jsonl(&rust_dir().join("fixtures").join("rhythm-parity.jsonl"));
    let full = full_references();
    let mut failures = Vec::new();
    let mut per_engine: BTreeMap<String, usize> = BTreeMap::new();
    for line in &lines {
        let found = check(line, &full);
        if let (true, Some(canonical)) = (found.is_empty(), line.get("canonical").and_then(Value::as_str)) {
            let engine = canonical.splitn(3, '-').take(2).collect::<Vec<_>>().join("-");
            *per_engine.entry(engine).or_default() += 1;
        }
        failures.extend(found);
    }
    let shown: Vec<&String> = failures.iter().take(12).collect();
    assert!(
        failures.is_empty(),
        "{} écarts sur {} codes :\n{shown:#?}",
        failures.len(),
        lines.len()
    );
    // Chaque moteur porté est couvert par au moins 250 codes (la drill 1 se rejoue en drill 2).
    for engine in [
        "drill-2",
        "boombap-1",
        "boombap-2",
        "trap-1",
        "trap-2",
        "trap-3",
        "trap-4",
        "rage-1",
    ] {
        assert!(
            per_engine.get(engine).copied().unwrap_or(0) >= 250,
            "{engine} : {per_engine:?}"
        );
    }
}
