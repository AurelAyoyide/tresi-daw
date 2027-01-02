//! La fiche d'identité d'un style du moteur commun : son code, son nom, sa famille, son tempo, ses versions.

use tresi_session::groove::Feel;

use crate::names::same_text;
use crate::style::TempoRange;
pub use crate::style::bpm;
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
    /// Une fiche par version du moteur, la première pour la version 1 ; les versions retirées n'en ont pas.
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

/// Les versions retirées : leur numéro reste pris, et les suivantes gardent le leur. `ukunder-3` recopiait onze morceaux
/// note par note.
const RETIRED: &[(&str, u32)] = &[("ukunder", 3)];

/// Combien de versions de ce style, jusqu'à `version` comprise, sont retirées.
const fn retired(id: &str, version: u32) -> u32 {
    let (mut i, mut many) = (0, 0);
    while i < RETIRED.len() {
        if same_text(RETIRED[i].0, id) && RETIRED[i].1 <= version {
            many += 1;
        }
        i += 1;
    }
    many
}

/// Vrai si cette version a été retirée.
pub(crate) const fn is_retired(id: &str, version: u32) -> bool {
    retired(id, version) > retired(id, version - 1)
}

impl Meta {
    /// La version actuelle (la dernière fiche).
    #[must_use]
    pub const fn version(&self) -> u32 {
        let mut v = retired(self.id, u32::MAX);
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
        let (mut i, mut v) = (0, 1 + retired(self.id, version));
        while v < version && i + 1 < self.specs.len() {
            i += 1;
            v += 1;
        }
        self.specs[i]
    }
}

#[cfg(test)]
mod tests {
    use super::is_retired;
    use crate::style::Style;
    use crate::world::World;

    #[test]
    fn no_code_plays_a_retired_version() {
        for style in Style::ALL {
            let Style::World(w) = style else { continue };
            let id = w.meta().id;
            let newest = crate::maker::newest(id, w.meta().version(), false);
            let kept: Vec<u32> = (1..=newest).filter(|&v| !is_retired(id, v)).collect();
            assert_eq!(style.accepted_versions(), kept, "{id}");
        }
    }

    #[test]
    fn a_retired_version_leaves_the_others_in_place() {
        let meta = World::named("ukunder").meta();
        let kept: Vec<u32> = (1..=5).filter(|&v| !is_retired(meta.id, v)).collect();
        assert_eq!((kept, meta.version()), (vec![1, 2, 4, 5], 4));
        for (version, place) in [(1, 0), (2, 1), (4, 2)] {
            assert!(std::ptr::eq(meta.spec(version), meta.specs[place]), "version {version}");
        }
    }
}
