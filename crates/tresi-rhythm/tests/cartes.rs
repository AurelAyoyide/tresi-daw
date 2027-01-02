//! La carte d'identité de chaque genre validé (`docs/cartes/<préfixe>.md`, règle 9 de `docs/REGLES.md`) : ses sons
//! obligatoires, possibles et interdits, sa vraie basse, et la source de chacun. Le moteur doit jouer ce qu'elle dit.
//! Qu'une source dise bien ce que la carte lui prête, seul le second lecteur peut le vérifier.

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use common::listed;
use tresi_rhythm::{Style, TrackKey, generate, parse_code};

/// Les styles validés avant les cartes. Cette liste ne peut que raccourcir.
const WITHOUT: &str = include_str!("sans_carte.txt");
const VALIDATED: &str = include_str!("../../../docs/STYLES-VALIDES.txt");
/// Les boucles jouées pour chaque carte.
const LOOPS: u32 = 300;

fn folder() -> PathBuf {
    common::rust_dir().join("docs/cartes")
}

/// Les cartes écrites : le préfixe du style et le texte.
fn cards() -> Vec<(String, String)> {
    let files = std::fs::read_dir(folder()).expect("docs/cartes");
    files
        .map(|f| {
            let path = f.expect("fichier lisible").path();
            let id = path.file_stem().and_then(|s| s.to_str()).expect("nom en UTF-8");
            (id.to_owned(), std::fs::read_to_string(&path).expect("carte en UTF-8"))
        })
        .collect()
}

/// La valeur d'une ligne `- nom : valeur`.
fn field<'a>(card: &'a str, name: &str) -> Option<&'a str> {
    let start = format!("- {name} : ");
    card.lines().find_map(|l| l.strip_prefix(&start)).map(str::trim)
}

/// Les lignes du tableau, sans l'en-tête.
fn rows(card: &str) -> Vec<Vec<&str>> {
    let table = card
        .lines()
        .filter_map(|l| l.trim().strip_prefix('|')?.strip_suffix('|'));
    table.skip(2).map(|l| l.split('|').map(str::trim).collect()).collect()
}

/// Vrai si le texte cite une page web ou un document du dépôt, et si chaque document cité existe.
fn sourced(text: &str) -> bool {
    let links: Vec<&str> = text
        .split("](")
        .skip(1)
        .map(|l| l.split(')').next().unwrap_or_default())
        .collect();
    let found = |l: &&str| l.starts_with("https://") || folder().join(l).is_file();
    !links.is_empty() && links.iter().all(found)
}

/// La piste d'une ligne ; aucune si le moteur n'a pas ce son, ou si elle est mal écrite.
fn track(cell: &str) -> Option<TrackKey> {
    let id = cell.strip_prefix('`')?.strip_suffix('`')?;
    TrackKey::ALL.into_iter().find(|k| k.id() == id)
}

/// Ce qui est mal écrit dans une carte.
fn badly_written(card: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut names, mut tracks) = (BTreeSet::new(), Vec::new());
    for row in rows(card) {
        let &[name, key, status, source] = row.as_slice() else {
            out.push(format!("{row:?} : quatre cases attendues"));
            continue;
        };
        let place = track(key);
        let known = ["obligatoire", "possible", "interdit"].contains(&status);
        let without = key == "aucune" && status != "obligatoire";
        if name.is_empty() || !known || !(without || place.is_some()) {
            out.push(format!("{name} : ligne mal écrite"));
        }
        if !sourced(source) {
            out.push(format!("{name} : son sans source"));
        }
        let twice = place.is_some_and(|k| {
            let seen = tracks.contains(&k);
            tracks.push(k);
            seen
        });
        if !names.insert(name) || twice {
            out.push(format!("{name} : écrit deux fois"));
        }
    }
    let none = field(card, "Interdits").is_some_and(|f| f.starts_with("aucun connu"));
    if none == rows(card).iter().any(|r| r.get(2) == Some(&"interdit")) {
        out.push("interdits : les citer dans le tableau, ou écrire « aucun connu »".to_owned());
    }
    out
}

/// Les pistes qui jouent dans chaque boucle de la version par défaut.
fn played(style: Style) -> Vec<BTreeSet<&'static str>> {
    let tempo = style.tempo().default;
    (1..=LOOPS)
        .map(|i| {
            let (id, version) = (style.id(), style.version());
            let code = format!("{id}-{version}-{}-{tempo}-{}-{}", i * 7_919, (i * 13) % 101, i % 12);
            let rhythm = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
            let heard = rhythm.tracks.iter().filter(|(_, notes)| !notes.is_empty());
            heard.map(|(key, _)| key.id()).collect()
        })
        .collect()
}

