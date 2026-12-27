//! Changer de tonalité au milieu d'un morceau, comme un compositeur classique.
//!
//! - les tonalités voisines : la relative (do majeur ↔ la mineur), la dominante (sol), la sous-dominante (fa) et leurs
//!   relatives ; on y va sans heurt, elles partagent six notes sur sept ;
//! - l'accord pivot : un accord qui appartient aux deux tonalités ; l'oreille l'entend dans l'ancienne, puis le
//!   comprend dans la nouvelle (le la mineur, vi en do, devient ii en sol) ;
//! - la modulation : le pivot, puis le V7 de la nouvelle tonalité, puis sa tonique.

use super::chord;
use super::key::Key;
use crate::chord::{Chord, ChordKind, on_degree};

/// La relative de `key` : la mineur pour do majeur, do majeur pour la mineur.
#[must_use]
pub fn relative(key: Key) -> Key {
    if key.minor {
        Key::major(key.tonic.transpose(3))
    } else {
        Key::minor(key.tonic.transpose(-3))
    }
}

/// Les cinq tonalités voisines de `key` : la relative, la dominante, la sous-dominante, et leurs relatives.
#[must_use]
pub fn closely_related(key: Key) -> Vec<Key> {
    let dominant = Key {
        tonic: key.tonic.transpose(7),
        ..key
    };
    let subdominant = Key {
        tonic: key.tonic.transpose(5),
        ..key
    };
    vec![
        relative(key),
        dominant,
        relative(dominant),
        subdominant,
        relative(subdominant),
    ]
}

/// Les accords de trois sons de `from` qui sont aussi des accords de `to`, dans l'ordre des degrés de `from`.
#[must_use]
pub fn pivot_chords(from: Key, to: Key) -> Vec<Chord> {
    let target = to.scale().classes(to.tonic);
    (0..7)
        .map(|d| on_degree(from.scale(), from.tonic, d, 3))
        .filter(|c| c.classes().iter().all(|class| target.contains(class)))
        .collect()
}

/// Le chemin de `from` vers `to` : un accord pivot (le ii de `to` d'abord, puis son IV : ils préparent sa
/// dominante), le V7 de `to`, puis sa tonique. Rien si aucun accord n'est commun aux deux tonalités.
#[must_use]
pub fn modulate(from: Key, to: Key) -> Option<Vec<Chord>> {
    let pivots = pivot_chords(from, to);
    let degree_in_to = |wanted: u8| pivots.iter().find(|c| to.tonic.interval_to(c.root) == wanted);
    let pivot = degree_in_to(2)
        .or_else(|| degree_in_to(5))
        .or_else(|| pivots.first())?
        .clone();
    let tonic = if to.minor { ChordKind::Minor } else { ChordKind::Major };
    Some(vec![
        pivot,
        chord(to.tonic.transpose(7), ChordKind::Dominant7),
        chord(to.tonic, tonic),
    ])
}
