//! Les styles de la page Rythmique : préfixe du code, versions lues, plage de tempo, pistes, noms.

use crate::maturity::Maturity;
use crate::note::TrackKey;
use crate::tracks::{FIVE_TRACKS, HOOD_TRACKS, HOOD2_TRACKS, HOOD3_TRACKS, HOOD4_TRACKS, HOOD5_TRACKS, SEVEN_TRACKS};
use crate::world::{World, is_retired};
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
    /// Hood trap (`hoodtrap-…`), de la famille trap.
    HoodTrap,
    /// Rage underground (`rage-…`).
    Rage,
    /// Super trap (`supertrap-…`), de la famille trap.
    SuperTrap,
    /// Un style du catalogue, joué par le moteur commun (`crate::world`).
    World(World),
}

/// Les six premiers styles, chacun son moteur.
const FIRST: [Style; 6] = [
    Style::UkDrill,
    Style::BoomBap,
    Style::Trap,
    Style::HoodTrap,
    Style::Rage,
    Style::SuperTrap,
];

/// Les numéros de version des styles du moteur commun.
const VERSIONS: [u32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
/// Les mêmes pour le rap UK underground, dont la version 3 est retirée (`world::is_retired`).
const WITHOUT_3: [u32; 8] = [1, 2, 4, 5, 6, 7, 8, 9];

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

/// Une plage de tempo : le plus lent, celui par défaut, le plus rapide.
#[must_use]
pub const fn bpm(min: u32, default: u32, max: u32) -> TempoRange {
    TempoRange { min, max, default }
}

impl Style {
    /// Tous les styles, dans l'ordre de la page : les six premiers, puis ceux du catalogue.
    pub const ALL: [Self; 6 + World::COUNT] = {
        let mut all = [Self::UkDrill; 6 + World::COUNT];
        let mut i = 0;
        while i < all.len() {
            all[i] = if i < 6 {
                FIRST[i]
            } else {
                Self::World(World::nth(i - 6))
            };
            i += 1;
        }
        all
    };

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
            Self::World(w) => w.meta().id,
        }
    }

    /// Le style d'un préfixe de code.
    #[must_use]
    pub fn from_prefix(prefix: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.id() == prefix)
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
            Self::World(w) => w.meta().label,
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
            Self::World(w) => w.meta().id,
        }
    }

    /// Version actuelle du moteur du style.
    #[must_use]
    pub const fn version(self) -> u32 {
        match self {
            Self::UkDrill | Self::SuperTrap => 4,
            Self::Trap => 9,
            Self::HoodTrap => 6,
            Self::BoomBap | Self::Rage => 2,
            Self::World(w) => crate::maker::newest(w.meta().id, w.meta().version(), true),
        }
    }

    /// Versions de code lues : les anciens codes rejouent leur boucle.
    #[must_use]
    pub const fn accepted_versions(self) -> &'static [u32] {
        match self {
            Self::UkDrill | Self::SuperTrap => &[1, 2, 3, 4],
            Self::Trap => &[1, 2, 3, 4, 5, 6, 7, 9], // 9 : moteur unique, 8 reste refusé
            Self::HoodTrap => &[1, 2, 3, 4, 5, 6],
            Self::BoomBap | Self::Rage => &[1, 2],
            // Après les fiches de `world`, celles du moteur unique, même pas encore validées : il faut pouvoir les écouter.
            Self::World(w) => {
                let newest = crate::maker::newest(w.meta().id, w.meta().version(), false);
                if is_retired(w.meta().id, 3) {
                    WITHOUT_3.split_at(newest as usize - 1).0
                } else {
                    VERSIONS.split_at(newest as usize).0
                }
            }
        }
    }

    /// Plage de tempo.
    #[must_use]
    pub const fn tempo(self) -> TempoRange {
        match self {
            Self::UkDrill => bpm(130, 140, 155),
            Self::BoomBap => bpm(80, 90, 100),
            Self::Trap => crate::maker::data::trap9::SHEET.tempo.value,
            // Les 10 grooves complets de JayStacks sont à 171 BPM, les 6 boucles audio de JSewell de 158 à 167.
            Self::HoodTrap => bpm(140, 165, 180),
            Self::Rage => bpm(130, 145, 170),
            // Les fichiers du kit vont de 105 à 200 BPM ; ses charlestons sont presque toutes à 144, ses claps à 156.
            Self::SuperTrap => bpm(130, 144, 170),
            Self::World(w) => w.meta().tempo,
        }
    }

    /// Nombre de chiffres permis pour le tempo dans un code (le boom bap accepte deux chiffres).
    #[must_use]
    pub const fn tempo_digits(self) -> (usize, usize) {
        match self {
            Self::BoomBap => (2, 3),
            Self::World(w) if w.meta().tempo.min < 100 => (2, 3),
            _ => (3, 3),
        }
    }

    /// Pistes du style, dans l'ordre de l'export (chacune son canal MIDI).
    #[must_use]
    pub const fn tracks(self, version: u32) -> &'static [TrackKey] {
        if let Some(tracks) = crate::maker::tracks(self.id(), version) {
            return tracks;
        }
        match self {
            Self::UkDrill | Self::BoomBap => FIVE_TRACKS,
            Self::HoodTrap if version == 1 => HOOD_TRACKS,
            Self::HoodTrap if version == 2 => HOOD2_TRACKS,
            Self::HoodTrap if version == 3 => HOOD3_TRACKS,
            Self::HoodTrap if version == 4 => HOOD4_TRACKS,
            Self::HoodTrap => HOOD5_TRACKS, // 5 et 6
            Self::Trap | Self::Rage | Self::SuperTrap => SEVEN_TRACKS,
            Self::World(w) => w.meta().spec(version).tracks,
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
            Self::World(w) => w.meta().bass_name,
            _ => "808",
        }
    }

    /// Le ressenti de son groove : mi-vitesse (contretemps fort sur le 3) sauf le boom bap (2 et 4).
    #[must_use]
    pub const fn feel(self) -> Feel {
        match self {
            Self::BoomBap => Feel::Normal,
            Self::UkDrill | Self::Trap | Self::HoodTrap | Self::Rage | Self::SuperTrap => Feel::HalfTime,
            Self::World(w) => w.meta().feel,
        }
    }

    /// État du genre : boucle validée à l'écoute, ou pas finie.
    #[must_use]
    pub const fn maturity(self) -> Maturity {
        crate::maturity::of(self)
    }
}
