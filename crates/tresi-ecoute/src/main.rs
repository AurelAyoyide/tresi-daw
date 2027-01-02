//! `tresi-ecoute [dossier] [boucles] [style] [tempos] [défaut]` : écrit, pour chaque style (ou le seul `style` donné, par
//! exemple `hoodtrap`), des boucles complètes en fichiers MIDI (batterie, basse partagée, mélodie principale, accords
//! et couches du style), pour les juger à l'écoute. `tempos` (par exemple `145,155,165`) fait tourner les boucles
//! sur ces tempos ; sans lui, chaque style joue à son tempo par défaut. Les boucles d'avant du dossier sont effacées
//! d'abord : il ne reste que les nouvelles. `défaut` (un bout du message du contrôleur, par exemple `plus d'une noire`)
//! ne garde que les boucles qui ont ce défaut ; `tempos` peut alors valoir `-`.
//!
//! Pour un style du catalogue (`reggaeton`…), ou `catalogue` pour tous, seule la batterie s'écrit (avec sa basse) :
//! ces styles n'ont pas de fiche de mélodie. `batterie:swag` fait de même pour un style du catalogue qui en a une.
//!
//! `tresi-ecoute <dossier neuf> <paires> aveugle:trap:7:9 <corrigé>` mêle deux versions sous des noms neutres et écrit qui
//! est qui dans le fichier `corrigé`. Rien n'est effacé.
//!
//! `tresi-ecoute <dossier> <boucles> cote:trap:7:9` écrit les mêmes boucles dans plusieurs versions. Rien n'est effacé.
//!
//! `tresi-ecoute etat` écrit la page d'état des genres (`docs/ETAT-DES-GENRES.md`).

mod aveugle;
mod batterie;
mod cote;
mod etat;
mod midi;
mod session;
mod tracks;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use tresi_style::StyleId;

/// Le guide posé dans le dossier d'écoute.
const GUIDE: &str = "Chaque dossier est une boucle de 8 mesures.

complet.mid : toute la boucle, une piste par instrument.

