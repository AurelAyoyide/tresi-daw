//! L'état de chaque genre est le même dans le code, dans le plan (`docs/RUST-ARCHITECTURE.md`) et dans le moteur
//! JavaScript (`unfinished: true`) : un genre pas fini ne s'oublie pas.

mod common;

use common::repo_dir;
use tresi_rhythm::Style;

fn doc_row_label(style: Style) -> &'static str {
    match style {
        Style::Drill => "| Drill (UK) |",
        Style::BoomBap => "| Boom bap |",
        Style::Trap => "| Trap d'Atlanta |",
        Style::Rage => "| Rage |",
    }
}

#[test]
fn code_and_plan_agree() {
    let doc = std::fs::read_to_string(repo_dir().join("docs").join("RUST-ARCHITECTURE.md")).unwrap_or_default();
    for style in Style::ALL {
        let row = doc.lines().find(|l| l.starts_with(doc_row_label(style)));
        let row = row.unwrap_or_else(|| panic!("ligne absente du tableau : {}", doc_row_label(style)));
        let finished = style.maturity().is_finished();
        assert_eq!(row.contains("**finie**"), finished, "{row}");
        assert_eq!(row.contains("**PAS FINIE**"), !finished, "{row}");
    }
}

#[test]
fn code_and_javascript_agree() {
    let js =
        std::fs::read_to_string(repo_dir().join("src").join("rhythm").join("rhythm-styles.js")).unwrap_or_default();
    for style in Style::ALL {
        let line = js
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("id: '{}'", style.id())));
        let line = line.unwrap_or_else(|| panic!("style {} absent du JavaScript", style.id()));
        assert_eq!(
            line.contains("unfinished: true"),
            !style.maturity().is_finished(),
            "{line}"
        );
    }
}

#[test]
fn only_rage_is_unfinished() {
    let unfinished: Vec<&str> = Style::ALL
        .iter()
        .filter(|s| !s.maturity().is_finished())
        .map(|s| s.id())
        .collect();
    assert_eq!(unfinished, ["rage"]);
}
