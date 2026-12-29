//! Les fiches de style de Tresi.
//!
//! Une fiche réunit tout ce qui décrit un style pour la mélodie : son groove, ses gammes, ses suites d'accords, la
//! disposition de ses accords, le ressenti de sa mélodie, le jeu de ses instruments et le rôle de chaque couche. Ajouter un style, c'est écrire
//! une fiche, et rien d'autre : les tests vérifient chaque fiche.
//!
//! Chaque valeur dit d'où elle vient : [`record::Provenance::Measured`] (mesurée sur des boucles ou dans le moteur 47,
//! avec la source en commentaire) ou [`record::Provenance::Convention`] (usage de production, à régler à l'écoute).

mod phrasing;
pub mod play;
pub mod record;
mod records;

pub use record::{Family, Style};

/// Un style qui a une fiche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StyleId {
    /// UK drill, de la famille drill. Ses codes de rythme gardent le préfixe `drill-`.
    UkDrill,
    /// Boom bap des années 90.
    BoomBap,
    /// Trap d'Atlanta.
    Trap,
    /// Hood trap, de la famille trap (pas fini : sa rythmique n'est pas encore écoutée).
    HoodTrap,
    /// Super trap, de la famille trap (pas finie : sa rythmique n'est pas encore écoutée).
    SuperTrap,
    /// Plugg et rage (pas finie : sa rythmique non plus).
    Rage,
    /// 2000s swag, de la famille rap 2000 (pas fini : ni sa rythmique ni sa mélodie ne sont écoutées).
    Swag,
}

impl StyleId {
    /// Tous les styles qui ont une fiche.
    pub const ALL: [Self; 7] = [
        Self::UkDrill,
        Self::BoomBap,
        Self::Trap,
        Self::HoodTrap,
        Self::Rage,
        Self::SuperTrap,
        Self::Swag,
    ];

    /// Sa fiche.
    #[must_use]
    pub const fn style(self) -> &'static Style {
        match self {
            Self::UkDrill => &records::UK_DRILL,
            Self::BoomBap => &records::BOOM_BAP,
            Self::Trap => &records::TRAP,
            Self::HoodTrap => &records::HOOD_TRAP,
            Self::SuperTrap => &records::SUPER_TRAP,
            Self::Rage => &records::RAGE,
            Self::Swag => &records::SWAG,
        }
    }

    /// Sa famille.
    #[must_use]
    pub const fn family(self) -> Family {
        self.style().family
    }

    /// Le style dont le nom stable est `name` (« ukdrill », « boombap », « trap », « hoodtrap », « rage », « supertrap », « swag »).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.style().name == name)
    }
}

impl Family {
    /// Ses styles, dans l'ordre de [`StyleId::ALL`].
    pub fn members(self) -> impl Iterator<Item = StyleId> {
        StyleId::ALL.into_iter().filter(move |id| id.family() == self)
    }
}
