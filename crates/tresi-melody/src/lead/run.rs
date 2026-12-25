//! Les traits : quelques notes liées, à une croche l'une de l'autre. Toutes les vraies mélodies mesurées en
//! enchaînent (de 36 à 67 % de leurs notes, environ un trait par phrase de deux mesures : pxnk0r, Misraith,
//! Smash29k, les leads de trap titrés de Billboard, JRHITMAKER ; `docs/mesures/LEADS.md`). Sans traits, la mélodie de
//! Tresi laissait un silence derrière plus d'une note sur deux.

use tresi_core::convert::{int, narrow};
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use super::rhythm::{Spec, weight};

/// Le nombre de notes d'un trait : de 3 à 5.
const NOTES: (u32, u32) = (3, 5);

/// Les attaques de la phrase qu'un trait laisse libres, l'entrée comprise : sans elles, toutes les phrases d'une
/// boucle prenaient le même rythme (l'entrée, le trait, les cases les plus appuyées).
const FREE: usize = 2;

/// L'écart entre deux notes d'un trait, en cases : une croche du vrai tempo.
fn spacing(spec: &Spec<'_>) -> u32 {
    (2 / spec.cell.max(1)).max(1)
}

/// Les cases d'un trait posé dans `span` (les cases où la phrase peut attaquer), son départ tiré selon le poids des
/// cases (la mesure, et les kicks que la mélodie entend). Aucune si la phrase n'en veut pas ou n'a pas la place. Ne
/// tire rien au hasard sans trait.
pub(super) fn cells(rng: &mut Rng, spec: &Spec<'_>, span: &[u32]) -> Vec<u32> {
    let Some(&last) = span.last().filter(|_| spec.run) else {
        return Vec::new();
    };
    let extra = int((rng.next_f64() * f64::from(NOTES.1 - NOTES.0 + 1)).floor());
    let room = narrow::<u32, usize>(spec.attacks.saturating_sub(FREE));
    let notes = (NOTES.0 + narrow::<u32, i32>(extra)).min(room);
    if notes < NOTES.0 {
        return Vec::new();
    }
    let step = spacing(spec);
    let reach = (notes - 1) * step;
    let starts: Vec<u32> = span.iter().copied().filter(|&c| c + reach <= last).collect();
    let weights: Vec<f64> = starts.iter().map(|&c| weight(spec, c)).collect();
    let Some(i) = pick_index(rng, &weights) else {
        return Vec::new();
    };
    (0..notes).map(|k| starts[i] + k * step).collect()
}

/// `candidates` sans les cases du trait `run` ni celles qui le touchent.
pub(super) fn around(candidates: &[u32], run: &[u32]) -> Vec<u32> {
    match (run.first(), run.last()) {
        (Some(&first), Some(&last)) => candidates
            .iter()
            .copied()
            .filter(|&c| c + 1 < first || c > last + 1)
            .collect(),
        _ => candidates.to_vec(),
    }
}
