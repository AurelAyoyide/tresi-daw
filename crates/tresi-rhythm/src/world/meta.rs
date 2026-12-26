//! La fiche d'identité d'un style du moteur commun : son code, son nom, sa famille, son tempo, ses versions.

use tresi_session::groove::Feel;

use crate::style::TempoRange;
use crate::world::spec::Spec;

/// La fiche d'identité d'un style.
#[derive(Debug)]
pub struct Meta {
    /// Préfixe de ses codes (`reggaeton`), en minuscules ASCII.
    pub id: &'static str,
    /// Son nom (`reggaeton`).
    pub label: &'static str,
    /// Sa famille de moteur (`dembow`), comme dans `docs/rythmes/CATALOGUE.md`.
    pub family: &'static str,
    /// Plage de tempo.
    pub tempo: TempoRange,
    /// Le ressenti : contretemps fort sur le 3 (mi-vitesse) ou sur le 2 et le 4.
    pub feel: Feel,
    /// Une fiche par version du moteur, la première pour la version 1.
    pub specs: &'static [&'static Spec],
    /// Ce qui manque avant de le dire fini.
    pub missing: &'static str,
    /// Le document qui le suit.
    pub doc: &'static str,
    /// Le nom de la piste `bass808` (`808`, `Bass`, `Log drum`).
    pub bass_name: &'static str,
    /// Le jour où l'utilisateur l'a validé à l'écoute, s'il l'a fait.
    pub validated_on: Option<&'static str>,
}

impl Meta {
    /// La version actuelle (la dernière fiche).
    #[must_use]
    pub const fn version(&self) -> u32 {
        let mut v = 0;
        let mut i = 0;
        while i < self.specs.len() {
            v += 1;
            i += 1;
        }
        v
    }

    /// La fiche d'une version lue (1 au moins, la dernière au plus).
    #[must_use]
    pub const fn spec(&self, version: u32) -> &'static Spec {
        let (mut i, mut v) = (0, 1);
        while v < version && i + 1 < self.specs.len() {
            i += 1;
            v += 1;
        }
        self.specs[i]
    }
}

/// Une plage de tempo.
#[must_use]
pub const fn bpm(min: u32, default: u32, max: u32) -> TempoRange {
    TempoRange { min, max, default }
}
