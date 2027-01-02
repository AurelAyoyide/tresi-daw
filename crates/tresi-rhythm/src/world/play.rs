//! Une piste de 8 mesures à partir de sa fiche : une cellule de deux mesures tirée aux poids, puis ses variantes
//! (quelques coups changés), jouées dans un ordre tiré pour la boucle (A B A C, A A B C, A B C D…) ; la dernière
//! cellule porte le remplissage.

use tresi_core::convert::small;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use crate::draft::Draft;
use crate::styles::common::{chance, vel};
use crate::world::spec::{Fill, Part};

/// Pas d'une cellule de deux mesures.
pub const CELL: usize = 32;

/// L'ordre des quatre cellules d'une boucle : 0 est la cellule tirée, 1, 2 et 3 des variantes. Il est tiré une fois
/// par boucle pour toutes les pistes, pour que la batterie ne suive pas toujours la même forme ; la dernière
/// cellule n'est jamais la première.
pub type Order = [usize; 4];

/// Les ordres possibles et leurs poids.
const ORDERS: [(Order, f64); 5] = [
    ([0, 1, 0, 2], 4.0),
    ([0, 0, 1, 2], 2.0),
    ([0, 1, 2, 3], 2.0),
    ([0, 1, 1, 2], 1.0),
    ([0, 1, 2, 1], 1.0),
];

/// L'ordre des cellules d'une boucle.
pub fn order(rng: &mut Rng) -> Order {
    let weights: Vec<f64> = ORDERS.iter().map(|(_, w)| *w).collect();
    ORDERS[pick_index(rng, &weights).unwrap_or_default()].0
}

/// La part de chance qu'un coup de poids `w` joue, à l'énergie `e` (de 0 à 1) : un poids de 100 joue toujours et
/// appuyé, 99 toujours mais doux, 0 jamais ; les autres jouent plus quand l'énergie monte.
fn odds(w: u8, e: f64) -> f64 {
    match w {
        0 => 0.0,
        99.. => 1.0,
        _ => (f64::from(w) / 100.0 * (0.7 + 0.6 * e)).min(0.97),
    }
}

/// Une cellule tirée aux poids.
pub fn draw(rng: &mut Rng, steps: &[u8; 32], e: f64) -> [bool; 32] {
    let mut out = [false; CELL];
    for (hit, &w) in out.iter_mut().zip(steps) {
        *hit = chance(rng, odds(w, e));
    }
    out
}

/// La cellule `base` dont une part des coups non sûrs est tirée à nouveau ; si rien n'a changé, le coup non sûr le
/// plus probable change quand même.
pub fn vary(rng: &mut Rng, part: &Part, base: [bool; 32], e: f64) -> [bool; 32] {
    let mut out = base;
    for (i, &w) in part.steps.iter().enumerate() {
        if (1..99).contains(&w) && chance(rng, f64::from(part.vary) / 100.0) {
            out[i] = chance(rng, odds(w, e));
        }
    }
    if out == base {
        let optional = (0..CELL).filter(|&i| (1..99).contains(&part.steps[i]));
        if let Some(i) = optional.max_by_key(|&i| (part.steps[i], CELL - i)) {
            out[i] = !out[i];
        }
    }
    out
}

/// Les coups d'une cellule, posés à partir du pas `from`.
pub fn hits(rng: &mut Rng, part: &Part, cell: &[bool; 32], from: usize) -> Vec<Draft> {
    let force = |rng: &mut Rng, w: u8| {
        let (lo, hi) = if w >= 100 { part.strong } else { part.weak };
        vel(rng, i32::from(lo), i32::from(hi))
    };
    (0..CELL)
        .filter(|&i| cell[i])
        .map(|i| {
            let step = f64::from(small(from + i)) + f64::from(part.push[i % 4]) / 100.0;
            Draft::hit(step, force(rng, part.steps[i]))
        })
        .collect()
}

/// La piste sur 8 mesures, sans son remplissage.
fn body(rng: &mut Rng, part: &Part, e: f64, order: Order) -> Vec<Draft> {
    let a = draw(rng, &part.steps, e);
    let cells = [a, vary(rng, part, a, e), vary(rng, part, a, e), vary(rng, part, a, e)];
    order
        .iter()
        .enumerate()
        .flat_map(|(n, &c)| hits(rng, part, &cells[c], n * CELL))
        .collect()
}

/// La piste sur 8 mesures, ses cellules dans l'ordre `order` (vide dans les boucles où elle ne joue pas).
pub fn track(rng: &mut Rng, part: &Part, e: f64, order: Order) -> Vec<Draft> {
    // Dans un morceau écrit, l'Énergie décide des ornements (présence sous 100) ; le squelette ne bouge pas.
    let mut share = f64::from(part.presence) / 100.0;
    if matches!(part.fill, Fill::Written(_)) && part.presence < 100 {
        share = (share * (0.5 + e)).min(1.0);
    }
    if !chance(rng, share) {
        return Vec::new();
    }
    if let Fill::Written(places) = part.fill {
        let (lo, hi) = part.strong;
        return places
            .iter()
            .map(|&p| Draft::hit(f64::from(p) / 6.0, vel(rng, i32::from(lo), i32::from(hi))))
            .collect();
    }
    let mut notes = body(rng, part, e, order);
    match part.fill {
        Fill::None | Fill::Written(_) => {}
        Fill::Rolls { most, triplet } => crate::world::fill::rolls(rng, &mut notes, part, most, triplet),
        Fill::PhraseEnd => crate::world::fill::phrase_end(rng, &mut notes, part),
        Fill::Bursts => crate::world::fill::bursts(rng, &mut notes, part),
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::{ORDERS, odds, track};
    use crate::note::TrackKey;
    use crate::world::spec::part;
    use tresi_core::rng::Rng;

    #[test]
    fn a_sure_step_always_plays_and_an_empty_one_never() {
        assert!((odds(100, 0.0) - 1.0).abs() < f64::EPSILON);
        assert!(odds(0, 1.0).abs() < f64::EPSILON);
        assert!(odds(50, 1.0) > odds(50, 0.0));
    }

    #[test]
    fn the_last_cell_is_never_the_first() {
        assert!(ORDERS.iter().all(|(o, w)| o[0] == 0 && o[3] != 0 && *w > 0.0));
    }

    #[test]
    fn the_four_cells_are_never_all_alike() {
        let mut bar = [0; 16];
        bar[0] = 100;
        bar[10] = 50;
        let p = part(TrackKey::Kick, bar, (110, 120), (80, 90));
        for seed in 1..50 {
            let notes = track(
                &mut Rng::new(tresi_core::rng::Seed::new(seed).expect("graine")),
                &p,
                0.5,
                ORDERS[0].0,
            );
            let cell = |c: f64| -> Vec<f64> {
                notes
                    .iter()
                    .filter(|n| (c * 32.0..(c + 1.0) * 32.0).contains(&n.step))
                    .map(|n| n.step - c * 32.0)
                    .collect()
            };
            assert!((1..4).any(|c| cell(f64::from(c)) != cell(0.0)), "graine {seed}");
        }
    }
}
