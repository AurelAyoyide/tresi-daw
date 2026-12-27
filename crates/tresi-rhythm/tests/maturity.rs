//! L'état de chaque genre est le même dans le code et dans le plan (`docs/ARCHITECTURE.md`) : un genre pas fini ne
//! s'oublie pas.

mod common;

use common::rust_dir;
use tresi_rhythm::{Maturity, Style};

fn doc_row_label(style: Style) -> String {
    match style {
        Style::UkDrill => "| UK drill |".to_owned(),
        Style::BoomBap => "| Boom bap |".to_owned(),
        Style::Trap => "| Trap d'Atlanta |".to_owned(),
        Style::HoodTrap => "| Hood trap |".to_owned(),
        Style::Rage => "| Rage |".to_owned(),
        Style::SuperTrap => "| Super trap |".to_owned(),
        Style::World(w) => format!("| {} |", w.meta().label),
    }
}

#[test]
fn code_and_plan_agree() {
    let doc = std::fs::read_to_string(rust_dir().join("docs").join("ARCHITECTURE.md")).unwrap_or_default();
    for style in Style::ALL {
        let row = doc.lines().find(|l| l.starts_with(&doc_row_label(style)));
        let row = row.unwrap_or_else(|| panic!("ligne absente du tableau : {}", doc_row_label(style)));
        let finished = style.maturity().is_finished();
        assert_eq!(row.contains("**finie**"), finished, "{row}");
        assert_eq!(row.contains("**PAS FINIE**"), !finished, "{row}");
        assert_eq!(row.contains("**BÊTA**"), !finished, "{row}");
        assert_eq!(style.maturity().badge().is_some(), !finished, "{}", style.id());
    }
}

/// Les six premiers genres sont validés à l'écoute (2026-12-26) ; ceux du catalogue attendent la leur.
#[test]
fn the_six_first_genres_are_finished() {
    let unfinished: Vec<&str> = Style::ALL
        .iter()
        .filter(|s| !matches!(s, Style::World(_)) && !s.maturity().is_finished())
        .map(|s| s.id())
        .collect();
    assert_eq!(unfinished, Vec::<&str>::new());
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

/// Le badge « bêta » suit l'état : la trap validée n'en a pas, l'afro trap pas encore écoutée en porte un.
#[test]
fn the_beta_badge_follows_maturity() {
    let trap = Style::from_prefix("trap").expect("trap");
    assert_eq!(trap.display_name(), "trap");
    let afrotrap = Style::from_prefix("afrotrap").expect("afrotrap");
    assert_eq!(afrotrap.display_name(), "afro trap (bêta)");
}
