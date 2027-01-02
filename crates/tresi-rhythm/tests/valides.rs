//! Les styles validés par l'utilisateur à l'écoute : `docs/STYLES-VALIDES.txt` dit lesquels, dans quelle version et quel
//! jour. Le code doit dire la même chose, et l'étape « Styles validés » de la vérification refuse que la liste change
//! sans l'étiquette posée par l'utilisateur.

use tresi_rhythm::{Maturity, Style};

const LIST: &str = include_str!("../../../docs/STYLES-VALIDES.txt");

/// Les lignes de la liste, sans les commentaires.
fn lines(list: &str) -> Vec<String> {
    list.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Les styles que le code dit validés : `préfixe version date`, triés.
fn finished() -> Vec<String> {
    let mut out: Vec<String> = Style::ALL
        .into_iter()
        .filter_map(|s| match s.maturity() {
            Maturity::Finished { validated_on, .. } => Some(format!("{} {} {validated_on}", s.id(), s.version())),
            Maturity::Unfinished { .. } => None,
        })
        .collect();
    out.sort_unstable();
    out
}

/// Ce que le code et la liste ne disent pas pareil.
fn faults(list: &[String], code: &[String]) -> Vec<String> {
    let extra = code.iter().filter(|l| !list.contains(l));
    let gone = list.iter().filter(|l| !code.contains(l));
    extra
        .map(|l| format!("validé dans le code, pas dans la liste : {l}"))
        .chain(gone.map(|l| format!("dans la liste, pas dans le code : {l}")))
        .collect()
}

#[test]
fn only_listed_styles_are_validated() {
    let list = lines(LIST);
    assert_eq!(faults(&list, &finished()), Vec::<String>::new());
    assert_eq!(list, finished(), "une ligne par style, dans l'ordre des noms");
}

#[test]
fn a_style_validated_without_the_user_is_found() {
    let list = lines("# note\n\ntrap 9 2027-01-02\n");
    let found = |code: &str| faults(&list, &lines(code)).len();
    assert_eq!(found("trap 9 2027-01-02"), 0);
    assert_eq!(found("trap 9 2027-01-02\nrai 1 2027-01-02"), 1, "un style de plus");
    assert_eq!(found("trap 10 2027-01-02"), 2, "une version jamais écoutée");
    assert_eq!(found(""), 1, "un style validé oublié");
}
