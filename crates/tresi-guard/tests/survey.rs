//! Aucune copie et aucune fonction inutilisée de plus. Celles d'avant la règle sont dans deux listes qui ne peuvent que
//! raccourcir : l'étape « Listes gelées » de la vérification refuse qu'une PR y ajoute une ligne.

use std::path::{Path, PathBuf};

use tresi_guard::Survey;

const COPIES: &str = include_str!("copies.txt");
const UNUSED: &str = include_str!("inutilisees.txt");

/// La théorie attend que les moteurs la lisent, sur décision de l'utilisateur (`docs/THEORIE-AUDIT.md`) ; cette garde-ci ne sert
/// qu'à des tests, c'est son rôle.
const WAITING: [&str; 2] = ["tresi-theory/", "tresi-guard/"];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("un dossier lisible").flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("tests.rs") {
            out.push(path);
        }
    }
}

/// Le relevé du dossier `src` de chaque crate, sans ses fichiers `tests.rs`.
fn workspace() -> Survey {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&crates).expect("les crates").flatten() {
        rust_files(&entry.path().join("src"), &mut files);
    }
    assert!(files.len() > 50, "trop peu de fichiers : {}", files.len());
    let mut survey = Survey::default();
    for file in &files {
        let source = std::fs::read_to_string(file).expect("un fichier lisible");
        let name = file.strip_prefix(&crates).expect("sous crates/").display().to_string();
        let name = name.replace('\\', "/");
        survey.add(&name, &source).unwrap_or_else(|e| panic!("{name} : {e}"));
    }
    survey
}

/// Ce que la liste et le code ne disent pas pareil.
fn faults(list: &str, found: &[String]) -> Vec<String> {
    let list: Vec<&str> = list.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let new = found.iter().filter(|f| !list.contains(&f.as_str()));
    let gone = list.iter().filter(|l| !found.iter().any(|f| f == *l));
    new.map(|f| format!("nouveau : {f}"))
        .chain(gone.map(|l| format!("réparé, à retirer de la liste : {l}")))
        .collect()
}

#[test]
fn no_new_copy_and_no_new_unused_function() {
    let survey = workspace();
    let unused: Vec<String> = survey
        .unused()
        .into_iter()
        .filter(|f| !WAITING.iter().any(|w| f.starts_with(w)))
        .collect();
    let (copies, unused) = (faults(COPIES, &survey.copies()), faults(UNUSED, &unused));
    assert!(
        copies.is_empty() && unused.is_empty(),
        "copies (copies.txt) : {copies:#?}\njamais appelées hors des tests (inutilisees.txt) : {unused:#?}"
    );
}

fn survey_of(files: &[(&str, &str)]) -> Survey {
    let mut survey = Survey::default();
    for (name, source) in files {
        survey.add(name, source).expect("du Rust");
    }
    survey
}

#[test]
fn a_function_only_tests_call_is_found() {
    let tests = "#[cfg(test)]\nmod tests { fn helper() { idle(); } #[test] fn t() { helper(); } }";
    let source = format!("fn main() {{ busy(); }}\nfn busy() {{}}\npub fn idle() {{}}\n{tests}");
    let other = "use a::idle;\nimpl Drop for S { fn drop(&mut self) {} }";
    assert_eq!(survey_of(&[("a.rs", &source), ("b.rs", other)]).unused(), ["a.rs idle"]);
    let call = "fn main() { assert!(idle()); }";
    assert!(
        survey_of(&[("a.rs", &source), ("b.rs", call)]).unused().is_empty(),
        "appelée dans une macro"
    );
}

#[test]
fn a_function_cannot_hide() {
    let recursive = "fn main() {}\nfn down(n: u8) { down(n - 1); }";
    assert_eq!(survey_of(&[("a.rs", recursive)]).unused(), ["a.rs down"]);
    let twice = "fn main() {}\nimpl A { fn idle() {} }\nimpl B { fn idle() {} }";
    assert_eq!(survey_of(&[("a.rs", twice)]).unused(), ["a.rs idle", "a.rs idle (2)"]);
}
#[test]
fn a_copy_under_another_name_is_found() {
    let body = "{ let a = x + 1; let b = a * 2; a + b }";
    let (one, two) = (
        format!("fn one(x: u8) -> u8 {body}"),
        format!("impl S {{ fn two(x: u8) -> u8 {body} }}"),
    );
    assert_eq!(
        survey_of(&[("a.rs", &one), ("b.rs", &two)]).copies(),
        ["a.rs one", "b.rs two"]
    );
    let short = "fn one() -> u8 { 1 }\nfn two() -> u8 { 1 }";
    assert!(
        survey_of(&[("a.rs", short)]).copies().is_empty(),
        "trop court pour être une copie"
    );
}

#[test]
fn the_lists_follow_the_code() {
    let found = ["a.rs one".to_owned()];
    assert_eq!(faults("# note\na.rs one\n", &found), Vec::<String>::new());
    assert_eq!(faults("", &found), ["nouveau : a.rs one"]);
    assert_eq!(
        faults("a.rs one\na.rs two", &found),
        ["réparé, à retirer de la liste : a.rs two"]
    );
}
