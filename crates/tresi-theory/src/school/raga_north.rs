//! Les fiches de Yaman, Bhupali, Bhairav, Malkauns, Bhimpalasi, Bageshri et Darbari Kanada.

use super::raga_rules::Ornament::{Andolan, Grazed, Kan, Meend};
use super::raga_rules::{Gesture, Line, Ornament, RagaRules};

pub(super) const fn l(notes: &'static [i8], by: &'static str) -> Line {
    Line { notes, by }
}

pub(super) const fn g(kind: Ornament, from: u8, to: Option<u8>) -> Gesture {
    Gesture { kind, from, to }
}

const WIKI: &str = "Wikipédia";

/// Les sept premières fiches.
pub const NORTH: [RagaRules; 7] = [
    RagaRules {
        name: "Yaman",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[-1, 2, 4, 2, 0, 7, 6, 4, 2, 0], WIKI)],
        ornaments: &[],
        aroha: &[
            l(&[0, 2, 4, 6, 7, 9, 11, 12], WIKI),
            l(
                &[-1, 2, 4, 6, 9, 11, 12],
                "Bhatkhande : Sa et Pa souvent évités en montant",
            ),
        ],
        avaroha: &[l(&[12, 11, 9, 7, 6, 4, 2, 0], WIKI)],
        remarks: &[
            "Sa et Pa souvent omis ou faibles en montant aujourd'hui ; l'usage ancien ne le faisait pas forcément",
            "Le ma naturel, même rare, en fait un Yaman-Kalyan (Bhatkhande) ; la phrase Ga Ma Ga Re y suffit (Tembe)",
            "Notes clés : Ga et Ni (Bor, The Raga Guide)",
        ],
        source: "Wikipédia (en), Yaman (raga)",
    },
    RagaRules {
        name: "Bhupali",
        varjit_up: &[5, 11],
        varjit_down: &[5, 11],
        weak: &[],
        pakad: &[
            l(&[0, 2, 4, 2, 0, -3, 0, 2, 4], WIKI),
            l(&[4, 2, 7, 4, 4, 2, 0, 2, -3, 0], WIKI),
        ],
        ornaments: &[
            g(Meend, 0, Some(9)),
            g(Meend, 7, Some(4)),
            g(Grazed, 11, None),
            g(Grazed, 6, None),
        ],
        aroha: &[l(&[0, 2, 4, 7, 9, 12], WIKI)],
        avaroha: &[l(&[12, 9, 7, 4, 2, 0], WIKI)],
        remarks: &["Ni et ma tivra seulement effleurés (abhasi), jamais tenus"],
        source: "Wikipédia (en), Bhoopali ; notes interdites d'après Karhade 2011",
    },
    RagaRules {
        name: "Bhairav",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[4, 5, 8, 8, 7, 4, 5, 1, 1, 0], WIKI)],
        ornaments: &[],
        aroha: &[l(&[0, 1, 4, 5, 7, 8, 11, 12], WIKI)],
        avaroha: &[l(&[12, 11, 8, 7, 5, 4, 1, 0], WIKI)],
        remarks: &[
            "La page n'écrit pas les komal : les notes sont lues dans le thaat Bhairav",
            "Aucun ornement donné par la page",
        ],
        source: "Wikipédia (en), Bhairav (raga) ; Bor et Rao 1999",
    },
    RagaRules {
        name: "Malkauns",
        varjit_up: &[2, 7],
        varjit_down: &[2, 7],
        weak: &[],
        pakad: &[l(&[3, 5, 8, 5, 3, 5, 3, 0], WIKI)],
        ornaments: &[g(Andolan, 3, None), g(Andolan, 8, None)],
        aroha: &[l(&[-2, 0, 3, 5, 8, 10, 12], WIKI)],
        avaroha: &[l(&[12, 10, 8, 5, 3, 5, 3, 0], WIKI), l(&[12, 10, 8, 5, 3, 0], WIKI)],
        remarks: &[
            "Le ga komal est un ga sadharan, 316 cents au-dessus de Sa",
            "Meend, gamak et andolan ; ni murki ni khatka",
            "Le ni komal est la note de départ (graha)",
        ],
        source: "Wikipédia (en), Malkauns",
    },
    RagaRules {
        name: "Bhimpalasi",
        varjit_up: &[2, 9],
        varjit_down: &[],
        weak: &[2, 9],
        pakad: &[l(&[-2, 0, 5, 5, 3, 7, 5, 3, 2, 0], WIKI)],
        ornaments: &[
            g(Meend, 7, Some(3)),
            g(Meend, 5, Some(3)),
            g(Andolan, 3, None),
            g(Kan, 3, Some(5)),
            g(Kan, 10, Some(0)),
        ],
        aroha: &[l(&[-2, 0, 3, 5, 7, 10, 12], WIKI)],
        avaroha: &[l(&[12, 10, 9, 7, 5, 3, 2, 0], WIKI)],
        remarks: &[
            "S'arrêter sur Re ou Dha sonne mal (Bhatkhande) : glisser M g R S ou n D P M",
            "Dha s'atteint depuis Ni, Re depuis Ga",
        ],
        source: "Wikipédia (en), Bhimpalasi ; Bhatkhande",
    },
    RagaRules {
        name: "Bageshri",
        varjit_up: &[2, 7],
        varjit_down: &[],
        weak: &[],
        pakad: &[l(&[9, 10, 0, 5, 5, 7, 9, 5, 3, 2, 0], WIKI)],
        ornaments: &[],
        aroha: &[l(&[0, 3, 5, 9, 10, 12], WIKI)],
        avaroha: &[
            l(&[12, 10, 9, 5, 3, 2, 0], "Wikipédia, d'après tanarang.com"),
            l(&[12, 10, 9, 5, 7, 9, 3, 5, 3, 2, 0], "Wikipédia, d'après tanarang.com"),
        ],
        remarks: &[
            "La phrase signature est donnée sans octave : ses notes sont des classes de hauteur",
            "Une troisième descente de la page porte un « G » qu'elle n'explique pas : non reprise",
        ],
        source: "Wikipédia (en), Bageshri",
    },
    RagaRules {
        name: "Darbari Kanada",
        varjit_up: &[],
        varjit_down: &[],
        weak: &[],
        pakad: &[],
        ornaments: &[
            g(Andolan, 3, None),
            g(Andolan, 8, None),
            g(Kan, 3, Some(5)),
            g(Kan, 8, Some(10)),
        ],
        aroha: &[l(&[0, 2, 3, 5, 7, 8, 10, 12], "Wikipédia (encadré)")],
        avaroha: &[
            l(&[12, 8, 10, 7, 5, 7, 3, 5, 2, 0], "Wikipédia (encadré)"),
            l(&[12, 8, 10, 7, 5, 7, 3, 3, 5, 2, 0], "Wikipédia (section hindoustanie)"),
        ],
        remarks: &[
            "Andolan lent sur le ga komal en descendant ; meend et andolan plutôt que murki et khatka",
            "On s'attarde sur le dha komal grave ; l'improvisation vit surtout dans l'octave grave",
            "Aucune phrase signature donnée par la page",
        ],
        source: "Wikipédia (en), Darbari Kanada",
    },
];