Les fichiers numérotés : un instrument chacun, avec le tempo. La batterie (kick, snare ou clap, hihat...), la 808
ou la basse, la melodie, les accords, puis les couches qui jouent dans cette boucle : contre-melodie, nappe, arpege,
doublure (selon le style et l'Energie, toutes ne jouent pas). Dans FL Studio, glisse chaque fichier sur le canal du
son choisi.

Partout, chaque coup de batterie est au C5 (do central), la note où un one-shot sonne à sa hauteur d'origine. La 808
(ou la basse du boom bap) est écrite pour un sample accordé sur do : si elle sonne trop haut ou trop bas avec ton
sample, transpose-la d'une octave.

Les glisses de la basse sont ecrits comme dans FL : la note d'ou elle glisse se prolonge sous la suivante (les deux
notes se chevauchent). Apres un silence, une petite note d'appui ouvre le glisse, et la vraie note part juste apres :
c'est voulu. Pour les entendre, regle le canal de la 808 en Mono et coche Porta (FL :
reglages du canal, onglet des fonctions diverses, zone Polyphony) ; le bouton du temps de portamento regle la duree
du glisse. Sans ca, les notes qui se chevauchent sonnent ensemble. La melodie reste droite, sans glisse ni vibrato,
comme le veut le style.
";

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("etat") {
        return etat::run();
    }
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().unwrap_or_else(|| "ecoute".to_owned()));
    let loops: u64 = args.next().and_then(|n| n.parse().ok()).unwrap_or(6);
    let name = args.next();
    if let Some(done) = aveugle::compare(&folder, loops, name.as_deref(), &mut args) {
        return done;
    }
    let drums = name.as_deref().and_then(|n| n.strip_prefix("batterie:"));
    let Some(styles) = styles(name.as_deref()).filter(|_| drums.is_none()) else {
        let name = drums.or(name.as_deref());
        return drums_only(&folder, loops, name, args.next(), args.next().as_deref());
    };
    let tempos = tempos(args.next());
    let only = args.next();
    if let Err(error) = prepare(&folder) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    for id in styles {
        let tempo_of = |index: u64| {
            (!tempos.is_empty()).then(|| tempos[usize::try_from(index).unwrap_or_default() % tempos.len()])
        };
        let risk = |index: u64| session::risk(id, index, tempo_of(index));
        for index in riskiest(id.style().name, loops, &risk, &|_| None, only.as_deref()) {
            match session::write(id, index, &folder, tempo_of(index)) {
                Ok(path) => println!("{}", path.display()),
                Err(error) => {
                    eprintln!("{} {index} : {error}", id.style().name);
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    ExitCode::SUCCESS
}

/// Les tempos écrits `145,155,165` ; aucun si l'argument manque.
fn tempos(text: Option<String>) -> Vec<u32> {
    text.map_or_else(Vec::new, |t| {
        t.split(',').filter_map(|x| x.trim().parse().ok()).collect()
    })
}

/// Crée le dossier d'écoute, efface les anciennes boucles et écrit le guide.
fn prepare(folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("impossible de créer {} : {e}", folder.display()))?;
    clear(folder).map_err(|e| {
        format!(
            "impossible d'effacer les anciennes boucles de {} : {e}",
            folder.display()
        )
    })?;
    std::fs::write(folder.join("LISEZMOI.txt"), GUIDE).map_err(|e| format!("impossible d'écrire le guide : {e}"))
}

/// Les `loops` boucles à écouter : parmi cinq fois plus de candidates, celles dont la batterie risque le plus à
/// l'oreille (roulements, coups hors de la grille, ouvertes). Une candidate avec une erreur connue est signalée et
/// passe devant les autres. Avec `only`, seules les boucles dont une erreur contient ce texte, parmi deux cents fois
/// plus de candidates. Quand la version a des modèles (`tresi_rhythm::model_of`), la plus risquée de chaque modèle
/// passe d'abord : un modèle droit et vide (« Grindin' ») ne risque rien et ne serait jamais écouté.
fn riskiest(name: &str, loops: u64, risk: &Risk<'_>, model: &Model<'_>, only: Option<&str>) -> Vec<u64> {
    let pool = if only.is_some() { 200 * loops } else { 5 * loops };
    let mut scored: Vec<(u32, u64)> = (0..pool)
        .filter_map(|index| match risk(index) {
            Ok((risk, mut issues)) => {
                if let Some(text) = only {
                    issues.retain(|i| i.contains(text));
                    if issues.is_empty() {
                        return None;
                    }
                }
                let flagged = u32::try_from(issues.len()).unwrap_or(u32::MAX);
                for issue in issues {
                    eprintln!("{name} {index} : erreur connue : {issue}");
                }
                Some((risk.saturating_add(flagged.saturating_mul(1_000)), index))
            }
            Err(error) => {
                eprintln!("{name} {index} : {error}");
                None
            }
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut picked = spread(&scored, usize::try_from(loops).unwrap_or(usize::MAX), model);
    picked.sort_unstable();
    picked
}

/// Les `n` premières candidates (déjà triées), la première de chaque modèle d'abord.
fn spread(scored: &[(u32, u64)], n: usize, model: &Model<'_>) -> Vec<u64> {
    let mut seen = Vec::new();
    let mut picked: Vec<u64> = Vec::new();
    for &(_, i) in scored {
        if let Some(m) = model(i).filter(|m| !seen.contains(m)) {
            seen.push(m);
            picked.push(i);
        }
    }
    picked.truncate(n);
    for &(_, i) in scored {
        if picked.len() >= n {
            break;
        }
        if !picked.contains(&i) {
            picked.push(i);
        }
    }
    picked
}

/// Le modèle d'une boucle, s'il y en a.
type Model<'a> = dyn Fn(u64) -> Option<usize> + 'a;

/// Ce que risque une boucle à l'oreille, et ses erreurs connues.
type Risk<'a> = dyn Fn(u64) -> Result<(u32, Vec<String>), String> + 'a;

/// La batterie seule des styles du catalogue : `catalogue` pour tous, ou un seul par son préfixe (`reggaeton`).
fn drums_only(folder: &Path, loops: u64, name: Option<&str>, tempos: Option<String>, only: Option<&str>) -> ExitCode {
    let styles: Vec<tresi_rhythm::Style> = tresi_rhythm::Style::ALL
        .into_iter()
        .filter(|s| matches!(s, tresi_rhythm::Style::World(_)))
        .filter(|s| name.is_some_and(|n| n == "catalogue" || n == s.id()))
        .collect();
    if styles.is_empty() {
        eprintln!("style inconnu");
        return ExitCode::FAILURE;
    }
    let tempos = self::tempos(tempos);
    if let Err(error) = prepare(folder) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    for style in styles {
        let tempo_of = |index: u64| {
            (!tempos.is_empty()).then(|| tempos[usize::try_from(index).unwrap_or_default() % tempos.len()])
        };
        let risk = |index: u64| batterie::risk(style, index, tempo_of(index));
        let model = |index: u64| batterie::model(style, index, tempo_of(index));
        for index in riskiest(style.id(), loops, &risk, &model, only) {
            match batterie::write(style, index, folder, tempo_of(index)) {
                Ok(path) => println!("{}", path.display()),
                Err(error) => {
                    eprintln!("{} {index} : {error}", style.id());
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    ExitCode::SUCCESS
}

/// Les styles à écrire : tous, ou le seul nommé (`hoodtrap`…) ; rien si le nom est inconnu.
fn styles(only: Option<&str>) -> Option<Vec<StyleId>> {
    let styles: Vec<StyleId> = StyleId::ALL
        .into_iter()
        .filter(|id| only.is_none_or(|name| name == id.style().name))
        .collect();
    (!styles.is_empty()).then_some(styles)
}

/// Efface les boucles d'une écoute précédente : chaque sous-dossier de `folder` qui contient un `complet.mid`. Le reste
/// du dossier ne bouge pas. Rend le nombre de boucles effacées.
fn clear(folder: &Path) -> std::io::Result<usize> {
    let mut gone = 0;
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() && path.join("complet.mid").is_file() {
            std::fs::remove_dir_all(&path)?;
            gone += 1;
        }
    }
    Ok(gone)
}

#[cfg(test)]
mod tests {
    use super::clear;

    #[test]
    fn only_old_loops_are_cleared() {
        let root = std::env::temp_dir().join(format!("tresi-ecoute-clear-{}", std::process::id()));
        let (old, other) = (root.join("trap-01"), root.join("mes-notes"));
        std::fs::create_dir_all(&old).expect("dossier");
        std::fs::create_dir_all(&other).expect("dossier");
        std::fs::write(old.join("complet.mid"), b"x").expect("fichier");
        std::fs::write(other.join("idee.txt"), b"x").expect("fichier");
        std::fs::write(root.join("LISEZMOI.txt"), b"x").expect("fichier");
        assert_eq!(clear(&root).expect("effacé"), 1);
        assert!(!old.exists() && other.join("idee.txt").exists() && root.join("LISEZMOI.txt").exists());
        std::fs::remove_dir_all(&root).expect("nettoyage");
    }
}
