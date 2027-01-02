//! La forme d'une boucle composée : ses quatre cellules de deux mesures sont des sections (A, B, C) jouées dans un
//! ordre tiré (A B A′ C, A A′ B C, A B B′ C…). B et C gardent le squelette du style et changent la façon de deux ou
//! trois ingrédients ; une section qui revient n'est jamais recopiée (A′ : un coup de moins ou un coup de plus) ; la
//! phrase finit toujours sur un événement (remplissage, charleston coupée, kick retiré, arrêt).
//!
//! L'écoute du 2027-01-02 (« c'est la même pattern qu'on entend et qu'on réentend ») : une recette dont tous les
//! coups sont sûrs rejouait les mêmes deux mesures quatre fois.

use tresi_core::convert::small;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::draft::Draft;
use crate::note::TrackKey::{self, Bass808, Clap, Conga, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare, Tom};
use crate::settings::Settings;
use crate::styles::common::{chance, index, stream};
use crate::world::meta::Meta;
use crate::world::play::{self, CELL, Order};
use crate::world::recipe::{Choice, Recipe};
use crate::world::spec::{Bass, Fill, Part};

/// Les versions qui ont une forme : (style, version, pistes dont l'ingrédient peut changer de façon en B et en C).
/// Le reste est le squelette, qui fait reconnaître le style.
pub const SHAPED: &[(&str, u32, &[TrackKey])] = &[
    ("kompa", 3, &[Hat, Cowbell, Conga, Shaker, Tom]),
    ("crunk", 3, &[Kick, Hat, Cowbell, Perc]),
    ("lofi", 3, &[Kick, OpenHat, Perc]),
    ("threestep", 3, &[Rim, Conga, Hat, Shaker]),
    ("house", 3, &[Snare, Hat, Shaker, Perc]),
    ("afrohouse", 3, &[Conga, Rim, Hat, Tom]),
    ("techhouse", 3, &[Rim, Hat, Shaker, Perc]),
    ("gqom", 3, &[Snare, Hat, Shaker, Perc, Tom]),
    ("ukgarage", 3, &[Kick, Hat, Rim, Shaker, Perc]),
    ("dnb", 3, &[Kick, Rim, OpenHat, Perc]),
];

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
enum End {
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
    sections: [Vec<Part>; 3],
    /// L'ordre des sections.
    pub order: Order,
    /// Les pistes retouchées dans une section qui revient : (place, piste).
    touched: Vec<(usize, TrackKey)>,
    end: End,
    /// Les charlestons respirent au milieu de la boucle (dernier temps de la mesure 4).
    breath: bool,
}

/// Les pistes mobiles d'une version qui a une forme.
#[must_use]
pub fn of(meta: &Meta, version: u32) -> Option<&'static [TrackKey]> {
    let version = version.clamp(1, meta.version());
    SHAPED
        .iter()
        .find(|(id, v, _)| *id == meta.id && *v == version)
        .map(|(_, _, moving)| *moving)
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

/// Les charlestons et le shaker.
const SOFT: [TrackKey; 3] = [Hat, OpenHat, Shaker];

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

/// Combien de fois on retire C quand elle sort égale à B.
const TRIES: u32 = 16;

