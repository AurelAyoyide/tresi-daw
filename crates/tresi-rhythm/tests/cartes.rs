//! La carte d'identité de chaque genre validé (`docs/cartes/<préfixe>.md`, règle 9 de `docs/REGLES.md`) : ses sons
//! obligatoires, possibles et interdits, sa vraie basse, et la source de chacun. Le moteur doit jouer ce qu'elle dit.
//! Qu'une source dise bien ce que la carte lui prête, seul le second lecteur peut le vérifier.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use common::listed;
use tresi_rhythm::maker::SHEETS;
use tresi_rhythm::{Style, TrackKey, generate, parse_code, track_name};

/// Les styles validés avant les cartes. Cette liste ne peut que raccourcir.
const WITHOUT: &str = include_str!("sans_carte.txt");
const VALIDATED: &str = include_str!("../../../docs/STYLES-VALIDES.txt");
/// L'en-tête du tableau, qui finit la carte.
const HEADER: &str = "| Son | Piste | Statut | Source |\n| --- | --- | --- | --- |\n";
/// Les boucles jouées pour chaque carte.
const LOOPS: u32 = 300;

fn folder() -> PathBuf {
    common::rust_dir().join("docs/cartes")
}

fn read(path: &Path) -> String {
    let text = std::fs::read_to_string(path).expect("carte en UTF-8");
    text.replace("\r\n", "\n")
}

/// Les cartes écrites : le préfixe du style et le texte.
fn cards() -> Vec<(String, String)> {
    let files = std::fs::read_dir(folder()).expect("docs/cartes");
    files
        .map(|f| {
            let path = f.expect("fichier lisible").path();
            let id = path.file_stem().and_then(|s| s.to_str()).expect("nom en UTF-8");
            (id.to_owned(), read(&path))
        })
        .collect()
}

/// La valeur de la ligne `- nom : valeur`, si elle est écrite une seule fois.
fn field<'a>(card: &'a str, name: &str) -> Option<&'a str> {
    let start = format!("- {name} : ");
    let found: Vec<&str> = card.lines().filter_map(|l| l.strip_prefix(&start)).collect();
    (found.len() == 1).then(|| found[0].trim())
}

/// Les lignes du tableau ; aucune sans son en-tête exact.
fn rows(card: &str) -> Vec<Vec<&str>> {
    let table = card.split_once(HEADER).map_or("", |(_, t)| t);
    let lines = table.lines().map(str::trim).filter(|l| !l.is_empty());
    lines
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect()
}

/// Vrai si le texte cite une page web ou un document d'un autre dossier, et si chaque document cité existe.
fn sourced(text: &str) -> bool {
    let links: Vec<&str> = text.split("](").skip(1).filter_map(|l| l.split(')').next()).collect();
    let found = |l: &&str| {
        let web = l.strip_prefix("https://").is_some_and(|w| w.contains('.'));
        web || (l.starts_with("../") && folder().join(l).is_file())
    };
    !links.is_empty() && links.iter().all(found)
}

/// La piste d'une ligne ; aucune si le moteur n'a pas ce son, ou si elle est mal écrite.
fn track(cell: &str) -> Option<TrackKey> {
    TrackKey::from_id(cell.strip_prefix('`')?.strip_suffix('`')?)
}

/// Ce qui est mal écrit dans une carte.
fn badly_written(card: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut names, mut tracks, mut banned) = (BTreeSet::new(), Vec::new(), Vec::new());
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
        if !names.insert(name) || (place.is_some() && tracks.contains(&place)) {
            out.push(format!("{name} : écrit deux fois"));
        }
        tracks.push(place);
        banned.extend((status == "interdit").then_some(name));
    }
    let told = field(card, "Interdits").is_some_and(|f| {
        let none = f.starts_with("aucun connu");
        none == banned.is_empty() && banned.iter().all(|b| f.contains(b))
    });
    if !told {
        out.push("interdits : les nommer, ou écrire « aucun connu »".to_owned());
    }
    out
}

/// La version qu'une carte décrit : la dernière fiche du moteur unique, même pas encore écoutée, sinon celle par défaut.
fn described(style: Style) -> u32 {
    let sheets = SHEETS.iter().filter(|s| s.id == style.id());
    sheets.map(|s| s.version).max().unwrap_or_else(|| style.version())
}

/// Le nom de la piste grave sur une carte.
fn low(style: Style) -> &'static str {
    let key = style.tracks(described(style)).iter().find(|k| k.is_low());
    match key.map_or("aucune", |k| track_name(style, *k)) {
        "Bass" => "basse",
        "Log drum" => "log drum",
        other => other,
    }
}

