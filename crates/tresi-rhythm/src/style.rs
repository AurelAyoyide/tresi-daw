//! Les styles de la page Rythmique : préfixe du code, versions lues, plage de tempo, pistes, noms.

use crate::maturity::Maturity;
use crate::note::TrackKey;
use tresi_session::groove::Feel;

/// Un style de rythme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    /// UK drill (`drill-…` : le préfixe d'avant les sous-genres, gardé pour que les codes restent valides).
    UkDrill,
    /// Boom bap des années 90 (`boombap-…`).
    BoomBap,
    /// Trap d'Atlanta (`trap-…`).
    Trap,
    /// Hood trap (`hoodtrap-…`), pas fini, de la famille trap.
    HoodTrap,
    /// Rage underground (`rage-…`), pas fini.
    Rage,
    /// Super trap (`supertrap-…`), pas finie, de la famille trap.
    SuperTrap,
}

/// Plage de tempo d'un style, en BPM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TempoRange {
    /// Tempo minimum.
    pub min: u32,
    /// Tempo maximum.
    pub max: u32,
    /// Tempo par défaut.
    pub default: u32,
}

const FIVE_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::Perc,
    TrackKey::Bass808,
];
/// Les pistes du hood trap 1 à 4 : le 2 ajoute un clap, le 3 ne garde que le rebond, le 4 ajoute des effets (perc).
const HOOD_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::OpenHat,
    TrackKey::Bass808,
];
const HOOD2_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Clap,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::OpenHat,
    TrackKey::Bass808,
];
const HOOD3_TRACKS: &[TrackKey] = &[TrackKey::Kick, TrackKey::Snare, TrackKey::Clap, TrackKey::Bass808];
const HOOD4_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Snare,
    TrackKey::Clap,
    TrackKey::Perc,
    TrackKey::Bass808,
];
const SEVEN_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Clap,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::OpenHat,
    TrackKey::Perc,
    TrackKey::Bass808,
];

impl Style {
    /// Tous les styles, dans l'ordre de la page.
    pub const ALL: [Self; 6] = [
        Self::UkDrill,
        Self::BoomBap,
        Self::Trap,
        Self::HoodTrap,
        Self::Rage,
        Self::SuperTrap,
    ];

    /// Identifiant du style (`drill`, `boombap`, `trap`, `hoodtrap`, `rage`, `supertrap`), aussi préfixe de ses codes.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::UkDrill => "drill",
            Self::BoomBap => "boombap",
            Self::Trap => "trap",
            Self::HoodTrap => "hoodtrap",
            Self::Rage => "rage",
            Self::SuperTrap => "supertrap",
        }
    }

    /// Le style d'un préfixe de code.
    #[must_use]
    pub fn from_prefix(prefix: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.id() == prefix)
    }

    /// Nom du style dans les messages d'erreur de tempo.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::UkDrill => "drill",
            Self::BoomBap => "boom bap",
            Self::Trap => "trap",
            Self::HoodTrap => "hood trap",
            Self::Rage => "rage",
            Self::SuperTrap => "super trap",
        }
    }

    /// Partie du nom des fichiers exportés.
    #[must_use]
    pub const fn file(self) -> &'static str {
        match self {
            Self::UkDrill => "uk-drill",
            Self::BoomBap => "boom-bap",
            Self::Trap => "trap",
            Self::HoodTrap => "hood-trap",
            Self::Rage => "rage",
            Self::SuperTrap => "super-trap",
        }
    }

    /// Version actuelle du moteur du style.
    #[must_use]
    pub const fn version(self) -> u32 {
        match self {
            Self::Trap => 5,
            Self::BoomBap => 2,
            Self::UkDrill => 3,
            Self::HoodTrap => 4,
            Self::Rage | Self::SuperTrap => 1,
        }
    }

    /// Versions de code lues : les anciens codes rejouent leur boucle.
    #[must_use]
    pub const fn accepted_versions(self) -> &'static [u32] {
        match self {
            Self::Trap => &[1, 2, 3, 4, 5],
            Self::BoomBap => &[1, 2],
            Self::UkDrill => &[1, 2, 3],
            Self::HoodTrap => &[1, 2, 3, 4],
            Self::Rage | Self::SuperTrap => &[1],
        }
    }

    /// Plage de tempo.
    #[must_use]
    pub const fn tempo(self) -> TempoRange {
        match self {
            Self::UkDrill => TempoRange {
                min: 130,
                max: 155,
                default: 140,
            },
            Self::BoomBap => TempoRange {
                min: 80,
                max: 100,
                default: 90,
            },
            Self::Trap => TempoRange {
                min: 130,
                max: 160,
                default: 140,
            },
            // Les 10 grooves complets de JayStacks sont à 171 BPM, les 6 boucles audio de JSewell de 158 à 167.
            Self::HoodTrap => TempoRange {
                min: 140,
                max: 180,
                default: 165,
            },
            Self::Rage => TempoRange {
                min: 130,
                max: 170,
                default: 145,
            },
            // Les fichiers du kit vont de 105 à 200 BPM ; ses charlestons sont presque toutes à 144, ses claps à 156.
            Self::SuperTrap => TempoRange {
                min: 130,
                max: 170,
                default: 144,
            },
        }
    }

    /// Nombre de chiffres permis pour le tempo dans un code (le boom bap accepte deux chiffres).
    #[must_use]
    pub const fn tempo_digits(self) -> (usize, usize) {
        match self {
            Self::BoomBap => (2, 3),
            _ => (3, 3),
        }
    }

    /// Pistes du style, dans l'ordre de l'export (chacune son canal MIDI).
    #[must_use]
    pub const fn tracks(self, version: u32) -> &'static [TrackKey] {
        match self {
            Self::UkDrill | Self::BoomBap => FIVE_TRACKS,
            Self::HoodTrap if version == 1 => HOOD_TRACKS,
            Self::HoodTrap if version == 2 => HOOD2_TRACKS,
            Self::HoodTrap if version == 3 => HOOD3_TRACKS,
            Self::HoodTrap => HOOD4_TRACKS,
            Self::Trap | Self::Rage | Self::SuperTrap => SEVEN_TRACKS,
        }
    }

    /// Nom affiché de la piste `perc` (un shaker pour le boom bap, des effets pour le hood trap 4).
    #[must_use]
    pub const fn perc_name(self) -> &'static str {
        match self {
            Self::BoomBap => "Shaker",
            Self::HoodTrap => "FX",
            _ => "Perc",
        }
    }

    /// Nom affiché de la piste `bass808` (une basse pour le boom bap, pas une 808).
    #[must_use]
    pub const fn bass_name(self) -> &'static str {
        match self {
            Self::BoomBap => "Bass",
            _ => "808",
        }
    }

    /// Le ressenti de son groove : mi-vitesse (contretemps fort sur le 3) sauf le boom bap (2 et 4).
    #[must_use]
    pub const fn feel(self) -> Feel {
        match self {
            Self::BoomBap => Feel::Normal,
            Self::UkDrill | Self::Trap | Self::HoodTrap | Self::Rage | Self::SuperTrap => Feel::HalfTime,
        }
    }

    /// État du genre : boucle validée à l'écoute, ou pas finie.
    #[must_use]
    pub const fn maturity(self) -> Maturity {
        crate::maturity::of(self)
    }
}
