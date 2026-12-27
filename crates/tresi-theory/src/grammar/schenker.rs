//! L'analyse de Schenker : derrière les notes d'une mélodie, une ligne simple qui descend vers la tonique.
//!
//! - [`reduce`] retire, couche après couche, les notes d'ornement : une note de passage (entre deux notes, par
//!   degrés conjoints, dans le même sens) ou une broderie (qui part d'une note et y revient), quand elle pèse moins
//!   que ses deux voisines (le poids est la durée, ou la force du temps) ;
//! - [`urlinie`] cherche la ligne fondamentale : ^3–^2–^1, ^5–^4–^3–^2–^1 ou ^8–…–^1, en degrés de la gamme, de
//!   gauche à droite, finissant sur la dernière tonique ;
//! - [`bass_arpeggiation`] cherche l'arpège de la basse I–V–I qui la porte.
//!
//! Une analyse complète demande un jugement musical ; ces outils en donnent la charpente, que l'oreille confirme.

use super::key::Key;
use crate::pitch::Pitch;

/// Une note et son poids (durée, ou force du temps : plus lourd, plus structurel).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weighted {
    /// La note.
    pub pitch: Pitch,
    /// Son poids.
    pub weight: f64,
}

/// Les places des notes qui restent quand on retire les notes de passage et les broderies, jusqu'à ce qu'il n'en
/// reste plus ; la première et la dernière note restent toujours.
#[must_use]
pub fn reduce(line: &[Weighted], key: Key) -> Vec<usize> {
    let mut kept: Vec<usize> = (0..line.len()).collect();
    loop {
        let removable = (1..kept.len().saturating_sub(1)).find(|&i| {
            let [a, b, c] = [line[kept[i - 1]], line[kept[i]], line[kept[i + 1]]];
            b.weight <= a.weight.min(c.weight) && ornament(a.pitch, b.pitch, c.pitch, key)
        });
        match removable {
            Some(i) => {
                kept.remove(i);
            }
            None => return kept,
        }
    }
}

/// Vrai si `b` orne le passage de `a` à `c` : note de passage conjointe dans un seul sens, ou broderie.
fn ornament(a: Pitch, b: Pitch, c: Pitch, key: Key) -> bool {
    let (Some(da), Some(db), Some(dc)) = (step(a, key), step(b, key), step(c, key)) else {
        return false;
    };
    let passing = (db - da).abs() == 1 && (dc - db).abs() == 1 && (db - da) == (dc - db);
    let neighbour = da == dc && (db - da).abs() == 1;
    passing || neighbour
}

/// Le rang diatonique d'une note (degré plus sept fois l'octave), si elle est dans la gamme.
fn step(pitch: Pitch, key: Key) -> Option<i32> {
    let degree = key.scale().degree_of(key.tonic, pitch.class())?;
    let below_tonic = i32::from((pitch.class().value() + 12 - key.tonic.value()) % 12);
    let octave = (i32::from(pitch.value()) - below_tonic).div_euclid(12);
    Some(i32::try_from(degree).ok()? + 7 * octave)
}

/// Une ligne fondamentale : son degré de départ (3, 5 ou 8) et la place de chacune de ses notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Urlinie {
    /// Le degré de tête : 3, 5 ou 8.
    pub head: u8,
    /// La place de chaque note de la ligne, de la tête à la tonique.
    pub places: Vec<usize>,
}

/// La plus longue ligne fondamentale de `line` dans `key` (tête ^8, sinon ^5, sinon ^3), cherchée depuis la
/// dernière tonique en remontant ; `None` si la mélodie ne finit pas par descendre vers la tonique.
#[must_use]
pub fn urlinie(line: &[Pitch], key: Key) -> Option<Urlinie> {
    let degrees: Vec<Option<i32>> = line.iter().map(|&p| step(p, key)).collect();
    let end = degrees.iter().rposition(|d| d.is_some_and(|d| d.rem_euclid(7) == 0))?;
    let last = degrees[end]?;
    [8_u8, 5, 3].into_iter().find_map(|head| {
        let mut places = vec![end];
        let mut cursor = end;
        for k in 1..i32::from(head) {
            cursor = (0..cursor).rev().find(|&i| degrees[i] == Some(last + k))?;
            places.push(cursor);
        }
        places.reverse();
        Some(Urlinie { head, places })
    })
}

/// Vrai si la basse `bass` fait l'arpège I–V–I : une tonique, puis une dominante, puis la tonique finale.
#[must_use]
pub fn bass_arpeggiation(bass: &[Pitch], key: Key) -> bool {
    let tonic = key.tonic;
    let dominant = tonic.transpose(7);
    let Some(first) = bass.iter().position(|p| p.class() == tonic) else {
        return false;
    };
    let Some(v) = (first + 1..bass.len()).find(|&i| bass[i].class() == dominant) else {
        return false;
    };
    bass.last().is_some_and(|p| p.class() == tonic) && v + 1 < bass.len()
}
