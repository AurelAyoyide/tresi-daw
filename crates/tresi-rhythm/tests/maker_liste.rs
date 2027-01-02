//! La liste gelée des styles hors du moteur unique, et la place des pilotes.

mod common;

use std::collections::BTreeSet;

use tresi_rhythm::Style;
use tresi_rhythm::maker::SHEETS;

/// Les styles encore joués par les anciens moteurs. Cette liste ne peut que raccourcir.
const OUTSIDE: &str = include_str!("hors_moteur.txt");

/// Les styles dont la version jouée par défaut ne vient pas du moteur unique.
fn outside() -> BTreeSet<&'static str> {
    let maker = |s: &Style| tresi_rhythm::maker::sheet(s.id(), s.version()).is_some();
    Style::ALL.iter().filter(|s| !maker(s)).map(|s| s.id()).collect()
}

#[test]
fn a_new_style_comes_through_the_maker() {
    let frozen = common::listed(OUTSIDE).collect::<BTreeSet<_>>();
    let new: Vec<_> = outside().into_iter().filter(|id| !frozen.contains(id)).collect();
    assert!(
        new.is_empty(),
        "{new:?} : un nouveau style s'écrit dans `src/maker/data`, pas ailleurs"
    );
    let done: Vec<_> = frozen.into_iter().filter(|id| !outside().contains(id)).collect();
    assert!(
        done.is_empty(),
        "{done:?} : passés au moteur unique, à retirer de hors_moteur.txt"
    );
}

/// Une fiche ne prend jamais le numéro d'une version des anciens moteurs, et ne devient la version par défaut qu'après
/// l'écoute.
#[test]
fn a_sheet_is_the_default_only_once_validated() {
    for sheet in SHEETS {
        let style = Style::from_prefix(sheet.id).expect("style connu");
        assert!(style.accepted_versions().contains(&sheet.version), "{}", sheet.id);
        let validated = sheet.validated_on.is_some();
        assert_eq!(style.version() == sheet.version, validated, "{}", sheet.id);
        let free = validated || style.version() < sheet.version;
        assert!(free, "{} : numéro déjà pris", sheet.id);
        if let Style::World(w) = style {
            assert!(w.meta().version() < sheet.version, "{} : numéro déjà pris", sheet.id);
        }
    }
}
