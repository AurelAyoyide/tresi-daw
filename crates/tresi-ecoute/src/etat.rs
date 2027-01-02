//! La page d'état des genres (`docs/ETAT-DES-GENRES.md`) : validés, en attente, pas commencés. Le code dit les deux premiers ;
//! le catalogue dit le troisième. Un test refuse une page qui n'est plus à jour.

use std::fmt::Write as _;
use std::process::ExitCode;

use tresi_rhythm::{Maturity, Style, maker};

/// Où la page s'écrit.
const PAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ETAT-DES-GENRES.md");

/// La liste de tous les genres, commencés ou non.
const CATALOGUE: &str = include_str!("../../../docs/rythmes/CATALOGUE.md");

/// Le moteur qui joue la version par défaut d'un style.
fn engine(style: Style) -> &'static str {
    if maker::sheet(style.id(), style.version()).is_some() {
        "unique"
    } else {
        "ancien"
    }
}

/// Les lignes des genres validés et celles des genres en attente, triées par nom.
fn coded() -> (Vec<String>, Vec<String>) {
    let (mut done, mut waiting) = (Vec::new(), Vec::new());
    for s in Style::ALL {
        let start = format!("| {} | `{}-{}` | {} |", s.label(), s.id(), s.version(), engine(s));
        match s.maturity() {
            Maturity::Finished { validated_on, .. } => done.push(format!("{start} {validated_on} |")),
            Maturity::Unfinished { missing, doc } => waiting.push(format!("{start} {missing} | `{doc}` |")),
        }
    }
    for list in [&mut done, &mut waiting] {
        list.sort_by_key(|l| l.replace(" |", "").to_lowercase());
    }
    (done, waiting)
}

/// Les lignes numérotées du catalogue, cellule par cellule.
fn genres(catalogue: &str) -> impl Iterator<Item = Vec<&str>> {
    catalogue
        .lines()
        .map(|l| l.trim().trim_matches('|').split('|').map(str::trim).collect::<Vec<_>>())
        .filter(|c| c[0].parse::<u32>().is_ok())
}

/// Les genres du catalogue marqués ⬜ (aucun code) : leur nom, sans l'explication après « : », et leur lieu.
fn not_started(catalogue: &str) -> Vec<String> {
    genres(catalogue)
        .filter(|c| c.last().is_some_and(|state| state.contains('⬜')))
        .map(|c| {
            let name = c[1].replace("**", "");
            format!("| {} | {} |", name.split(" : ").next().unwrap_or_default(), c[2])
        })
        .collect()
}

/// Un titre avec son compte, puis le tableau.
fn section(out: &mut String, title: &str, head: &str, rows: &[String]) {
    let rule = "| --- ".repeat(head.matches('|').count() - 1);
    let _ = write!(out, "\n## {title} ({})\n\n{head}\n{rule}|\n", rows.len());
    for row in rows {
        let _ = writeln!(out, "{row}");
    }
}

/// La page entière.
fn page() -> String {
    let (done, waiting) = coded();
    let left = not_started(CATALOGUE);
    let moved = Style::ALL.into_iter().filter(|s| engine(*s) == "unique").count();
    let mut out = format!(
        "# Où en est chaque genre\n\n\
         Page écrite par le programme, à ne pas modifier à la main : `cargo run -p tresi-ecoute -- etat`.\n\n\
         - **{}** genres validés à l'écoute par l'utilisateur\n\
         - **{}** genres en attente (bêta) : ils jouent, mais ne sont pas validés\n\
         - **{}** genres pas commencés\n\
         - **{moved}** genres sur {} dans le moteur unique ; les autres attendent la migration (`REGLES.md`)\n\n\
         « Validé » vaut pour la boucle de batterie de 8 mesures, pas pour l'arrangement ni les sons. Les simples réglages d'un\n\
         genre d'ici (trap mélodique, new jazz…) et les sources de chaque genre sont dans `rythmes/CATALOGUE.md`.\n",
        done.len(),
        waiting.len(),
        left.len(),
        Style::ALL.len(),
    );
    section(&mut out, "Validés", "| Genre | Version | Moteur | Validé le |", &done);
    let head = "| Genre | Version | Moteur | Ce qui manque | Document |";
    section(&mut out, "En attente", head, &waiting);
    section(&mut out, "Pas commencés", "| Genre | D'où |", &left);
    out
}

/// Écrit la page.
pub fn run() -> ExitCode {
    if let Err(error) = std::fs::write(PAGE, page()) {
        eprintln!("{PAGE} : {error}");
        return ExitCode::FAILURE;
    }
    println!("docs/ETAT-DES-GENRES.md est à jour");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::{CATALOGUE, PAGE, genres, not_started, page};

    #[test]
    fn the_state_page_is_up_to_date() {
        let written = std::fs::read_to_string(PAGE).unwrap_or_default().replace("\r\n", "\n");
        let stale: Vec<_> = written.lines().filter(|l| !page().contains(l)).collect();
        assert!(
            written == page(),
            "docs/ETAT-DES-GENRES.md n'est plus à jour : `cargo run -p tresi-ecoute -- etat` ; lignes fausses : {stale:?}"
        );
    }

    #[test]
    fn only_untouched_genres_are_not_started() {
        let list = "| # | Style | Où | Sources | État |\n| 1 | Trap | ici | kit | ✅ trap 9 |\n\
                    | 2 | **Arrocha** : lent | Brésil | — | ⬜ |\n⬜ aucune";
        assert_eq!(not_started(list), ["| Arrocha | Brésil |"]);
    }

    /// Une ligne sans état ne serait sur la page ni validée, ni en attente, ni pas commencée.
    #[test]
    fn every_genre_of_the_catalogue_has_a_state() {
        let known = |c: &Vec<&str>| c.last().is_some_and(|s| s.starts_with(['✅', '🟡', '⬜']));
        let lost: Vec<_> = genres(CATALOGUE).filter(|c| !known(c)).collect();
        assert!(lost.is_empty(), "lignes du catalogue sans état : {lost:?}");
        assert!(genres("| 9 | Chalga | Balkans |").all(|c| !known(&c)));
    }
}
