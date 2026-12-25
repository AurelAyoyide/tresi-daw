//! Le rythme d'une phrase : où elle attaque et combien de temps chaque note tient.
//!
//! Les attaques sont tirées sur la grille selon le poids de chaque case ; la phrase entre sur le temps, juste après ou
//! en retard, ne laisse pas de trou de plus de deux temps, et respire avant la phrase suivante (moteur 47).

use tresi_core::convert::narrow;
use tresi_core::rng::Rng;
use tresi_core::weights::pick_index;

use super::run;

/// Une note du rythme : sa case dans la phrase et sa durée, en cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// La case où la note attaque, depuis le début de la phrase.
    pub cell: u32,
    /// La durée, en cases (au moins une).
    pub length: u32,
}

/// Ce que le rythme d'une phrase doit respecter.
#[derive(Clone, Copy, Debug)]
pub struct Spec<'a> {
    /// Les cases de la phrase.
    pub cells: u32,
    /// La longueur d'une case, en doubles croches (1, ou 2 en mi-vitesse) : l'entrée et le souffle se comptent en
    /// doubles croches du vrai tempo, pas en cases.
    pub cell: u32,
    /// La première case de la phrase dans la boucle.
    pub offset: u32,
    /// Le poids de chaque case de la boucle (sa place dans la mesure et la batterie qui y frappe).
    pub weights: &'a [f64],
    /// Le nombre d'attaques visé.
    pub attacks: usize,
    /// Les cases de silence en fin de phrase.
    pub breath: u32,
    /// La chance qu'une note soit piquée (une case) plutôt que tenue jusqu'à la suivante.
    pub staccato: f64,
    /// La plus longue note tenue d'habitude, en cases ; la dernière note de la boucle peut tenir une case de plus.
    pub hold: u32,
    /// La chance qu'une note qui a la place de tenir deux temps ou plus tienne jusqu'à la suivante (les notes longues
    /// du style), plutôt que de s'arrêter à `hold`.
    pub long: f64,
    /// Vrai pour la dernière phrase de la boucle.
    pub last: bool,
    /// Vrai si la phrase enchaîne un trait (`run`).
    pub run: bool,
}

/// `exact` arrondi au hasard selon sa partie décimale, puis une de plus ou de moins une fois sur quatre chacune.
pub fn vary(r: &mut Rng, exact: f64) -> f64 {
    let base = exact.floor() + if r.next_f64() < exact - exact.floor() { 1.0 } else { 0.0 };
    let roll = r.next_f64();
    base + if roll < 0.25 {
        -1.0
    } else if roll >= 0.75 {
        1.0
    } else {
        0.0
    }
}

/// Le plus long trou, en cases, à l'intérieur d'une phrase (deux temps, quatre en mi-vitesse) : il garde la vitesse
/// de la mélodie à la main de l'Énergie.
const MAX_GAP: u32 = 8;

/// `steps` doubles croches du vrai tempo, en cases de la phrase (arrondi au-dessus). Une mélodie mi-vitesse se compose
/// sur des cases de deux doubles croches, mais son entrée reste celle du vrai tempo : les vrais leads de trap ont 9 %
/// de silence (kit Billboard, `docs/mesures/LEADS.md`), Tresi en laissait plus de 50 % en doublant chaque silence.
fn in_cells(spec: &Spec<'_>, steps: u32) -> u32 {
    steps.div_ceil(spec.cell.max(1))
}

/// Le rythme d'une nouvelle phrase.
pub fn phrase(rng: &mut Rng, spec: &Spec<'_>) -> Vec<Hit> {
    let start = in_cells(spec, entry(rng)).min(spec.cells / 2);
    let end = spec.cells - spec.breath;
    let span: Vec<u32> = (start + 1..end.saturating_sub(1)).collect();
    let run = run::cells(rng, spec, &span);
    let mut onsets = vec![start];
    onsets.extend(&run);
    let rest = spec.attacks.saturating_sub(1 + run.len());
    onsets.extend(sample(rng, spec, &run::around(&span, &run), rest));
    durations(rng, spec, &tidy(spec, onsets), &run)
}

/// Le rythme de `hook` repris tel quel par une phrase aux notes neuves, jusqu'au souffle de fin de `spec` : les
/// attaques qui tombent dedans sont gardées, la dernière raccourcie s'il le faut ; rien si moins de deux restent.
#[must_use]
pub fn kept(spec: &Spec<'_>, hook: &[Hit]) -> Option<Vec<Hit>> {
    let end = spec.cells - spec.breath;
    let hits: Vec<Hit> = hook
        .iter()
        .filter(|h| h.cell < end)
        .map(|h| Hit {
            cell: h.cell,
            length: h.length.min(end - h.cell).max(1),
        })
        .collect();
    (hits.len() >= 2).then_some(hits)
}

