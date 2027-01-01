//! Le contrôleur sur toutes les boucles des moteurs actuels : aucune erreur d'oreille connue (`src/critic.rs`).

use std::collections::BTreeMap;

use tresi_rhythm::critic::issues;
use tresi_rhythm::{Style, generate, parse_code};

/// Ce que le contrôleur signale mais que l'oreille de l'utilisateur a validé dans un genre : le style, le début du
/// message, et pourquoi.
const ACCEPTED: [(&str, &str, &str); 6] = [
    // Le rap UK underground 3 rejoue la batterie de vrais morceaux : « Prague » roule dix fois sur sa charleston,
    // et « Cali Man » garde les deux mêmes mesures de bout en bout.
    ("ukunder", "hat : ", "charleston de « Prague »"),
    ("ukunder", "les quatre cellules", "morceaux en boucle de deux mesures"),
    // La drill place ses kicks en triolets, hors des croches : c'est son rebond (validée à l'écoute). Ses roulements
    // de snare, eux, partent d'une croche depuis la drill 4 (« un peu en retard ou en avance » à l'écoute).
    (
        "drill",
        "kick : roulement parti hors d'une croche",
        "triolets de la drill",
    ),
    // La rage roule beaucoup sur ses charlestons (validée le 2026-12-24).
    ("rage", "hat : ", "charlestons de la rage"),
    // La trap 4 (validée) roule sur ses charlestons depuis n'importe quelle double croche, souvent et parfois long ;
    // ses snares d'appel roulent aussi depuis un contretemps.
    ("trap", "hat : ", "charlestons de la trap"),
    (
        "trap",
        "snare : roulement parti hors d'une croche",
        "snares d'appel de la trap",
    ),
];

/// Un vrai défaut de la trap 4 (6,6 % des boucles) : deux coups de snare au même tick. Ses codes sont figés ; la
/// trap 6 le corrige.
const FROZEN_TRAP_4: &str = "snare : deux coups au tick";

/// Les codes à contrôler : 100 graines par style, aux trois Énergies ; la trap aussi dans sa version 4, la validée.
fn codes() -> Vec<String> {
    let mut out = Vec::new();
    for style in Style::ALL {
        let mut versions = vec![style.version()];
        if style == Style::Trap {
            versions.push(4);
        }
        for version in versions {
            for seed in 0..100u64 {
                let energy = [15, 50, 85][usize::try_from(seed % 3).unwrap_or_default()];
                let tempo = style.tempo().default;
                out.push(format!(
                    "{}-{version}-{}-{tempo}-{energy}-{}",
                    style.id(),
                    seed * 7_919 + 3,
                    seed % 12
                ));
            }
        }
    }
    out
}

#[test]
fn current_engines_make_no_known_mistake() {
    let mut found: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for code in codes() {
        let r = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
        for issue in issues(&r) {
            let frozen = r.style == Style::Trap && r.engine_version == 4 && issue.starts_with(FROZEN_TRAP_4);
            if frozen
                || ACCEPTED
                    .iter()
                    .any(|(s, m, _)| *s == r.style.id() && issue.starts_with(m))
            {
                continue;
            }
            let rule: String = issue.split(['(', ':']).take(2).collect::<Vec<_>>().join(":");
            found
                .entry(format!("{} · {rule}", r.style.id()))
                .or_insert((0, code.clone()))
                .0 += 1;
        }
    }
    let report: Vec<String> = found
        .iter()
        .map(|(k, (n, code))| format!("{n:5} {k} (ex. {code})"))
        .collect();
    assert!(found.is_empty(), "erreurs :\n{}", report.join("\n"));
}
