//! Le dossier `ecoute/` : ses boucles (les dossiers qui ont un `complet.mid`), et les avis qu'on y écrit.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Le dossier `ecoute/` le plus proche : dans le dossier courant ou un de ses parents, sinon à côté du programme.
pub fn find_ecoute() -> Option<PathBuf> {
    let from_cwd = std::env::current_dir().ok();
    let from_exe = std::env::current_exe().ok();
    [from_cwd, from_exe]
        .into_iter()
        .flatten()
        .flat_map(|start| start.ancestors().map(|a| a.join("ecoute")).collect::<Vec<_>>())
        .find(|p| p.is_dir())
}

/// Les boucles d'un dossier, triées par nom : chaque sous-dossier qui contient un `complet.mid`, et ceux d'un
/// dossier de style (`style/boucle`).
pub fn list(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for name in folders(dir) {
        let path = dir.join(&name);
        if is_loop(&path) {
            out.push(name);
        } else {
            let inside = folders(&path).into_iter().filter(|n| is_loop(&path.join(n)));
            out.extend(inside.map(|n| format!("{name}/{n}")));
        }
    }
    out.sort();
    out
}

/// Le dossier de style d'une boucle de [`list`] ; vide pour une boucle posée directement dans `ecoute/`.
pub fn style(name: &str) -> &str {
    name.split_once('/').map_or("", |(style, _)| style)
}

fn is_loop(dir: &Path) -> bool {
    dir.join("complet.mid").is_file()
}

/// Les noms des sous-dossiers ; aucun si `dir` ne se lit pas.
fn folders(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Ajoute un avis à `AVIS.md` dans `dir` : la date, la boucle, le verdict et la note libre.
pub fn review(dir: &Path, name: &str, good: bool, note: &str, sounds: &str) -> std::io::Result<PathBuf> {
    let path = dir.join("AVIS.md");
    let fresh = !path.exists();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
    if fresh {
        writeln!(
            file,
            "# Avis d'écoute\n\nUne ligne par avis, écrite par `tresi-lecteur`.\n"
        )?;
    }
    let verdict = if good { "c'est bon" } else { "pas bon" };
    let note = note.trim().replace('\n', " ");
    writeln!(
        file,
        "- {} · `{name}` · **{verdict}** · {note} · sons : {sounds}",
        today()
    )?;
    Ok(path)
}

/// La date du jour (temps universel), en `AAAA-MM-JJ`.
fn today() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, m, d) = civil(i64::try_from(secs / 86_400).unwrap_or_default());
    format!("{y:04}-{m:02}-{d:02}")
}

/// Le jour `days` après le 1er janvier 1970, en année, mois, jour (algorithme de H. Hinnant).
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::{civil, list, review, style};

    #[test]
    fn days_become_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_811), (2026, 12, 24));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }

    #[test]
    fn only_folders_with_a_complete_file_are_loops_and_reviews_add_up() {
        let dir = std::env::temp_dir().join("tresi-lecteur-test");
        let _ = std::fs::remove_dir_all(&dir);
        let made = [
            ("trap-01", true),
            ("vide", false),
            ("drill-02", true),
            ("jerk/jerk-01", true),
        ];
        for (name, complete) in made {
            std::fs::create_dir_all(dir.join(name)).expect("dossier");
            if complete {
                std::fs::write(dir.join(name).join("complet.mid"), b"MThd").expect("fichier");
            }
        }
        assert_eq!(list(&dir), ["drill-02", "jerk/jerk-01", "trap-01"]);
        assert_eq!((style("jerk/jerk-01"), style("trap-01")), ("jerk", ""));
        review(&dir, "trap-01", true, "la 808 tape", "kick A").expect("avis");
        let path = review(&dir, "drill-02", false, "trop chargé\nla snare", "kick B").expect("avis");
        let text = std::fs::read_to_string(path).expect("lecture");
        assert_eq!(text.matches("\n- ").count(), 2, "{text}");
        assert!(
            text.contains("`drill-02` · **pas bon** · trop chargé la snare · sons : kick B"),
            "{text}"
        );
    }
}
