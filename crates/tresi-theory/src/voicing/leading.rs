//! La conduite des voix à mouvement minimal : le nouvel accord est disposé pour que ses voix bougent le moins
//! possible depuis l'accord précédent, sans se croiser, chaque classe de hauteur jouée une fois.
//!
//! Quand le nombre de voix change, chaque nouvelle voix vise un point du registre de l'accord précédent, pris à
//! intervalles réguliers entre sa note la plus grave et sa plus aiguë. Les calculs restent en entiers : les points
//! visés sont multipliés par un dénominateur commun, ce qui ne change pas le classement des dispositions.

use tresi_core::convert::{narrow, small};

use super::Range;
use crate::error::TheoryError;
use crate::pc_set::PitchClassSet;
use crate::pitch::Pitch;

/// Le plus de voix qu'un accord peut avoir ici.
pub const MAX_VOICES: usize = 8;

/// La disposition de `classes` dans `range` la plus proche de `previous`, voix croissantes.
///
/// # Errors
///
/// [`TheoryError::InvalidVoiceCount`] si `previous` ou `classes` est vide ou a plus de [`MAX_VOICES`] notes ;
/// [`TheoryError::ChordDoesNotFit`] si une classe manque dans le registre.
pub fn minimum_movement(previous: &[Pitch], classes: PitchClassSet, range: Range) -> Result<Vec<Pitch>, TheoryError> {
    let count = narrow::<usize, u32>(classes.len());
    if previous.is_empty() || previous.len() > MAX_VOICES || count == 0 || count > MAX_VOICES {
        return Err(TheoryError::InvalidVoiceCount);
    }
    let mut source = previous.to_vec();
    source.sort_unstable();
    let (anchors, scale) = anchors(&source, count);
    search(classes, range, &anchors, scale).ok_or(TheoryError::ChordDoesNotFit)
}

/// Le point visé par chaque voix, multiplié par le dénominateur rendu en second.
fn anchors(source: &[Pitch], count: usize) -> (Vec<i32>, i32) {
    let span = small(source.len() - 1);
    let den = if count == 1 { 2 } else { small(count - 1) };
    let points = (0..small(count))
        .map(|i| {
            let num = if count == 1 { span } else { i * span };
            let (lower, frac) = (num / den, num % den);
            let upper = if frac == 0 { lower } else { lower + 1 };
            let at = |k: i32| i32::from(source[narrow::<usize, i32>(k)].value());
            at(lower) * den + (at(upper) - at(lower)) * frac
        })
        .collect();
    (points, den)
}

/// Programmation dynamique sur les sous-ensembles de voix déjà placées, notes du registre prises de bas en haut.
fn search(classes: PitchClassSet, range: Range, anchors: &[i32], scale: i32) -> Option<Vec<Pitch>> {
    let order: Vec<_> = classes.iter().collect();
    let states = 1usize << order.len();
    let mut costs: Vec<Option<i32>> = vec![None; states];
    let mut paths: Vec<Option<usize>> = vec![None; states];
    let mut nodes: Vec<(Pitch, Option<usize>)> = Vec::new();
    costs[0] = Some(0);
    for pitch in range.pitches() {
        let Some(index) = order.iter().position(|&c| c == pitch.class()) else {
            continue;
        };
        let bit = 1usize << index;
        for mask in (0..states).filter(|m| m & bit == 0) {
            let Some(cost) = costs[mask] else { continue };
            let placed = narrow::<usize, u32>(mask.count_ones());
            let next_cost = cost + (i32::from(pitch.value()) * scale - anchors[placed]).abs();
            if costs[mask | bit].is_none_or(|best| next_cost < best) {
                costs[mask | bit] = Some(next_cost);
                nodes.push((pitch, paths[mask]));
                paths[mask | bit] = Some(nodes.len() - 1);
            }
        }
    }
    let mut voices = Vec::new();
    let mut at = paths[states - 1];
    while let Some(node) = at {
        voices.push(nodes[node].0);
        at = nodes[node].1;
    }
    voices.reverse();
    (!voices.is_empty()).then_some(voices)
}
