//! Le registre des angles morts suit le code : une ligne par dimension, un test par ligne, et ce que chaque fiche
//! suppose est écrit noir sur blanc.

use std::path::{Path, PathBuf};

use tresi_rhythm::maker::SHEETS;
use tresi_rhythm::maker::dimension::Dimension;

const REGISTER: &str = include_str!("../../../docs/rythmes/ANGLES-MORTS.md");

/// Le texte de tous les tests de la crate.
fn tests() -> String {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let files = std::fs::read_dir(here).expect("dossier des tests");
    let paths: Vec<PathBuf> = files.filter_map(|f| f.ok().map(|f| f.path())).collect();
    let code = paths.iter().filter(|p| p.extension().is_some_and(|x| x == "rs"));
    code.filter_map(|p| std::fs::read_to_string(p).ok()).collect()
}

/// Les lignes fautives du registre.
fn holes(register: &str, tests: &str) -> Vec<String> {
    let mut out = Vec::new();
    for dimension in Dimension::ALL {
        let start = format!("| {} |", dimension.label());
        let Some(row) = register.lines().find(|l| l.starts_with(&start)) else {
            out.push(format!("{} : pas de ligne", dimension.label()));
            continue;
        };
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != 4 || cells.iter().any(|c| c.is_empty()) {
            out.push(format!("{} : case vide", dimension.label()));
            continue;
        }
        if !tests.contains(&format!("fn {}()", cells[3].trim_matches('`'))) {
            out.push(format!("{} : test inconnu {}", dimension.label(), cells[3]));
        }
    }
    out
}

#[test]
fn every_dimension_has_its_row_and_its_test() {
    assert_eq!(holes(REGISTER, &tests()), Vec::<String>::new());
}

#[test]
fn a_hole_in_the_register_is_found() {
    let without = REGISTER.replace("| tempo |", "| allure |");
    assert_eq!(holes(&without, &tests()), ["tempo : pas de ligne"]);
    let untested = REGISTER.replace("`rolls_keep_to_the_beat`", "`rien`");
    assert_eq!(holes(&untested, &tests()), ["roulements : test inconnu `rien`"]);
}

#[test]
fn what_a_sheet_supposes_is_written() {
    for sheet in SHEETS {
        let start = format!("- `{}-{}` : ", sheet.id, sheet.version);
        let row = REGISTER
            .lines()
            .find_map(|l| l.strip_prefix(&start))
            .unwrap_or_else(|| panic!("{start}"));
        let written: Vec<&str> = row.trim_end_matches('.').split(", ").collect();
        let supposed: Vec<&str> = sheet.unverified().iter().map(|(d, _)| d.label()).collect();
        assert_eq!(written, supposed, "{}", sheet.id);
    }
}
