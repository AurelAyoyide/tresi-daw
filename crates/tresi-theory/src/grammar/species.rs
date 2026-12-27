//! Le contrepoint des espèces (Fux, *Gradus ad Parnassum*, 1725), la méthode qu'ont apprise Haydn, Mozart et
//! Beethoven : une voix ajoutée à un chant donné (le *cantus firmus*), sous des règles de plus en plus libres.
//!
//! - première espèce, note contre note : que des consonances (unisson, tierces, quinte, sixtes, octave ; la quarte
//!   est dissonante à deux voix), on commence sur une consonance parfaite et on finit sur l'octave ou l'unisson
//!   atteinte par degré, ni quintes ni octaves parallèles, ni quinte ou octave directe (atteinte en mouvement semblable
//!   avec un saut à la voix haute), pas de saut de triton, de septième ou de plus d'une octave, un grand saut repris
//!   par degré dans l'autre sens, pas de croisement des voix ;
//! - deuxième espèce (deux notes contre une) et troisième (quatre contre une) : le premier temps reste consonant,
//!   les autres peuvent dissoner s'ils passent par degré (note de passage ; en troisième espèce, aussi la broderie) ;
//! - quatrième espèce (syncopes) : la note liée peut dissoner sur le temps si elle descend ensuite d'un degré sur une
//!   consonance (le retard 7 – 6, 4 – 3, 2 – 3).

use crate::pitch::{OCTAVE, Pitch};

/// Une faute de contrepoint, avec la place (l'indice de la note du contre-chant) où elle se trouve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fault {
    /// Une dissonance là où il faut une consonance.
    Dissonance(usize),
    /// Quintes ou octaves parallèles.
    ParallelPerfect(usize),
    /// Quinte ou octave atteinte en mouvement semblable avec un saut à la voix haute.
    HiddenPerfect(usize),
    /// Le début n'est pas une consonance parfaite.
    BadStart,
    /// La fin n'est pas l'octave ou l'unisson atteinte par degré.
    BadEnd,
    /// Un saut interdit : triton, septième, plus d'une octave.
    ForbiddenLeap(usize),
    /// Un saut de plus d'une tierce majeure qui n'est pas repris par degré dans l'autre sens.
    UnrecoveredLeap(usize),
    /// Le contre-chant passe sous le chant (ou au-dessus, s'il est en dessous).
    Crossing(usize),
    /// Un retard qui ne descend pas d'un degré sur une consonance.
    BadSuspension(usize),
}

/// L'intervalle entre deux notes, réduit à l'octave.
fn interval(a: Pitch, b: Pitch) -> u8 {
    a.distance(b) % OCTAVE
}

/// Vrai pour une consonance à deux voix : unisson, tierces, quinte, sixtes, octave.
#[must_use]
pub fn is_consonant(a: Pitch, b: Pitch) -> bool {
    matches!(interval(a, b), 0 | 3 | 4 | 7 | 8 | 9)
}

fn is_perfect(a: Pitch, b: Pitch) -> bool {
    matches!(interval(a, b), 0 | 7)
}

fn motion(a: Pitch, b: Pitch) -> i32 {
    i32::from(b.value()) - i32::from(a.value())
}

fn is_step(m: i32) -> bool {
    matches!(m.abs(), 1 | 2)
}

/// Les fautes de mélodie d'une voix seule : sauts interdits et grands sauts non repris.
fn melodic_faults(line: &[Pitch], index: impl Fn(usize) -> usize) -> Vec<Fault> {
    let mut faults = Vec::new();
    for i in 1..line.len() {
        let leap = motion(line[i - 1], line[i]);
        if matches!(leap.abs(), 6 | 10 | 11) || leap.abs() > 12 {
            faults.push(Fault::ForbiddenLeap(index(i)));
        }
        if leap.abs() > 4
            && let Some(&next) = line.get(i + 1)
        {
            let after = motion(line[i], next);
            if !(is_step(after) && after.signum() == -leap.signum()) {
                faults.push(Fault::UnrecoveredLeap(index(i)));
            }
        }
    }
    faults
}

