//! Le rebond du hood trap 2, mesuré sur les 15 MIDI de 8 mesures du dossier HOODTRAP de `JSewell` Beats (10 808,
//! 5 percussions ; `docs/mesures/KITS-2026-12-26.md`). Chaque mesure impaire joue le rebond (pas 0, 6, 12) ; les
//! mesures paires lui répondent par une figure tirée dans celles du kit, dans un ordre mesuré (B B B B, B C D E…).
//! Le kick et la 808 jouent ensemble, comme dans le hood trap 1.

use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use super::low;
use crate::draft::{Draft, sort_by_step};
use crate::styles::common::{BARS, chance, vel};

/// Pas d'une mesure.
const BAR: i32 = 16;

/// Les mesures impaires du kit (60) : le rebond, parfois avec un coup de plus.
const ODD: [(&[i32], f64); 3] = [(&[0, 6, 12], 51.0), (&[0, 2, 6, 12], 8.0), (&[0, 6, 10, 12], 1.0)];

/// Les mesures paires du kit (60), de la plus jouée à la moins jouée.
const EVEN: [(&[i32], f64); 15] = [
    (&[4, 10], 19.0),
    (&[2, 4, 10], 12.0),
    (&[4, 10, 14], 7.0),
    (&[], 4.0),
    (&[2, 4, 10, 14], 4.0),
    (&[14], 2.0),
    (&[10], 2.0),
    (&[8, 10], 2.0),
    (&[2, 4, 8, 12], 2.0),
    (&[4, 12], 1.0),
    (&[10, 12, 14], 1.0),
    (&[4, 6, 12], 1.0),
    (&[10, 14], 1.0),
    (&[12], 1.0),
    (&[4, 6, 10], 1.0),
];

/// L'ordre des quatre mesures paires (15 fichiers) : 0 est la première figure, 1 la deuxième…
const ORDERS: [([usize; 4], f64); 6] = [
    ([0, 0, 0, 0], 4.0),
    ([0, 1, 2, 3], 4.0),
    ([0, 1, 0, 1], 3.0),
    ([0, 0, 1, 0], 2.0),
    ([0, 1, 0, 2], 1.0),
    ([0, 1, 0, 0], 1.0),
];

/// Part des notes de 808 jouées à l'octave du dessus (51 sur 198 dans le kit, hors demi-tons).
const OCTAVE: f64 = 0.26;

/// Le kick et la 808 d'une boucle, en pas de la boucle.
pub struct Bounce {
    /// Les kicks.
    pub kicks: Vec<i32>,
    /// La 808, déjà tenue.
    pub bass: Vec<Draft>,
}

fn weighted<T>(rng: &mut Rng, table: &[(T, f64)]) -> usize {
    let w: Vec<f64> = table.iter().map(|(_, w)| *w).collect();
    pick_index(rng, &w).unwrap_or_default()
}

/// Les figures des mesures paires, toutes différentes, à l'Énergie `e` (une figure dense pèse plus avec de l'Énergie).
fn answers(rng: &mut Rng, e: f64, n: usize) -> Vec<&'static [i32]> {
    let table: Vec<(&[i32], f64)> = EVEN
        .iter()
        .map(|&(f, w)| (f, w * (0.75 + 0.5 * e).powi(i32::try_from(f.len()).unwrap_or(2) - 2)))
        .collect();
    let mut out: Vec<&'static [i32]> = Vec::new();
    for _ in 0..60 {
        if out.len() >= n {
            break;
        }
        let f = EVEN[weighted(rng, &table)].0;
        if !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

/// Les kicks des huit mesures.
fn kicks(rng: &mut Rng, e: f64) -> Vec<i32> {
    let odd = ODD[weighted(rng, &ODD)].0;
    let order = ORDERS[weighted(rng, &ORDERS)].0;
    let figures = answers(rng, e, order.iter().max().map_or(1, |m| m + 1));
    let mut out = Vec::new();
    for bar in 0..BARS {
        let figure = if bar % 2 == 0 {
            odd
        } else {
            let i = order[usize::try_from(bar / 2).unwrap_or_default()];
            figures.get(i).copied().unwrap_or(EVEN[0].0)
        };
        out.extend(figure.iter().map(|s| s + bar * BAR));
    }
    out
}

/// Chaque note tient jusqu'à la suivante, 12 pas au plus, sans sortir de la boucle.
fn hold(bass: &mut [Draft]) {
    let end = f64::from(BARS * BAR);
    for i in 0..bass.len() {
        let next = bass.get(i + 1).map_or(end, |n| n.step);
        bass[i].len = Some(1.0_f64.max((next - bass[i].step).min(12.0)));
    }
}

/// La boucle : les kicks, puis la 808 avec eux. Un pas de la mesure joue toujours la même hauteur (le kit garde
/// l'octave d'un pas d'une mesure à l'autre) ; le 1 reste sur la fondamentale.
pub fn generate(rk: &mut Rng, rb: &mut Rng, e: f64, root: i32) -> Bounce {
    let kicks = kicks(rk, e);
    let up: Vec<bool> = (0..BAR).map(|s| s != 0 && chance(rb, OCTAVE)).collect();
    let mut bass: Vec<Draft> = kicks
        .iter()
        .map(|&s| {
            let v = if s % BAR == 0 {
                vel(rb, 108, 120)
            } else {
                vel(rb, 98, 112)
            };
            let octave = up[usize::try_from(s % BAR).unwrap_or_default()];
            Draft::pitched(f64::from(s), root + if octave { 12 } else { 0 }, v)
        })
        .collect();
    hold(&mut bass);
    // Le kit de JayStacks glisse dans trois cellules sur dix : une fois par boucle, aussi souvent.
    if chance(rb, 0.3) {
        low::add_glide(rb, &mut bass, root);
    }
    sort_by_step(&mut bass);
    Bounce { kicks, bass }
}
