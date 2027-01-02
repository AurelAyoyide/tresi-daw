//! Les règles du projet (`docs/REGLES.md`) disent vrai sur ce qui les tient, et le dépôt ne contient que des types de
//! fichiers connus.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Ce qui peut tenir une règle, hors d'un test ou d'une étape de la vérification.
const KEEPERS: [&str; 3] = ["utilisateur", "second lecteur", "à construire"];

/// Les types de fichiers permis. Tout autre type demande l'accord de l'utilisateur.
const FILE_TYPES: [&str; 11] = [
    "rs",
    "toml",
    "lock",
    "md",
    "txt",
    "yml",
    "jsonl",
    "mid",
    "proptest-regressions",
    "gitignore",
    "gitattributes",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Les fichiers suivis par Git.
fn tracked() -> Vec<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root())
        .args(["ls-files", "-z"])
        .output()
        .expect("git est installé");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).expect("des noms en UTF-8");
    text.split('\0').filter(|f| !f.is_empty()).map(str::to_owned).collect()
}

fn read(file: &str) -> String {
    std::fs::read_to_string(root().join(file)).unwrap_or_else(|e| panic!("{file} : {e}"))
}

/// Un test rangé dans un module du code est décalé : sans l'espace du début, il s'écrit comme les autres.
fn unindented(code: &str) -> String {
    code.lines().map(|l| format!("{}\n", l.trim_start())).collect()
}

/// Ce qui tient une règle existe : de vrais tests (`nom`), une étape de la vérification (« nom ») ou un nom de [`KEEPERS`].
fn holds(keeper: &str, code: &str, steps: &str) -> bool {
    let tests: Vec<&str> = keeper.split('`').skip(1).step_by(2).collect();
    if !tests.is_empty() {
        return tests.iter().all(|t| code.contains(&format!("#[test]\nfn {t}() {{")));
    }
    let step = keeper.split_once('«').and_then(|(_, s)| s.split_once('»'));
    step.map_or_else(
        || KEEPERS.contains(&keeper),
        |(name, _)| steps.contains(&format!("- name: {}\n", name.trim())),
    )
}

/// Les fautes du tableau des règles. `code` : le texte des tests ; `steps` : celui de la vérification.
fn faults(rules: &str, code: &str, steps: &str) -> Vec<String> {
    let mut out = Vec::new();
    let rows = rules.lines().filter_map(|l| {
        let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
        cells[0].parse::<usize>().ok().map(|n| (n, cells))
    });
    for (i, (n, cells)) in rows.enumerate() {
        if n != i + 1 || cells.len() != 3 || cells[1].is_empty() {
            out.push(format!("règle {n} : ligne mal écrite"));
            continue;
        }
        let keepers = cells[2].split(';').map(str::trim);
        out.extend(
            keepers
                .filter(|k| !holds(k, code, steps))
                .map(|k| format!("règle {n} : rien ne s'appelle « {k} »")),
        );
    }
    out
}

fn is_known(file: &str) -> bool {
    file.rsplit_once('.').is_some_and(|(_, t)| FILE_TYPES.contains(&t))
}

#[test]
fn every_rule_names_what_really_holds_it() {
    let rust = |f: &String| Path::new(f).extension().is_some_and(|e| e == "rs");
    let code: String = tracked()
        .iter()
        .filter(|f| rust(f))
        .map(|f| unindented(&read(f)))
        .collect();
    let steps = read(".github/workflows/verification.yml").replace("\r\n", "\n");
    let rules = read("docs/REGLES.md");
    assert!(rules.contains("| 15 | "), "une règle a disparu");
    assert_eq!(faults(&rules, &code, &steps), Vec::<String>::new());
}

#[test]
fn a_rule_held_by_nothing_is_found() {
    let code = "#[test]\nfn real() {}\nfn helper() {}";
    let found = |row: &str| faults(row, code, "- name: Tests\n").len();
    assert!(holds(
        "`inner`",
        &unindented("mod t {\n    #[test]\n    fn inner() {\n    }\n}"),
        ""
    ));
    assert_eq!(found("| 1 | Une règle | `real` ; étape « Tests » ; à construire |"), 0);
    assert_eq!(found("| 1 | Une règle | `invented` |"), 1);
    assert_eq!(found("| 1 | Une règle | `helper` |"), 1, "une aide n'est pas un test");
    assert_eq!(found("| 1 | Une règle | `real` et `invented` |"), 1);
    assert_eq!(found("| 1 | Une règle | étape « Rien » |"), 1);
    assert_eq!(found("| 1 | Une règle | la bonne volonté |"), 1);
    assert_eq!(found("| 2 | La première manque | utilisateur |"), 1);
}

#[test]
fn only_known_file_types_enter() {
    let unknown: Vec<String> = tracked().into_iter().filter(|f| !is_known(f)).collect();
    assert!(unknown.is_empty(), "types de fichiers à faire accepter : {unknown:?}");
    assert!(is_known("docs/REGLES.md") && is_known(".gitignore"));
    assert!(!is_known("outils/mesure.py") && !is_known("outils/txt"));
}
