//! Sorties de référence (golden) : pour chaque code de `fixtures/golden-rhythm.jsonl`, la même boucle, le même fichier
//! MIDI octet par octet (complet et piste par piste), les mêmes noms de fichiers, ou le même refus.
//!
//! Le fichier ne contient que des données (empreintes SHA-256). Les références en clair, si elles sont présentes dans
//! `fixtures/full/` (hors de git), permettent de montrer le premier octet qui diffère.

mod common;

use std::collections::{BTreeMap, HashMap};

use common::{jsonl, rust_dir, sha256, text};
use serde_json::Value;
use tresi_rhythm::{
    Rhythm, RhythmCode, TrackKey, format_code, generate, parse_code, rhythm_file_name, rhythm_json, rhythm_midi,
};

/// Les références en clair, par code, si elles ont été écrites.
fn full_references() -> HashMap<String, Value> {
    let path = rust_dir()
        .join("fixtures")
        .join("full")
        .join("golden-rhythm-full.jsonl");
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
    format!(
        "à l'octet {at} :\n  obtenu  : …{}…\n  attendu : …{}…",
        cut(ours),
        cut(theirs)
    )
}

/// Les écarts trouvés pour un code.
struct Report<'a> {
    code: &'a str,
    errors: Vec<String>,
}

impl Report<'_> {
    fn expect(&mut self, what: &str, ours: &str, theirs: &str) {
        if ours != theirs {
            self.errors.push(format!(
                "{:?} : {what} diffère (obtenu {ours}, attendu {theirs})",
                self.code
            ));
        }
    }
}

/// Compare un code à sa référence ; rend les écarts trouvés.
fn check(line: &Value, full: &HashMap<String, Value>) -> Vec<String> {
    let code = text(line, "code");
    let mut report = Report {
        code,
        errors: Vec::new(),
    };
    match (parse_code(code), line.get("error")) {
        (Err(e), Some(error)) => report.expect("le refus", &e.to_string(), error.as_str().unwrap_or_default()),
        (Ok(_), Some(error)) => report.expect("le refus", "accepté", error.as_str().unwrap_or_default()),
        (Err(e), None) => report.expect("le refus", &e.to_string(), "accepté"),
        (Ok(parsed), None) => check_loop(&mut report, &parsed, line, full),
    }
    report.errors
}

fn check_loop(report: &mut Report<'_>, parsed: &RhythmCode, line: &Value, full: &HashMap<String, Value>) {
    let rhythm = generate(parsed);
    report.expect("le code canonique", &format_code(parsed), text(line, "canonical"));
    report.expect(
        "le nom de fichier",
        &rhythm_file_name(&rhythm, None),
        text(line, "file"),
    );
    let json = rhythm_json(&rhythm);
    report.expect("la boucle (JSON)", &sha256(json.as_bytes()), text(line, "json"));
    let midi = rhythm_midi(&rhythm, None).unwrap_or_default();
    report.expect("le MIDI complet", &sha256(&midi), text(line, "midi"));
    check_tracks(report, &rhythm, line);
    if let (false, Some(reference)) = (report.errors.is_empty(), full.get(report.code)) {
        report
            .errors
            .push(format!("boucle {}", first_difference(&json, text(reference, "json"))));
    }
}

/// Les mêmes pistes dans le même ordre, et chaque piste seule : même MIDI, même nom de fichier.
fn check_tracks(report: &mut Report<'_>, rhythm: &Rhythm, line: &Value) {
    let tracks = line["tracks"].as_array().cloned().unwrap_or_default();
    let ours: Vec<&str> = rhythm.tracks.iter().map(|(k, _)| k.id()).collect();
    let theirs: Vec<&str> = tracks.iter().map(|t| text(t, "key")).collect();
    report.expect("la liste des pistes", &ours.join(","), &theirs.join(","));
    for t in &tracks {
        let Some(key) = TrackKey::from_id(text(t, "key")) else {
            continue;
        };
        let one = rhythm_midi(rhythm, Some(&[key])).unwrap_or_default();
        report.expect(
            &format!("le MIDI de la piste {}", key.id()),
            &sha256(&one),
            text(t, "midi"),
        );
        report.expect(
            &format!("le nom de la piste {}", key.id()),
            &rhythm_file_name(rhythm, Some(key)),
            text(t, "file"),
        );
    }
}

#[test]
fn rhythm_matches_golden_outputs_byte_for_byte() {
    let lines = jsonl(&rust_dir().join("fixtures").join("golden-rhythm.jsonl"));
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
