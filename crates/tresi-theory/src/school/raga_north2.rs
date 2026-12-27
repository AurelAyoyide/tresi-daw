//! Les fiches de Desh, Khamaj, Kafi, Bhairavi, Todi, Marwa et Puriya Dhanashri.

use super::raga_north::{g, l};
use super::raga_rules::Ornament::{Meend, Oscillation};
use super::raga_rules::RagaRules;

const WIKI: &str = "Wikipédia";

/// Les sept autres fiches.
pub const NORTH2: [RagaRules; 7] = [
    RagaRules {
        name: "Desh",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[2, 5, 7, 11, 0, 2, 10, 9, 7, 5, 4, 2], WIKI)],
        ornaments: &[g(Meend, 5, Some(2))],
        aroha: &[l(&[-1, 0, 2, 5, 7, 11, 12], WIKI)],
        avaroha: &[l(&[12, 10, 9, 7, 9, 5, 4, 2, 7, 5, 4, 2, 4, -1, 0], WIKI)],
        remarks: &[
            "Le meend de Ma à Re par Ga est « un des traits les plus vitaux » du raga",
            "Re est en avant, on s'y repose souvent ; Ni naturel en montant, komal en descendant",
            "La page donne deux heures différentes (encadré : 0 h-3 h ; texte : 21 h-0 h)",
        ],
        source: "Wikipédia (en), Desh (raga)",
    },
    RagaRules {
        name: "Khamaj",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[10, 9, 5, 7, 9, 5, 4], WIKI)],
        ornaments: &[],
        aroha: &[l(&[0, 4, 5, 7, 9, 11, 12], WIKI)],
        avaroha: &[l(&[12, 10, 9, 7, 5, 4, 2, 0], WIKI)],
        remarks: &[
            "Ni naturel en montant, Ni komal en descendant",
            "Aucun ornement donné ; le Mishra Khamaj est nommé, pas décrit",
        ],
        source: "Wikipédia (en), Khamaj",
    },
    RagaRules {
        name: "Kafi",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[5, 7, 9, 7, 5, 3, 2, 3, 2, 0, 10, 9, 0], WIKI)],
        ornaments: &[],
        aroha: &[l(&[0, 2, 3, 5, 7, 9, 10, 12], WIKI)],
        avaroha: &[l(&[12, 10, 9, 7, 5, 3, 2, 0], WIKI)],
        remarks: &[
            "Wikipédia donne Re pour samvadi ; crate::raga garde Sa (valeur d'usage) : les deux lectures existent",
            "Ga et Ni naturels sont parfois utilisés ; finir sur Re est caractéristique",
        ],
        source: "Wikipédia (en), Kafi (raga)",
    },
    RagaRules {
        name: "Bhairavi",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[10, 0, 3, 5, 8, 7, 3, 5, 3, 1, 0], WIKI)],
        ornaments: &[g(Oscillation, 1, None), g(Oscillation, 8, None)],
        aroha: &[l(&[0, 1, 3, 5, 7, 8, 10, 12], WIKI)],
        avaroha: &[l(&[12, 10, 8, 7, 5, 3, 1, 0], WIKI)],
        remarks: &[
            "L'oscillation de re et dha est « fortement recommandée »",
            "Re et Pa parfois sautés en montant, Ga parfois en descendant ; Ma est une note importante",
            "Sindhu Bhairavi : la même avec le Dha naturel en plus",
        ],
        source: "Wikipédia (en), Bhairavi (Hindustani) ; Bor et Rao 1999",
    },
    RagaRules {
        name: "Todi",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[1, 3, 1, 0], "Bor 1997")],
        ornaments: &[g(Oscillation, 1, None)],
        aroha: &[
            l(&[0, 1, 3, 6, 8, 11, 12], WIKI),
            l(&[-4, -1, 0, 1, 3, 6, 8, 11, 12], WIKI),
            l(&[0, 1, 3, 6, 8, 7, 6, 8, 11, 12], WIKI),
            l(&[0, 1, 3, 6, 7, 6, 8, 11, 12], WIKI),
        ],
        avaroha: &[
            l(&[12, 11, 8, 7, 6, 3, 1, 0], WIKI),
            l(&[12, 11, 8, 7, 6, 8, 6, 3, 1, 3, 1, 0], WIKI),
        ],
        remarks: &[
            "Re, ga et dha un peu bas, ma tivra très haut : la page ne chiffre pas l'écart",
            "Le texte dit Pa omis en montant, mais deux de ses montées le passent : pas de note interdite fixée",
            "Certains appellent Miyan ki Todi la Todi avec Pa (Kaufmann) ; montée parfois sans Sa, depuis Ni",
        ],
        source: "Wikipédia (en), Todi (raga)",
    },
    RagaRules {
        name: "Marwa",
        varjit_up: &[7],
        varjit_down: &[7],
        weak: &[],
        pakad: &[
            l(&[9, 6, 4, 1, 4, 6, 4, 1, 0], "Bhatkhande"),
            l(&[1, 4, 6, 9, 9, 6, 4, 1], "Patwardhan"),
        ],
        ornaments: &[],
        aroha: &[l(&[-1, 1, 4, 6, 9, 11, 13, 12], WIKI)],
        avaroha: &[l(&[13, 11, 9, 6, 4, 1, -1, -3, 0], WIKI)],
        remarks: &[
            "Pa « totalement interdit » ; Sa omis dans un taan, seulement en fin de phrase",
            "Le Ma est un ma tivratara (plus haut encore) ; Ni ne mène pas à Sa",
            "Patwardhan propose Dha pour vadi et Ga pour samvadi (Wikipédia : re komal et Dha)",
        ],
        source: "Wikipédia (en), Marva (raga)",
    },
    RagaRules {
        name: "Puriya Dhanashri",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(
            &[-1, 1, 4, 6, 1, 4, 7, 6, 8, 7, 6, 4, 6, 1, 4, 8, 6, 4, 1, 0],
            "Bhatkhande",
        )],
        ornaments: &[g(Meend, 1, Some(11))],
        aroha: &[
            l(&[-1, 1, 4, 6, 8, 11, 12], "Wikipédia (encadré)"),
            l(&[-1, 1, 4, 6, 8, 11, 13, 12], "Wikipédia (encadré)"),
        ],
        avaroha: &[
            l(&[12, 11, 8, 7, 6, 4, 1, 0], "Wikipédia (encadré)"),
            l(&[12, 11, 8, 7, 6, 4, 6, 1, 4, 1, 0], "Wikipédia (texte)"),
        ],
        remarks: &[
            "Pa rare en montant (montée à six notes) ; meend du re aigu au Ni du milieu",
            "M d N d S aigu pour monter à l'octave haute",
        ],
        source: "Wikipédia (en), Puriya Dhanashree",
    },
];
