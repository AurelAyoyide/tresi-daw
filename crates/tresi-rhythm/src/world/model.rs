//! Les modèles : pour certaines versions, le style n'a pas une seule fiche mais plusieurs, chacune calée sur un
//! vrai morceau ; chaque boucle en tire une sur sa graine, puis la fait varier comme d'habitude. Sans modèle, une
//! seule grille de départ donne des boucles cousines (l'écoute des Neptunes, 2026-12-28 : « ils se ressemblent
//! tous »).

use crate::settings::Settings;
use crate::styles::common::stream;
use crate::world::data::{
    brasil2, brega2, hyphy2, jerk2, jersey2, jersey3, mandelao2, memphis, memphis2, neptunes_models, newwest, newwest2,
    phonk2, phonk3, phonkus, pluggnb2, ratchet2, rnbwest, swag_models, swag3_models, ukunder2, ukunder3,
    westcoast_models,
};
use crate::world::meta::Meta;
use crate::world::spec::Spec;

/// Les modèles de chaque version qui en a : (style, version, fiches). La fiche de la version dans `Meta::specs`
/// est la première des fiches : elle donne les pistes exportées, les mêmes pour toutes (vérifié par un test).
pub const MODELS: &[(&str, u32, &[&Spec])] = &[
    ("neptunes", 4, neptunes_models::MODELS),
    ("swag", 2, swag_models::MODELS),
    ("swag", 3, swag3_models::MODELS),
    ("westcoast", 2, westcoast_models::MODELS),
    ("newwest", 1, newwest::MODELS),
    ("newwest", 2, newwest2::MODELS),
    ("ratchet", 2, ratchet2::MODELS),
    ("hyphy", 2, hyphy2::MODELS),
    ("jerseyclub", 2, jersey2::CLUB_MODELS),
    ("jerseydrill", 2, jersey2::DRILL_MODELS),
    ("jerseyclub", 3, jersey3::CLUB_MODELS_3),
    ("jerseydrill", 3, jersey3::DRILL_MODELS_3),
    ("funkcarioca", 2, brasil2::CARIOCA_MODELS),
    ("funkcent", 2, brasil2::CENT_MODELS),
    ("mandelao", 2, mandelao2::MANDELAO_MODELS),
    ("bregafunk", 2, brega2::BREGA_MODELS),
    ("brphonk", 2, phonk2::BR_MODELS),
    ("brphonk", 3, phonk3::BR_MODELS_3),
    ("driftphonk", 2, phonk2::DRIFT_MODELS),
    ("jerk", 2, jerk2::JERK_MODELS),
    ("pluggnb", 2, pluggnb2::PLUGGNB_MODELS),
    ("rnbwest", 1, rnbwest::RNBWEST_MODELS),
    ("memphis", 1, memphis::MEMPHIS90_MODELS),
    ("memphis", 2, memphis2::MEMPHIS90_MODELS_2),
    ("phonk", 2, phonkus::PHONK_US_MODELS),
    ("ukunder", 2, ukunder2::UKUNDER_MODELS),
    ("ukunder", 3, ukunder3::UKUNDER_MODELS_3),
];

/// Les modèles d'une version, vides s'il n'y en a pas.
#[must_use]
pub fn of(meta: &Meta, version: u32) -> &'static [&'static Spec] {
    let version = version.clamp(1, meta.version());
    MODELS
        .iter()
        .find(|(id, v, _)| *id == meta.id && *v == version)
        .map_or(&[], |(_, _, list)| list)
}

/// Le numéro du modèle qu'une boucle tire sur sa graine, s'il y a des modèles.
#[must_use]
pub fn index(meta: &Meta, settings: &Settings) -> Option<usize> {
    let n = u32::try_from(of(meta, settings.version).len())
        .ok()
        .filter(|&n| n > 0)?;
    usize::try_from(stream(settings, 0x57d0).next_u32() % n).ok()
}

/// La fiche d'une boucle : un modèle tiré sur la graine, ou la fiche de la version.
#[must_use]
pub fn pick(meta: &Meta, settings: &Settings) -> &'static Spec {
    index(meta, settings).map_or_else(|| meta.spec(settings.version), |i| of(meta, settings.version)[i])
}

#[cfg(test)]
mod tests {
    use super::MODELS;
    use crate::world::World;
    use crate::world::spec::{Bass, Spec};

    #[test]
    fn models_export_the_tracks_of_their_version() {
        for (id, version, list) in MODELS {
            let world = (0..World::COUNT).map(World::nth).find(|w| w.meta().id == *id);
            let meta = world.expect("style des modèles dans la table").meta();
            assert!(*version <= meta.version(), "{id} : version {version} absente");
            let first = meta.spec(*version);
            let same = |a: &Spec, b: &Spec| {
                a.swing == b.swing
                    && a.bass == b.bass
                    && a.parts
                        .iter()
                        .zip(b.parts)
                        .all(|(x, y)| x.steps == y.steps && x.fill == y.fill)
            };
            assert!(
                same(first, list[0]),
                "{id} : la fiche de la version est le premier modèle"
            );
            for spec in *list {
                assert_eq!(spec.tracks, first.tracks, "{id} : mêmes pistes pour tous les modèles");
                let keys: Vec<_> = spec.parts.iter().map(|p| p.key).collect();
                assert_eq!(
                    &keys[..],
                    &spec.tracks[..spec.parts.len()],
                    "{id} : pistes dans l'ordre"
                );
            }
        }
    }

    #[test]
    fn every_written_bass_is_in_order_and_fits_in_eight_bars() {
        /// Huit mesures, en sixièmes de double croche.
        const END: u16 = 8 * 16 * 6;
        let written: Vec<_> = MODELS
            .iter()
            .flat_map(|(id, _, list)| list.iter().map(move |spec| (id, spec.bass)))
            .filter_map(|(id, bass)| match bass {
                Bass::Written { notes } => Some((id, notes)),
                _ => None,
            })
            .collect();
        assert!(
            written.len() >= 11,
            "les onze morceaux de « Rebel » ont une basse écrite"
        );
        for (id, notes) in written {
            assert!(notes.iter().all(|&(at, len, _)| len > 0 && at + len <= END), "{id}");
            assert!(
                notes.windows(2).all(|n| n[0].0 + n[0].1 <= n[1].0),
                "{id} : notes qui se chevauchent"
            );
        }
    }
}
