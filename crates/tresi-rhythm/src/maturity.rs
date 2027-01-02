//! L'état de chaque genre : sa boucle est-elle validée à l'écoute par l'utilisateur, ou pas finie ?
//!
//! « Fini » ne vaut que pour la boucle de rythme (8 mesures, ses pistes, ses règles). Ce qui viendra plus tard hors de
//! la boucle (arrangement, sons intégrés) est noté dans `later`, pour ne pas le perdre. `docs/ETAT-DES-GENRES.md` est écrit d'après
//! ce fichier (`tresi-ecoute etat`).

use crate::style::Style;

/// État d'un genre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maturity {
    /// Boucle validée à l'écoute par l'utilisateur.
    Finished {
        /// Date de la validation (confirmée par l'utilisateur).
        validated_on: &'static str,
        /// Ce qui reste à faire plus tard, hors de la boucle.
        later: &'static [&'static str],
    },
    /// Pas fini : ce qui manque, et la doc qui le détaille.
    Unfinished {
        /// Ce qui manque avant de dire le genre fini.
        missing: &'static str,
        /// Le document qui suit le genre.
        doc: &'static str,
    },
}

impl Maturity {
    /// Vrai si la boucle du genre est validée à l'écoute.
    #[must_use]
    pub const fn is_finished(self) -> bool {
        matches!(self, Self::Finished { .. })
    }

    /// Le badge affiché à côté du nom d'un genre pas encore validé à l'écoute : « bêta ». Aucun pour un genre fini.
    #[must_use]
    pub const fn badge(self) -> Option<&'static str> {
        match self {
            Self::Finished { .. } => None,
            Self::Unfinished { .. } => Some(BETA),
        }
    }
}

/// La rage : validée à l'écoute, kick supposé.
const RAGE: Maturity = Maturity::Finished {
    validated_on: "2026-12-26",
    later: &[
        ARRANGEMENT,
        "kick supposé (aucun des deux kits mesurés n'a de MIDI de kick), accepté à l'écoute",
        "le lead de synthé, qui fait l'écart avec les type beats : chantier de la mélodie",
    ],
};

/// Le badge des genres pas encore validés à l'écoute.
pub const BETA: &str = "bêta";

const ARRANGEMENT: &str = "arrangement (intro, refrain, crash, toms)";

/// Ce qui reste à faire pour un style du catalogue validé.
const CATALOGUE_LATER: &[&str] = &[
    ARRANGEMENT,
    "sons intégrés",
    "formes plus longues que 8 mesures (roulements de transition, solos)",
];

/// Un style du catalogue : fini s'il a sa date de validation.
const fn world(meta: &crate::world::Meta) -> Maturity {
    match meta.validated_on {
        Some(validated_on) => Maturity::Finished {
            validated_on,
            later: CATALOGUE_LATER,
        },
        None => Maturity::Unfinished {
            missing: meta.missing,
            doc: meta.doc,
        },
    }
}

impl Style {
    /// Le nom du style à afficher, avec son badge « bêta » s'il n'est pas encore validé à l'écoute.
    #[must_use]
    pub fn display_name(self) -> String {
        match self.maturity().badge() {
            Some(badge) => format!("{} ({badge})", self.label()),
            None => self.label().to_owned(),
        }
    }
}

pub(crate) const fn of(style: Style) -> Maturity {
    match style {
        Style::UkDrill => Maturity::Finished {
            validated_on: "2026-12-26",
            later: &[ARRANGEMENT, "sons intégrés pas encore validés à l'écoute"],
        },
        Style::BoomBap => Maturity::Finished {
            validated_on: "2026-12-23",
            later: &[ARRANGEMENT, "sons intégrés réglés à l'oreille, pas mesurés"],
        },
        Style::Trap => Maturity::Finished {
            validated_on: "2027-01-02",
            later: &[ARRANGEMENT, "sons intégrés"],
        },
        Style::HoodTrap => Maturity::Finished {
            validated_on: "2026-12-26",
            later: &[
                ARRANGEMENT,
                "deux kits (JayStacksBeats, JSewell Beats), sans morceau titré",
            ],
        },
        Style::SuperTrap => Maturity::Finished {
            validated_on: "2026-12-26",
            later: &[
                ARRANGEMENT,
                "un seul kit (DEMON DRUMS), sans morceau titré ni kick : le kick est supposé, accepté à l'écoute",
            ],
        },
        Style::Rage => RAGE,
        Style::World(w) => world(w.meta()),
    }
}
