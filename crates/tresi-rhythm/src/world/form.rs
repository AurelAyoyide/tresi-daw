//! La forme d'une boucle composée : ses quatre cellules de deux mesures sont des sections (A, B, C) jouées dans un
//! ordre tiré (A B A′ C, A A′ B C, A B B′ C…). B et C gardent le squelette du style et changent la façon de deux ou
//! trois ingrédients ; une section qui revient n'est jamais recopiée (A′ : un coup de moins ou un coup de plus) ; la
//! phrase finit toujours sur un événement (remplissage, charleston coupée, kick retiré, arrêt).
//!
//! L'écoute du 2027-01-02 (« c'est la même pattern qu'on entend et qu'on réentend ») : une recette dont tous les
//! coups sont sûrs rejouait les mêmes deux mesures quatre fois.

use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::note::TrackKey::{self, Clap, Hat, Kick, Shaker, Snare};
use crate::settings::Settings;
use crate::styles::common::{chance, index, stream};
use crate::world::phrase::{FREE, SOFT};
use crate::world::play::Order;
use crate::world::recipe::{Choice, Recipe};
use crate::world::spec::{Bass, Fill, Part};

/// Les formes et leurs poids (0 : A, 1 : B, 2 : C). Aucune ne joue la même section trois fois.
const SHAPES: [(Order, f64); 7] = [
    ([0, 1, 0, 2], 4.0),
    ([0, 0, 1, 2], 2.0),
    ([0, 1, 1, 2], 1.5),
    ([0, 1, 0, 1], 1.5),
    ([0, 1, 2, 0], 1.0),
    ([0, 1, 2, 1], 1.0),
    ([0, 0, 1, 0], 1.0),
];

/// La fin de la phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    /// Un remplissage de plus en plus fort sur une piste.
    Fill(TrackKey),
    /// Les charlestons et le shaker se taisent sur la seconde moitié de la dernière mesure.
    HatsOut,
    /// Le kick se tait à la fin de la dernière mesure.
    KickOut,
    /// Toute la batterie s'arrête sur le dernier temps.
    Stop,
}

/// Une boucle composée : ses pistes dans chaque section, l'ordre des sections, ses retouches et sa fin.
#[derive(Debug)]
pub struct Plan {
    /// Les pistes de A, de B et de C.
    pub(super) sections: [Vec<Part>; 3],
    /// L'ordre des sections.
    pub order: Order,
    /// Les pistes retouchées dans une section qui revient : (place, piste).
    pub(super) touched: Vec<(usize, TrackKey)>,
    pub(super) end: End,
    /// Les charlestons respirent au milieu de la boucle (dernier temps de la mesure 4).
    pub(super) breath: bool,
}

/// Vrai si l'ingrédient remplit la grille (charleston ou shaker).
fn dense(ways: &[Choice]) -> bool {
    ways.iter()
        .any(|w| w.parts.iter().any(|p| [Hat, Shaker].contains(&p.key)))
}

/// Les façons d'une section voisine de `base` : deux ingrédients mobiles (trois une fois sur trois) en changent, dont
/// un seul qui remplit la grille, pour que la section reste la même boucle.
fn neighbour(rng: &mut Rng, recipe: &Recipe, moving: &[TrackKey], base: &[usize]) -> Vec<usize> {
    let mut out = base.to_vec();
    let mut free: Vec<usize> = (0..recipe.ingredients.len())
        .filter(|&i| {
            let ways = recipe.ingredients[i];
            ways.len() > 1 && ways.iter().any(|w| w.parts.iter().any(|p| moving.contains(&p.key)))
        })
        .collect();
    let most = if chance(rng, 0.33) { 3 } else { 2 };
    for _ in 0..most {
        if free.is_empty() {
            break;
        }
        let i = free.remove(index(rng, free.len()));
        if dense(recipe.ingredients[i]) {
            free.retain(|&j| !dense(recipe.ingredients[j]));
        }
        let weights: Vec<f64> = recipe.ingredients[i]
            .iter()
            .enumerate()
            .map(|(w, way)| if w == base[i] { 0.0 } else { f64::from(way.weight) })
            .collect();
        out[i] = pick_index(rng, &weights).unwrap_or(base[i]);
    }
    out
}