/// Les pistes qui jouent dans chaque boucle de cette version.
fn played(style: Style) -> Vec<BTreeSet<&'static str>> {
    let (id, version, tempo) = (style.id(), described(style), style.tempo().default);
    (1..=LOOPS)
        .map(|i| {
            let code = format!("{id}-{version}-{}-{tempo}-{}-{}", i * 7_919, (i * 13) % 101, i % 12);
            let rhythm = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
            let heard = rhythm.tracks.iter().filter(|(_, notes)| !notes.is_empty());
            heard.map(|(key, _)| key.id()).collect()
        })
        .collect()
}

/// Ce que le moteur joue autrement que la carte ne le dit. Un son est obligatoire s'il joue dans chaque boucle.
fn contradictions(card: &str, style: Style) -> Vec<String> {
    let mut out = Vec::new();
    let low = low(style);
    if field(card, "Vraie basse") != Some(low) {
        out.push(format!("vraie basse : le moteur joue « {low} »"));
    }
    let with = |status: &str| -> BTreeSet<&'static str> {
        let rows = rows(card).into_iter().filter(|r| r.get(2) == Some(&status));
        rows.filter_map(|r| track(r[1])).map(TrackKey::id).collect()
    };
    let (must, may, loops) = (with("obligatoire"), with("possible"), played(style));
    let declared = style.tracks(described(style)).iter().map(|k| k.id());
    let all: BTreeSet<&str> = loops.iter().flatten().copied().chain(declared).collect();
    for key in all.union(&must) {
        let silent = loops.iter().filter(|l| !l.contains(key)).count();
        if !must.contains(key) && !may.contains(key) {
            out.push(format!("{key} : joué, pas permis par la carte"));
        } else if must.contains(key) != (silent == 0) {
            out.push(format!("{key} : obligatoire ou non ? absent de {silent} boucles"));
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

/// Un style validé, ou écrit dans le moteur unique, a sa carte ; seuls les validés d'avant les cartes attendent.
#[test]
fn every_validated_style_has_its_card() {
    let first = |l| str::split(l, ' ').next().unwrap_or_default().to_owned();
    let validated: BTreeSet<String> = listed(VALIDATED).map(first).collect();
    let waiting: BTreeSet<String> = listed(WITHOUT).map(str::to_owned).collect();
    let done: BTreeSet<String> = cards().into_iter().map(|c| c.0).collect();
    let maker: BTreeSet<String> = SHEETS.iter().map(|s| s.id.to_owned()).collect();
    let asked: BTreeSet<String> = validated.difference(&waiting).chain(&maker).cloned().collect();
    let missing: Vec<_> = asked.difference(&done).collect();
    assert!(missing.is_empty(), "{missing:?} : à décrire dans docs/cartes");
    let extra: Vec<_> = waiting
        .iter()
        .filter(|s| done.contains(*s) || !validated.contains(*s))
        .collect();
    assert!(extra.is_empty(), "{extra:?} : à retirer de sans_carte.txt");
}

#[test]
fn a_false_card_is_refused() {
    let trap = read(&folder().join("trap.md"));
    let cases = [
        ("basse : 808", "basse : log drum", "vraie basse"),
        ("- Vraie", "- Vraie basse : basse\n- Vraie", "vraie basse"),
        ("`perc` | possible", "`perc` | interdit", "perc : joué"),
        ("`perc` | possible", "`perc` | interdit", "interdits :"),
        ("`perc` | possible", "`perc` | obligatoire", "perc : obligatoire ou non"),
        ("`kick` | obligatoire", "`kick` | possible", "kick : obligatoire ou non"),
        (
            "`perc` | possible",
            "`cowbell` | obligatoire",
            "cowbell : obligatoire ou non",
        ),
        ("`perc` | possible", "`perc` | peut-être", "ligne mal écrite"),
        ("`perc`", "aucune", "perc : joué"),
        ("`perc`", "`snare`", "écrit deux fois"),
        ("`perc` | possible |", "`perc` |", "quatre cases attendues"),
        ("| Son |", "| Bruit |", "kick : joué"),
        ("aucun connu", "on ne sait pas", "interdits :"),
        ("../mesures/FORMES-ET-LIENS.md", "../mesures/RIEN.md", "son sans source"),
        ("../mesures/FORMES-ET-LIENS.md", "trap.md", "son sans source"),
        ("../mesures/FORMES-ET-LIENS.md", "https://", "son sans source"),
    ];
    for (from, to, why) in cases {
        assert!(trap.contains(from), "« {from} » n'est plus dans la carte");
        let found = faults(&trap.replacen(from, to, 1), Style::Trap);
        let caught = found.iter().any(|f| f.contains(why));
        assert!(caught, "« {to} » : attendu « {why} », trouvé {found:?}");
    }
}