/// La boucle d'une recette : ses sections et sa basse, tirées sur la graine.
#[must_use]
pub fn plan(recipe: &Recipe, moving: &[TrackKey], settings: &Settings) -> (Plan, Bass) {
    let (ways, low) = recipe.picks(&mut stream(settings, 0x57e0));
    let mut rng = stream(settings, 0x57f0);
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
            .filter(|p| p.presence > 0 && ![Kick, Clap].contains(&p.key))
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

/// Les pas d'une cellule où une retouche peut tomber : tout sauf la dernière moitié de mesure.
const FREE: usize = 24;

/// La cellule retouchée : un coup de moins (deux dans une piste serrée) ou un coup doux juste avant un autre. Le
/// premier pas d'une mesure ne part jamais, et la fin de la cellule reste libre pour la fin de la phrase, qui
/// effacerait la retouche.
fn touch(rng: &mut Rng, cell: [bool; CELL]) -> [bool; CELL] {
    let mut out = cell;
    let mut hits: Vec<usize> = (0..FREE).filter(|&i| cell[i] && i % 16 != 0).collect();
    let pickups: Vec<usize> = (3..FREE)
        .filter(|&i| cell[i] && !cell[i - 1] && !cell[i - 2])
        .map(|i| i - 1)
        .collect();
    if !pickups.is_empty() && (hits.len() < 4 || chance(rng, 0.5)) {
        out[pickups[index(rng, pickups.len())]] = true;
        return out;
    }
    let most = if hits.len() >= 16 { 2 } else { 1 };
    for _ in 0..most.min(hits.len()) {
        out[hits.remove(index(rng, hits.len()))] = false;
    }
    out
}

/// Une piste sur 8 mesures : sa partie dans chaque section, retouchée quand la section revient.
fn track(rng: &mut Rng, plan: &Plan, i: usize, e: f64) -> Vec<Draft> {
    let parts: [&Part; 3] = [&plan.sections[0][i], &plan.sections[1][i], &plan.sections[2][i]];
    let a = play::draw(rng, &parts[0].steps, e);
    let mut cells = [a; 3];
    for s in 1..3 {
        cells[s] = if parts[s].steps == parts[0].steps {
            play::vary(rng, parts[s], a, e)
        } else {
            play::draw(rng, &parts[s].steps, e)
        };
    }
    let mut out = Vec::new();
    for (at, &s) in plan.order.iter().enumerate() {
        let mut cell = cells[s];
        if plan.order[..at].contains(&s) {
            cell = play::vary(rng, parts[s], cell, e);
        }
        if plan.touched.contains(&(at, parts[s].key)) {
            cell = touch(rng, cell);
        }
        out.extend(play::hits(rng, parts[s], &cell, at * CELL));
    }
    out
}

/// Retire les coups de `[from, to)` des pistes `keys`.
fn silence(tracks: &mut [(TrackKey, Vec<Draft>)], keys: &[TrackKey], from: f64, to: f64) {
    for (_, notes) in tracks.iter_mut().filter(|(k, _)| keys.contains(k)) {
        // Un coup joué un peu en retard (le swing d'une piste) appartient au pas d'où il part.
        notes.retain(|n| n.step < from - 0.3 || n.step >= to - 0.3);
    }
}

/// Les remplissages de fin de phrase, en pas de la dernière mesure : une noire au plus, sans roulement plus serré que
/// la double croche.
const FILLS: [&[usize]; 5] = [
    &[12, 14, 15],
    &[13, 14, 15],
    &[12, 13, 14, 15],
    &[14, 15],
    &[12, 13, 15],
];

/// Deux cellules du milieu sorties égales : tout sauf le kick, la caisse claire et le clap respire à la fin de la
/// seconde. Puis la fin de la phrase ; si la dernière cellule en copie encore une autre, la batterie s'arrête un temps entier.
fn finish(rng: &mut Rng, tracks: &mut [(TrackKey, Vec<Draft>)], plan: &Plan) {
    /// Le premier pas de la dernière mesure.
    const LAST: f64 = 112.0;
    /// Toute la batterie.
    const DRUMS: [TrackKey; 11] = [Kick, Clap, Snare, Hat, OpenHat, Perc, Rim, Shaker, Conga, Tom, Cowbell];
    for at in 1..3 {
        if (0..at).any(|c| cell_steps(tracks, c) == cell_steps(tracks, at)) {
            let (from, to) = (at * CELL + CELL - 4 - 2 * at, (at + 1) * CELL);
            silence(tracks, &DRUMS[3..], f64::from(small(from)), f64::from(small(to)));
        }
    }
    if plan.breath {
        silence(tracks, &SOFT, 60.0, 64.0);
    }
    match plan.end {
        End::HatsOut => silence(tracks, &SOFT, LAST + 8.0, LAST + 16.0),
        End::KickOut => silence(tracks, &[Kick], LAST + 8.0, LAST + 16.0),
        End::Stop => silence(tracks, &DRUMS, LAST + 13.0, LAST + 16.0),
        End::Fill(key) => {
            let steps = FILLS[index(rng, FILLS.len())];
            silence(tracks, &[key], LAST + 12.0, LAST + 16.0);
            if let Some((_, notes)) = tracks.iter_mut().find(|(k, _)| *k == key) {
                let first = 118 - 12 * small(steps.len() - 1);
                for (n, &step) in steps.iter().enumerate() {
                    let force = first + 12 * small(n);
                    notes.push(Draft::hit(LAST + f64::from(small(step)), force));
                }
            }
        }
    }
    if (0..3).any(|c| cell_steps(tracks, c) == cell_steps(tracks, 3)) {
        silence(tracks, &DRUMS, LAST + 12.0, LAST + 16.0);
    }
}

/// Les pas joués par chaque piste dans la cellule `c`.
fn cell_steps(tracks: &[(TrackKey, Vec<Draft>)], c: usize) -> Vec<Vec<f64>> {
    let from = f64::from(small(c * CELL));
    let inside = |step: f64| (0.0..32.0).contains(&step);
    tracks
        .iter()
        .map(|(_, notes)| notes.iter().map(|n| n.step - from).filter(|&s| inside(s)).collect())
        .collect()
}

/// Les pistes de batterie de la boucle, sa fin comprise.
#[must_use]
pub fn drums(plan: &Plan, settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let mut tracks: Vec<(TrackKey, Vec<Draft>)> = plan.sections[0]
        .iter()
        .enumerate()
        .filter(|(_, part)| part.key != Bass808)
        .map(|(i, part)| {
            let mut rng = stream(settings, 0x5800 + u32::try_from(i).unwrap_or_default());
            (part.key, track(&mut rng, plan, i, e))
        })
        .collect();
    finish(&mut stream(settings, 0x57f1), &mut tracks, plan);
    tracks
}

#[cfg(test)]
mod tests {
    use super::{CELL, FILLS, SHAPED, SHAPES, touch};
    use crate::world::World;
    use crate::world::recipe;
    use tresi_core::rng::{Rng, Seed};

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
        assert!(FILLS.iter().all(|f| f.iter().all(|s| (12..16).contains(s))));
    }

    #[test]
    fn a_touched_cell_always_changes_and_keeps_its_downbeats() {
        for seed in 1..200 {
            let mut rng = Rng::new(Seed::new(seed).expect("graine"));
            for every in [1, 2, 3, 6] {
                let cell: [bool; CELL] = std::array::from_fn(|i| i % every == 0 || i == 16);
                let out = touch(&mut rng, cell);
                assert!(out != cell && out[0] && out[16], "graine {seed}, un coup sur {every}");
            }
        }
    }
}