/// Le rythme d'une réponse : elle garde les attaques de la première moitié de `hook` (la rime) et retire le reste.
pub fn answer(rng: &mut Rng, spec: &Spec<'_>, hook: &[Hit]) -> Vec<Hit> {
    let rhyme = (spec.cells / 2).max(1);
    let end = spec.cells - spec.breath;
    let mut onsets: Vec<u32> = hook
        .iter()
        .map(|h| h.cell)
        .filter(|&c| c < rhyme && c + 1 < end)
        .collect();
    let later: Vec<u32> = (rhyme..end.saturating_sub(1)).collect();
    let run = run::cells(rng, spec, &later);
    let wanted = spec.attacks.saturating_sub(onsets.len() + run.len());
    let wanted = if run.is_empty() { wanted.max(1) } else { wanted };
    onsets.extend(&run);
    onsets.extend(sample(rng, spec, &run::around(&later, &run), wanted));
    durations(rng, spec, &tidy(spec, onsets), &run)
}

/// L'entrée, en doubles croches : sur le temps (3 fois sur 10), juste après (une croche ou trois doubles croches), ou
/// en retard d'un temps.
fn entry(rng: &mut Rng) -> u32 {
    let roll = rng.next_f64();
    if roll < 0.3 {
        0
    } else if roll < 0.75 {
        if rng.next_f64() < 0.5 { 2 } else { 3 }
    } else {
        4
    }
}

/// `wanted` cases tirées sans remise parmi `candidates`, selon leur poids, rangées.
fn sample(rng: &mut Rng, spec: &Spec<'_>, candidates: &[u32], wanted: usize) -> Vec<u32> {
    let mut pool = candidates.to_vec();
    let mut chosen = Vec::with_capacity(wanted);
    while chosen.len() < wanted && !pool.is_empty() {
        let weights: Vec<f64> = pool.iter().map(|&c| weight(spec, c)).collect();
        let Some(index) = pick_index(rng, &weights) else { break };
        chosen.push(pool.swap_remove(index));
    }
    chosen.sort_unstable();
    chosen
}

pub(super) fn weight(spec: &Spec<'_>, cell: u32) -> f64 {
    spec.weights
        .get(narrow::<usize, u32>(spec.offset + cell))
        .copied()
        .unwrap_or(1.0)
}

/// Rangées, sans doublon, jamais plus de trois doubles croches de suite (une croche d'écart, en mi-vitesse, n'est
/// pas une double croche : un trait y garde ses notes), sans trou de plus de deux temps, et la
/// dernière attaque près de la fin de la phrase.
fn tidy(spec: &Spec<'_>, mut onsets: Vec<u32>) -> Vec<u32> {
    onsets.sort_unstable();
    onsets.dedup();
    let mut i = 3;
    while i < onsets.len() {
        if (onsets[i] - onsets[i - 3]) * spec.cell == 3 {
            onsets.remove(i - 1);
        } else {
            i += 1;
        }
    }
    let mut i = 1;
    while i < onsets.len() {
        if onsets[i] - onsets[i - 1] > MAX_GAP {
            let fill = best(spec, onsets[i - 1] + 2, onsets[i] - 2);
            onsets.insert(i, fill);
        } else {
            i += 1;
        }
    }
    let end = spec.cells - spec.breath;
    if let Some(&last) = onsets.last().filter(|&&last| end > last + 6) {
        onsets.push(best(spec, (last + 2).max(end - 6), end - 2));
    }
    onsets
}

/// La case la plus appuyée de `from` à `to` compris (la première à égalité).
fn best(spec: &Spec<'_>, from: u32, to: u32) -> u32 {
    (from..=to).fold(
        from,
        |pick, c| if weight(spec, c) > weight(spec, pick) { c } else { pick },
    )
}

/// Chaque note tient jusqu'à la suivante, sans dépasser `hold` (sauf une note longue, au hasard de `long`), sauf si
/// elle est piquée (jamais une note du trait `run`, qui reste liée) ; la dernière tient jusqu'au souffle, de deux
/// cases à `hold`.
fn durations(rng: &mut Rng, spec: &Spec<'_>, onsets: &[u32], run: &[u32]) -> Vec<Hit> {
    let end = spec.cells - spec.breath;
    let last = onsets.len().saturating_sub(1);
    onsets
        .iter()
        .enumerate()
        .map(|(i, &cell)| {
            let next = onsets.get(i + 1).copied().unwrap_or(end).max(cell + 1);
            let room = next - cell;
            let length = if i == last {
                let hold = spec.hold + u32::from(spec.last);
                end.saturating_sub(cell).clamp(2, hold.max(2)).min(spec.cells - cell)
            } else if room >= 2 && !run.contains(&cell) && rng.next_f64() < spec.staccato {
                1
            } else if room > spec.hold && rng.next_f64() < spec.long {
                room
            } else {
                room.min(spec.hold)
            };
            Hit { cell, length }
        })
        .collect()
}