/// Ce que le moteur joue autrement que la carte ne le dit.
fn contradictions(card: &str, style: Style) -> Vec<String> {
    let mut out = Vec::new();
    let low = match style.bass_name() {
        "Bass" => "basse",
        "Log drum" => "log drum",
        other => other,
    };
    if field(card, "Vraie basse") != Some(low) {
        out.push(format!("vraie basse : le moteur joue « {low} »"));
    }
    let with = |wanted: &[&str]| -> BTreeSet<&'static str> {
        let rows = rows(card)
            .into_iter()
            .filter(|r| r.len() == 4 && wanted.contains(&r[2]));
        rows.filter_map(|r| track(r[1])).map(TrackKey::id).collect()
    };
    let loops = played(style);
    let declared = style.tracks(style.version()).iter().map(|k| k.id());
    let all: BTreeSet<&str> = loops.iter().flatten().copied().chain(declared).collect();
    let allowed = with(&["obligatoire", "possible"]);
    out.extend(
        all.difference(&allowed)
            .map(|k| format!("{k} : joué, pas permis par la carte")),
    );
    for key in with(&["obligatoire"]) {
        let silent = loops.iter().filter(|l| !l.contains(key)).count();
        if silent > 0 {
            out.push(format!("{key} : obligatoire, absent de {silent} boucles"));
        }
    }
    out
}

fn faults(card: &str, style: Style) -> Vec<String> {
    let mut out = badly_written(card);
    out.extend(contradictions(card, style));
    out
}

#[test]
fn every_card_tells_what_the_engine_plays() {
    for (id, card) in cards() {
        let style = Style::from_prefix(&id).unwrap_or_else(|| panic!("{id}.md : style inconnu"));
        assert_eq!(faults(&card, style), Vec::<String>::new(), "docs/cartes/{id}.md");
    }
}

#[test]
fn every_validated_style_has_its_card() {
    let first = |l| str::split(l, ' ').next().unwrap_or_default().to_owned();
    let validated: BTreeSet<String> = listed(VALIDATED).map(first).collect();
    let waiting: BTreeSet<String> = listed(WITHOUT).map(str::to_owned).collect();
    let done: BTreeSet<String> = cards().into_iter().map(|c| c.0).collect();
    let missing: Vec<_> = validated
        .iter()
        .filter(|s| !done.contains(*s) && !waiting.contains(*s))
        .collect();
    assert!(missing.is_empty(), "{missing:?} : validés, à décrire dans docs/cartes");
    let extra: Vec<_> = waiting
        .iter()
        .filter(|s| done.contains(*s) || !validated.contains(*s))
        .collect();
    assert!(extra.is_empty(), "{extra:?} : à retirer de sans_carte.txt");
}

#[test]
fn a_false_card_is_refused() {
    let trap = std::fs::read_to_string(folder().join("trap.md")).expect("trap.md");
    let refused = |from: &str, to: &str, why: &str| {
        assert!(trap.contains(from), "« {from} » n'est plus dans la carte");
        let found = faults(&trap.replacen(from, to, 1), Style::Trap);
        assert!(
            found.iter().any(|f| f.contains(why)),
            "attendu « {why} », trouvé {found:?}"
        );
    };
    refused("basse : 808", "basse : log drum", "vraie basse");
    refused("| `perc` | possible |", "| `perc` | interdit |", "perc : joué");
    refused("| `perc` | possible |", "| `perc` | interdit |", "interdits :");
    refused(
        "| `perc` | possible |",
        "| `perc` | obligatoire |",
        "perc : obligatoire, absent",
    );
    refused(
        "| `perc` | possible |",
        "| `cowbell` | obligatoire |",
        "cowbell : obligatoire, absent",
    );
    refused("| `perc` |", "| `snare` |", "écrit deux fois");
    refused("| `perc` | possible |", "| `perc` | peut-être |", "ligne mal écrite");
    refused("aucun connu", "on ne sait pas", "interdits :");
    refused(
        "(../mesures/FORMES-ET-LIENS.md)",
        "(../mesures/RIEN.md)",
        "son sans source",
    );
    refused(
        "[32 morceaux mesurés](../mesures/FORMES-ET-LIENS.md) ; [Native Instruments](",
        "vu quelque part (",
        "son sans source",
    );
}
