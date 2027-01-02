//! Les recettes : pour certaines versions, la batterie n'est pas une fiche toute faite mais se compose ingrédient par
//! ingrédient (le socle, le kick, la charleston, chaque petit son, la 808, la fin de phrase), chacun tiré à part sur
//! la graine. Le moteur connaît ainsi les façons de faire d'un genre et les assemble, au lieu de rejouer des morceaux.

use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::note::TrackKey;
use crate::settings::Settings;
use crate::styles::common::stream;
use crate::world::data::brasil2::off;
use crate::world::data::grid::{LOUD, MID, SOFT};
use crate::world::data::{
    afrohouse2, coupedecale2, crunk2, crunk3, dnb2, drift4, driftfunk, gqom2, gqom3, house2, house3, kompa2, kompa3,
    lofi2, lofi3, mcgregor2, memphis4, pluggnb4, swag5, techhouse2, threestep2, threestep3, uk3, ukgarage2, ukunder4,
};
use crate::world::meta::Meta;
use crate::world::spec::{Bass, Fill, Part, cell};

/// Une façon de faire un ingrédient : son poids au tirage et les pistes qu'elle joue (aucune : l'ingrédient est
/// absent de la boucle).
#[derive(Debug)]
pub struct Choice {
    /// Poids au tirage.
    pub weight: u8,
    /// Les pistes jouées.
    pub parts: &'static [Part],
}

/// Une fin de phrase : le remplissage posé sur une piste du socle.
#[derive(Debug)]
pub struct Ending {
    /// Poids au tirage.
    pub weight: u8,
    /// La piste remplie.
    pub key: TrackKey,
    /// Le remplissage (`Fill::None` : la phrase finit sans).
    pub fill: Fill,
}

/// La recette d'une version. Une piste n'appartient qu'à un ingrédient (test).
#[derive(Debug)]
pub struct Recipe {
    /// Les pistes exportées, dans l'ordre, la basse en dernier.
    pub tracks: &'static [TrackKey],
    /// Les ingrédients, chacun avec ses façons de faire.
    pub ingredients: &'static [&'static [Choice]],
    /// Les lignes de basse et leurs poids.
    pub basses: &'static [(u8, Bass)],
    /// Les fins de phrase.
    pub endings: &'static [Ending],
}

/// Une façon de faire.
#[must_use]
pub const fn way(weight: u8, parts: &'static [Part]) -> Choice {
    Choice { weight, parts }
}

/// Un coup de grosse caisse, de clap ou de cloche.
#[must_use]
pub const fn hard(key: TrackKey, steps: [u8; 32]) -> Part {
    cell(key, steps, LOUD, MID)
}

/// Une charleston ou un petit son.
#[must_use]
pub const fn light(key: TrackKey, steps: [u8; 32]) -> Part {
    cell(key, steps, MID, SOFT)
}

/// Une fin de phrase.
#[must_use]
pub const fn ending(weight: u8, key: TrackKey, fill: Fill) -> Ending {
    Ending { weight, key, fill }
}

/// Les recettes : (style, version, recette).
pub const RECIPES: &[(&str, u32, &Recipe)] = &[
    ("ukunder", 4, &ukunder4::RECIPE),
    ("driftphonk", 4, &drift4::RECIPE),
    ("driftfunk", 1, &driftfunk::RECIPE),
    ("crunk", 2, &crunk2::RECIPE),
    ("lofi", 2, &lofi2::RECIPE),
    ("threestep", 2, &threestep2::RECIPE),
    ("gqom", 2, &gqom2::RECIPE),
    ("house", 2, &house2::RECIPE),
    ("afrohouse", 2, &afrohouse2::RECIPE),
    ("techhouse", 2, &techhouse2::RECIPE),
    ("ukgarage", 2, &ukgarage2::RECIPE),
    ("dnb", 2, &dnb2::RECIPE),
    ("kompa", 2, &kompa2::RECIPE),
    ("crunk", 3, &crunk3::RECIPE),
    ("lofi", 3, &lofi3::RECIPE),
    ("threestep", 3, &threestep3::RECIPE),
    ("gqom", 3, &gqom3::RECIPE),
    ("house", 3, &house3::RECIPE),
    ("afrohouse", 3, &afrohouse2::RECIPE),
    ("techhouse", 3, &house3::TECH_RECIPE),
    ("ukgarage", 3, &uk3::GARAGE_RECIPE),
    ("dnb", 3, &uk3::DNB_RECIPE),
    ("kompa", 3, &kompa3::RECIPE),
    ("memphis", 4, &memphis4::RECIPE),
    ("pluggnb", 4, &pluggnb4::RECIPE),
    ("swag", 5, &swag5::RECIPE),
    ("driftphonk", 5, &drift4::RECIPE),
    ("dancehallmcgregor", 2, &mcgregor2::RECIPE),
    ("coupedecale", 2, &coupedecale2::RECIPE),
];

/// La recette d'une version, s'il y en a une.
#[must_use]
pub fn of(meta: &Meta, version: u32) -> Option<&'static Recipe> {
    let version = version.clamp(1, meta.version());
    RECIPES
        .iter()
        .find(|(id, v, _)| *id == meta.id && *v == version)
        .map(|(_, _, recipe)| *recipe)
}

