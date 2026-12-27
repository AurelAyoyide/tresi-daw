//! La basse chiffrée (basse continue de l'époque baroque) : une basse et des chiffres au-dessus, que le
//! claveciniste complète en accords, comme dans Bach et Corelli.
//!
//! Les chiffres comptent les intervalles diatoniques au-dessus de la basse, dans la tonalité. Ils s'abrègent : rien
//! veut dire 5/3 (accord parfait à l'état fondamental), 6 veut dire 6/3, 7 veut dire 7/5/3, 6/5 veut dire 6/5/3, 4/3
//! veut dire 6/4/3, 4/2 (ou 2) veut dire 6/4/2. Un dièse ou un bémol seul altère la tierce ; placé devant un chiffre,
//! il altère cet intervalle. La réalisation à quatre voix suit les règles de [`super::satb`].

use super::key::Key;
use super::satb::{Satb, check_chord, check_progression};
use crate::pitch::{OCTAVE, Pitch, PitchClass};

/// Un intervalle diatonique au-dessus de la basse (3 pour la tierce, 6 pour la sixte) et son altération en
/// demi-tons (+1 pour un dièse, −1 pour un bémol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Figure {
    /// L'intervalle diatonique, de 2 à 9.
    pub interval: u8,
    /// L'altération.
    pub alter: i8,
}

/// Les chiffres lus dans `text` (« 6/4 », « 7 », « #6 », « b », « 4/2 »), complétés selon l'usage ; `None` pour un
/// chiffre inconnu.
#[must_use]
pub fn parse(text: &str) -> Option<Vec<Figure>> {
    let mut written = Vec::new();
    for token in text.split(['/', ' ']).filter(|t| !t.is_empty()) {
        written.push(token_figure(token)?);
    }
    let mut full: Vec<Figure> = complete(&written.iter().map(|f| f.interval).collect::<Vec<_>>())?
        .iter()
        .map(|&interval| Figure { interval, alter: 0 })
        .collect();
    for f in written {
        let target = if f.interval == 0 { 3 } else { f.interval };
        if let Some(slot) = full.iter_mut().find(|g| g.interval == target) {
            slot.alter = f.alter;
        }
    }
    Some(full)
}

/// Un chiffre : une altération facultative suivie d'un nombre ; une altération seule vaut pour la tierce (0).
fn token_figure(token: &str) -> Option<Figure> {
    let (alter, digits) = match token.as_bytes().first()? {
        b'#' | b'+' => (1, &token[1..]),
        b'b' => (-1, &token[1..]),
        _ => (0, token),
    };
    let interval = if digits.is_empty() { 0 } else { digits.parse().ok()? };
    ((interval == 0 && alter != 0) || (2..=9).contains(&interval)).then_some(Figure { interval, alter })
}

/// Les intervalles complets d'une suite de chiffres écrits (les altérations seules, notées 0, ne comptent pas).
fn complete(written: &[u8]) -> Option<&'static [u8]> {
    let mut set: Vec<u8> = written.iter().copied().filter(|&i| i != 0).collect();
    set.sort_unstable();
    set.dedup();
    Some(match set.as_slice() {
        [] | [3 | 5] | [3, 5] => &[3, 5],
        [6] | [3, 6] => &[3, 6],
        [4, 6] => &[4, 6],
        [7] | [3 | 5, 7] | [3, 5, 7] => &[3, 5, 7],
        [5, 6] | [3, 5, 6] => &[3, 5, 6],
        [3, 4] | [3, 4, 6] => &[3, 4, 6],
        [2] | [2, 4] | [2, 4, 6] => &[2, 4, 6],
        [4] | [4, 5] => &[4, 5],
        [9] | [3, 5, 9] => &[3, 5, 9],
        _ => return None,
    })
}

/// Les notes au-dessus de `bass` que les chiffres `figures` demandent dans la tonalité `key`, de la plus grave à la
/// plus aiguë ; `None` si la basse n'est pas une note de la gamme.
#[must_use]
pub fn realize(bass: Pitch, figures: &[Figure], key: Key) -> Option<Vec<Pitch>> {
    let scale = key.scale();
    let degree = scale.degree_of(key.tonic, bass.class())?;
    let len = scale.len();
    let from_tonic = i32::from(scale.intervals[degree]);
    figures
        .iter()
        .map(|f| {
            let step = degree + usize::from(f.interval) - 1;
            let above = i32::from(scale.intervals[step % len]) + i32::from(OCTAVE) * i32::try_from(step / len).ok()?;
            bass.transpose(above - from_tonic + i32::from(f.alter))
        })
        .collect()
}

/// L'accord à quatre voix qui réalise `figures` sur `bass`, sans faute d'écriture, toutes les notes de l'accord
/// présentes (la quinte peut manquer dans un accord de quatre sons) ; le plus proche de `previous` s'il y en a un,
/// sinon le plus serré. `None` si aucun ne convient.
#[must_use]
pub fn realize_satb(bass: Pitch, figures: &[Figure], key: Key, previous: Option<&Satb>) -> Option<Satb> {
    let notes = realize(bass, figures, key)?;
    let classes: Vec<PitchClass> = notes.iter().map(|p| p.class()).collect();
    let mut all = classes.clone();
    all.push(bass.class());
    let fifth = figures.iter().position(|f| f.interval == 5).map(|i| classes[i]);
    let candidates = |low: u8, high: u8| -> Vec<Pitch> {
        (low..=high)
            .filter_map(Pitch::new)
            .filter(|p| all.contains(&p.class()))
            .collect()
    };
    let mut best: Option<(u32, Satb)> = None;
    for tenor in candidates(48, 67) {
        for alto in candidates(55, 74) {
            for soprano in candidates(60, 81) {
                let chord = Satb {
                    voices: [bass, tenor, alto, soprano],
                };
                if !complete_chord(chord, &all, fifth) || !clean(chord, key.tonic, previous) {
                    continue;
                }
                let cost = cost(chord, previous);
                if best.is_none_or(|(c, _)| cost < c) {
                    best = Some((cost, chord));
                }
            }
        }
    }
    best.map(|(_, chord)| chord)
}

/// Vrai si toutes les notes de l'accord sonnent, la quinte pouvant manquer quand l'accord a quatre sons.
fn complete_chord(chord: Satb, all: &[PitchClass], fifth: Option<PitchClass>) -> bool {
    let sounding: Vec<PitchClass> = chord.voices.iter().map(|p| p.class()).collect();
    let mut distinct = all.to_vec();
    distinct.sort_unstable_by_key(|c| c.value());
    distinct.dedup();
    distinct
        .iter()
        .all(|c| sounding.contains(c) || (distinct.len() >= 4 && Some(*c) == fifth))
}

/// Vrai si l'accord n'a aucune faute, seul et après `previous`.
fn clean(chord: Satb, tonic: PitchClass, previous: Option<&Satb>) -> bool {
    check_chord(&chord, tonic).is_empty() && previous.is_none_or(|p| check_progression(p, &chord, tonic).is_empty())
}

/// Le chemin parcouru par les trois voix du dessus depuis `previous`, ou l'étendue de l'accord sans précédent.
fn cost(chord: Satb, previous: Option<&Satb>) -> u32 {
    let v = chord.voices;
    match previous {
        Some(p) => (1..4).map(|i| u32::from(v[i].distance(p.voices[i]))).sum(),
        None => u32::from(v[3].distance(v[1])),
    }
}