/// Les fautes entre deux accords de deux voix successifs (`i` est l'indice dans le contre-chant).
fn pair_faults(cantus: [Pitch; 2], counter: [Pitch; 2], above: bool, i: usize) -> Vec<Fault> {
    let mut faults = Vec::new();
    let (mc, mk) = (motion(cantus[0], cantus[1]), motion(counter[0], counter[1]));
    let similar = mc.signum() == mk.signum() && mc != 0;
    if similar && is_perfect(cantus[1], counter[1]) {
        if is_perfect(cantus[0], counter[0]) && interval(cantus[0], counter[0]) == interval(cantus[1], counter[1]) {
            faults.push(Fault::ParallelPerfect(i));
        } else if !is_step(if above { mk } else { mc }) {
            faults.push(Fault::HiddenPerfect(i));
        }
    }
    if (counter[1] < cantus[1]) == above && counter[1] != cantus[1] {
        faults.push(Fault::Crossing(i));
    }
    faults
}

/// Les fautes du contre-chant `counter` en première espèce sur `cantus` (même longueur). Le contre-chant est
/// au-dessus si sa première note l'est.
#[must_use]
pub fn first_species(cantus: &[Pitch], counter: &[Pitch]) -> Vec<Fault> {
    let n = cantus.len().min(counter.len());
    if n == 0 {
        return Vec::new();
    }
    let above = counter[0] >= cantus[0];
    let mut faults = Vec::new();
    if !is_perfect(cantus[0], counter[0]) {
        faults.push(Fault::BadStart);
    }
    for i in 0..n {
        if !is_consonant(cantus[i], counter[i]) {
            faults.push(Fault::Dissonance(i));
        }
        if i > 0 {
            faults.extend(pair_faults(
                [cantus[i - 1], cantus[i]],
                [counter[i - 1], counter[i]],
                above,
                i,
            ));
        }
    }
    let last = n - 1;
    if interval(cantus[last], counter[last]) != 0 || (n > 1 && !is_step(motion(counter[last - 1], counter[last]))) {
        faults.push(Fault::BadEnd);
    }
    faults.extend(melodic_faults(&counter[..n], |i| i));
    faults
}

/// Les fautes de `counter`, `per` notes par note de `cantus` (2 pour la deuxième espèce, 4 pour la troisième ; la
/// dernière note peut être seule). Le premier temps de chaque note du chant est consonant et ne fait pas de parallèle
/// avec le précédent ; les autres temps dissonent seulement en note de passage (et, pour `per` ≥ 3, en broderie).
#[must_use]
pub fn measured_species(cantus: &[Pitch], counter: &[Pitch], per: usize) -> Vec<Fault> {
    let per = per.max(1);
    let downbeats: Vec<Pitch> = counter.iter().step_by(per).copied().collect();
    let mut faults: Vec<Fault> = first_species(cantus, &downbeats)
        .into_iter()
        .filter(|f| !matches!(f, Fault::ForbiddenLeap(_) | Fault::UnrecoveredLeap(_) | Fault::BadEnd))
        .map(|f| match f {
            Fault::Dissonance(i) => Fault::Dissonance(i * per),
            Fault::ParallelPerfect(i) => Fault::ParallelPerfect(i * per),
            Fault::HiddenPerfect(i) => Fault::HiddenPerfect(i * per),
            Fault::Crossing(i) => Fault::Crossing(i * per),
            other => other,
        })
        .collect();
    for (i, &note) in counter.iter().enumerate() {
        let Some(&chant) = cantus.get(i / per) else { break };
        if i % per == 0 || is_consonant(chant, note) || i + 1 >= counter.len() {
            continue;
        }
        let (into, out) = (motion(counter[i - 1], note), motion(note, counter[i + 1]));
        let passing = is_step(into) && is_step(out) && into.signum() == out.signum();
        let neighbour = per >= 3 && is_step(into) && counter[i + 1] == counter[i - 1];
        if !(passing || neighbour) {
            faults.push(Fault::Dissonance(i));
        }
    }
    faults.extend(melodic_faults(counter, |i| i));
    faults
}

/// Les retards fautifs de la quatrième espèce : `counter` a deux notes par note de `cantus`, la note du temps
/// (indice pair) liée depuis la précédente. Une note de temps dissonante doit descendre d'un degré sur une consonance.
#[must_use]
pub fn fourth_species(cantus: &[Pitch], counter: &[Pitch]) -> Vec<Fault> {
    (0..cantus.len())
        .filter_map(|c| {
            let i = c * 2;
            let (&held, &resolution) = (counter.get(i)?, counter.get(i + 1)?);
            let dissonant = !is_consonant(cantus[c], held);
            let resolves =
                is_step(motion(held, resolution)) && resolution < held && is_consonant(cantus[c], resolution);
            (dissonant && !resolves).then_some(Fault::BadSuspension(i))
        })
        .collect()
}