/// Vrai si la version promet un kick sur le premier pas (un poids de 100) : sa fiche le dit et, quand elle se compose
/// en recette, aucune façon du kick ne le retire.
#[must_use]
pub fn promises_kick_on_one(meta: &Meta, version: u32) -> bool {
    let on_one = |p: &Part| p.key != TrackKey::Kick || p.steps[0] == 100;
    let ways_keep_it = of(meta, version).is_none_or(|recipe| {
        recipe
            .ingredients
            .iter()
            .copied()
            .flatten()
            .flat_map(|c| c.parts)
            .all(on_one)
    });
    let parts = meta.spec(version).parts;
    ways_keep_it && parts.iter().any(|p| p.key == TrackKey::Kick && p.steps[0] == 100)
}

/// Le numéro tiré parmi des poids.
fn draw(rng: &mut Rng, weights: impl Iterator<Item = u8>) -> usize {
    let weights: Vec<f64> = weights.map(f64::from).collect();
    pick_index(rng, &weights).unwrap_or_default()
}

impl Recipe {
    /// La façon tirée pour chaque ingrédient, puis la basse.
    pub(crate) fn picks(&self, rng: &mut Rng) -> (Vec<usize>, Bass) {
        let picks = self
            .ingredients
            .iter()
            .map(|choices| draw(rng, choices.iter().map(|c| c.weight)))
            .collect();
        let i = draw(rng, self.basses.iter().map(|(w, _)| *w));
        (picks, self.basses.get(i).map_or(Bass::None, |(_, bass)| *bass))
    }

    /// Les pistes de batterie, dans l'ordre de l'export, pour les façons `picks` (muettes si aucune ne les joue).
    pub(crate) fn parts(&self, picks: &[usize]) -> Vec<Part> {
        let chosen = || {
            self.ingredients
                .iter()
                .zip(picks)
                .filter_map(|(choices, &i)| choices.get(i))
                .flat_map(|c| c.parts)
        };
        self.tracks
            .iter()
            .filter(|&&key| key != TrackKey::Bass808)
            .map(|&key| chosen().find(|p| p.key == key).map_or_else(|| off(key), |&p| p))
            .collect()
    }

    /// Les pistes de batterie et la basse d'une boucle, tirées sur sa graine.
    #[must_use]
    pub fn compose(&self, settings: &Settings) -> (Vec<Part>, Bass) {
        let mut rng = stream(settings, 0x57e0);
        let (picks, bass) = self.picks(&mut rng);
        let mut parts = self.parts(&picks);
        let i = draw(&mut rng, self.endings.iter().map(|e| e.weight));
        if let Some(ending) = self.endings.get(i)
            && let Some(part) = parts.iter_mut().find(|p| p.key == ending.key && p.presence > 0)
        {
            part.fill = ending.fill;
        }
        (parts, bass)
    }
}

#[cfg(test)]
mod tests {
    use super::{RECIPES, ending, hard, light, way};
    use crate::note::TrackKey;
    use crate::world::World;
    use crate::world::spec::Fill;

    #[test]
    fn every_recipe_matches_the_spec_of_its_version() {
        for (id, version, recipe) in RECIPES {
            let world = (0..World::COUNT).map(World::nth).find(|w| w.meta().id == *id);
            let meta = world.expect("style des recettes dans la table").meta();
            assert!(*version <= meta.version(), "{id} : version {version} absente");
            let spec = meta.spec(*version);
            assert_eq!(spec.tracks, recipe.tracks, "{id}");
            assert!(recipe.basses.iter().any(|(_, bass)| *bass == spec.bass), "{id} : basse");
        }
    }

    #[test]
    fn a_track_belongs_to_one_ingredient_only() {
        for (id, _, recipe) in RECIPES {
            let mut taken: Vec<TrackKey> = Vec::new();
            for choices in recipe.ingredients {
                assert!(choices.iter().any(|c| c.weight > 0), "{id}");
                let mut own: Vec<TrackKey> = choices.iter().flat_map(|c| c.parts.iter().map(|p| p.key)).collect();
                own.sort_by_key(|k| recipe.tracks.iter().position(|t| t == k));
                own.dedup();
                assert!(own.iter().all(|k| recipe.tracks.contains(k)), "{id} : piste inconnue");
                assert!(
                    own.iter().all(|k| !taken.contains(k)),
                    "{id} : piste dans deux ingrédients"
                );
                taken.extend(own);
            }
        }
    }

    #[test]
    fn the_helpers_build_what_they_name() {
        let parts = Box::leak(Box::new([
            hard(TrackKey::Clap, [0; 32]),
            light(TrackKey::Perc, [0; 32]),
        ]));
        assert_eq!(way(3, parts).weight, 3);
        assert_eq!((parts[0].key, parts[1].key), (TrackKey::Clap, TrackKey::Perc));
        assert_eq!(ending(5, TrackKey::Clap, Fill::None).key, TrackKey::Clap);
    }
}