/// Le remplissage ou la coupe qui finit la phrase.
fn ending(rng: &mut Rng, recipe: &Recipe, last: &[Part]) -> End {
    let played = |key: TrackKey| last.iter().any(|p| p.key == key && p.presence > 0);
    let fills: Vec<TrackKey> = recipe
        .endings
        .iter()
        .filter(|e| e.fill != Fill::None && played(e.key))
        .map(|e| e.key)
        .collect();
    let fill = fills.get(index(rng, fills.len().max(1))).copied();
    // Une coupe ne s'entend que si la piste joue à coup sûr dans la seconde moitié de la dernière mesure.
    let cut = |keys: &[TrackKey]| {
        last.iter()
            .any(|p| keys.contains(&p.key) && p.steps[FREE..].iter().any(|&w| w >= 99))
    };
    let weights = [
        if fill.is_some() { 50.0 } else { 0.0 },
        if cut(&SOFT) { 20.0 } else { 0.0 },
        if cut(&[Kick]) { 15.0 } else { 0.0 },
        15.0,
    ];
    match (pick_index(rng, &weights), fill) {
        (Some(0), Some(key)) => End::Fill(key),
        (Some(1), _) => End::HatsOut,
        (Some(2), _) => End::KickOut,
        _ => End::Stop,
    }
}

/// Vrai si la caisse claire tient le 2 et le 4 : une retouche pourrait lui prendre un des deux.
fn backbeat(part: &Part) -> bool {
    part.key == Snare && part.steps[4] == 100 && part.steps[12] == 100
}

/// Combien de fois on retire C quand elle sort égale à B.
const TRIES: u32 = 16;

/// La boucle d'une recette : ses sections et sa basse, tirées sur la graine. `salt` change le tirage de la forme, pas
/// celui de A ni de la basse.
#[must_use]
pub fn plan(recipe: &Recipe, moving: &[TrackKey], settings: &Settings, salt: u32) -> (Plan, Bass) {
    let (ways, low) = recipe.picks(&mut stream(settings, 0x57e0));
    let mut rng = stream(settings, 0x57f0 + salt);
    let weights: Vec<f64> = SHAPES.iter().map(|(_, w)| *w).collect();
    let order = SHAPES[pick_index(&mut rng, &weights).unwrap_or_default()].0;
    let b = neighbour(&mut rng, recipe, moving, &ways);
    let mut c = neighbour(&mut rng, recipe, moving, &ways);
    for _ in 0..TRIES {
        if c != b {
            break;
        }
        c = neighbour(&mut rng, recipe, moving, &ways);
    }
    let sections = [recipe.parts(&ways), recipe.parts(&b), recipe.parts(&c)];
    let mut touched = Vec::new();
    for at in (1..order.len()).filter(|&at| order[..at].contains(&order[at])) {
        let mut keys: Vec<TrackKey> = sections[order[at]]
            .iter()
            .filter(|p| p.presence > 0 && ![Kick, Clap].contains(&p.key) && !backbeat(p))
            .map(|p| p.key)
            .collect();
        for _ in 0..2.min(keys.len()) {
            touched.push((at, keys.remove(index(&mut rng, keys.len()))));
        }
    }
    let end = ending(&mut rng, recipe, &sections[order[3]]);
    let breath = chance(&mut rng, 0.35);
    let plan = Plan {
        sections,
        order,
        touched,
        end,
        breath,
    };
    (plan, low)
}

#[cfg(test)]
mod tests {
    use super::SHAPES;
    use crate::world::World;
    use crate::world::recipe;
    use crate::world::shaped::SHAPED;

    #[test]
    fn every_shaped_version_is_a_recipe_with_moving_ingredients() {
        for (id, version, moving) in SHAPED {
            let world = (0..World::COUNT).map(World::nth).find(|w| w.meta().id == *id);
            let meta = world.expect("style des formes dans la table").meta();
            let recipe = recipe::of(meta, *version).expect("une forme se compose en recette");
            assert!(moving.iter().all(|k| recipe.tracks.contains(k)), "{id}");
            let free = recipe
                .ingredients
                .iter()
                .filter(|ways| ways.len() > 1 && ways.iter().any(|w| w.parts.iter().any(|p| moving.contains(&p.key))));
            assert!(free.count() >= 3, "{id} : trois ingrédients mobiles au moins");
        }
    }

    #[test]
    fn no_shape_plays_a_section_three_times_in_a_row() {
        for (shape, weight) in SHAPES {
            assert!(weight > 0.0 && shape[0] == 0);
            assert!(!shape.windows(3).any(|w| w[0] == w[1] && w[1] == w[2]), "{shape:?}");
        }
    }
}
