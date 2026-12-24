//! L'état de chaque genre est le même dans le code et dans le plan (`docs/ARCHITECTURE.md`) : un genre pas fini ne
//! s'oublie pas.

mod common;

use common::rust_dir;
use tresi_rhythm::{Maturity, Style};

fn doc_row_label(style: Style) -> &'static str {
    match style {
        Style::UkDrill => "| UK drill |",
        Style::BoomBap => "| Boom bap |",
        Style::Trap => "| Trap d'Atlanta |",
        Style::HoodTrap => "| Hood trap |",
        Style::Rage => "| Rage |",
        Style::SuperTrap => "| Super trap |",
    }
}

#[test]
fn code_and_plan_agree() {
    let doc = std::fs::read_to_string(rust_dir().join("docs").join("ARCHITECTURE.md")).unwrap_or_default();
    for style in Style::ALL {
        let row = doc.lines().find(|l| l.starts_with(doc_row_label(style)));
        let row = row.unwrap_or_else(|| panic!("ligne absente du tableau : {}", doc_row_label(style)));
        let finished = style.maturity().is_finished();
        assert_eq!(row.contains("**finie**"), finished, "{row}");
        assert_eq!(row.contains("**PAS FINIE**"), !finished, "{row}");
    }
}

#[test]
fn only_hood_trap_rage_and_super_trap_are_unfinished() {
    let unfinished: Vec<&str> = Style::ALL
        .iter()
        .filter(|s| !s.maturity().is_finished())
        .map(|s| s.id())
        .collect();
    assert_eq!(unfinished, ["hoodtrap", "rage", "supertrap"]);
}

#[test]
fn an_unfinished_genre_points_to_a_real_document() {
    for style in Style::ALL {
        if let Maturity::Unfinished { doc, .. } = style.maturity() {
            assert!(
                rust_dir().join(doc).is_file(),
                "{} : le document {doc} n'existe pas",
                style.id()
            );
        }
    }
}
