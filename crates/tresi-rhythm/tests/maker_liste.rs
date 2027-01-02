//! La liste gelée des styles hors du moteur unique, et la place des pilotes.

use std::collections::BTreeSet;

use tresi_rhythm::Style;
use tresi_rhythm::maker::SHEETS;

/// Les styles encore joués par les anciens moteurs. Cette liste ne peut que raccourcir.
const OUTSIDE: &str = include_str!("hors_moteur.txt");

fn names(list: &str) -> BTreeSet<&str> {
    list.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect()
}

/// Les styles dont la version jouée par défaut ne vient pas du moteur unique.
fn outside() -> BTreeSet<&'static str> {
    let maker = |s: &Style| tresi_rhythm::maker::sheet(s.id(), s.version()).is_some();
    Style::ALL.iter().filter(|s| !maker(s)).map(|s| s.id()).collect()
}

/// Les noms entrés dans la liste depuis la liste d'avant.
fn grown<'a>(before: &str, now: &'a str) -> Vec<&'a str> {
    let before = names(before);
    names(now).into_iter().filter(|n| !before.contains(n)).collect()
}

#[test]
fn a_new_style_comes_through_the_maker() {
    let frozen = names(OUTSIDE);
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

/// En CI, `TRESI_LISTE_MAIN` donne la liste de la branche main : celle de la PR ne peut rien y ajouter.
#[test]
fn the_frozen_list_only_shrinks() {
    assert_eq!(grown("trap\nrage", "trap\nrage\nnouveau"), ["nouveau"]);
    assert_eq!(grown("# note\ntrap\nrage", "trap"), Vec::<&str>::new());
    if let Ok(path) = std::env::var("TRESI_LISTE_MAIN") {
        let main = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path} : {e}"));
        let new = grown(&main, OUTSIDE);
        assert!(new.is_empty(), "ajoutés à la liste gelée : {new:?}");
    }
}

/// Les styles du moteur unique que l'utilisateur n'a pas encore validés à l'écoute.
const WAITING: [&str; 1] = ["memphis"];

/// Une fiche ne prend jamais le numéro d'une version des anciens moteurs, et ne devient la version par défaut qu'après
/// l'écoute.
#[test]
fn a_sheet_is_the_default_only_once_validated() {
    for sheet in SHEETS {
        let style = Style::from_prefix(sheet.id).expect("style connu");
        assert!(style.accepted_versions().contains(&sheet.version), "{}", sheet.id);
        let waiting = WAITING.contains(&sheet.id);
        assert_eq!(style.version() < sheet.version, waiting, "{}", sheet.id);
        if let Style::World(w) = style {
            assert!(w.meta().version() < sheet.version, "{} : numéro déjà pris", sheet.id);
        }
    }
}
