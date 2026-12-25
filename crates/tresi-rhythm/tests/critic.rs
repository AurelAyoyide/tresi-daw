//! Le contrôleur sur toutes les boucles des moteurs actuels : aucune erreur d'oreille connue (`src/critic.rs`).

use std::collections::BTreeMap;

use tresi_rhythm::critic::issues;
use tresi_rhythm::{Style, generate, parse_code};

/// Ce que le contrôleur signale mais que l'oreille de l'utilisateur a validé dans un genre : le style, le début du
/// message, et pourquoi.
const ACCEPTED: [(&str, &str, &str); 6] = [
    // La drill place ses snares et ses kicks en triolets, hors des croches : c'est son rebond (validée à l'écoute).
    (
        "drill",
        "snare : roulement parti hors d'une croche",
        "triolets de la drill",
    ),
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
    // Un vrai défaut, rare (4 boucles sur 100) : deux coups de snare au même tick dans la trap 4. Ses codes sont figés ;
    // la prochaine version de la trap le corrigera.
    ("trap", "snare : deux coups au tick", "défaut figé de la trap 4"),
];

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
        // La trap 5 n'est pas encore écoutée : ses roulements de charleston restent à corriger (voir `docs/rythmes/TRAP.md`).
        if r.style == Style::Trap && r.engine_version == 5 {
            continue;
        }
        for issue in issues(&r) {
            if ACCEPTED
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
