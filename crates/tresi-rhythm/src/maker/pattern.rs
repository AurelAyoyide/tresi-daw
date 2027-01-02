//! Une cellule de deux mesures, piste par piste, en ticks.

use std::ops::Range;

use crate::note::TrackKey;

/// Ticks d'une double croche.
pub const STEP: u32 = 120;
/// Ticks de la plus longue cellule : deux mesures à 4/4. Une mesure plus courte en laisse la fin vide.
pub const CELL: u32 = 32 * STEP;

/// Un coup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Son tick dans la cellule.
    pub at: u32,
    /// Sa force si elle est écrite (roulement, remplissage) ; sinon elle vient de sa place.
    pub force: Option<u8>,
    /// Sa hauteur depuis la fondamentale (basse).
    pub degree: i32,
}

/// Un coup sur la grille des doubles croches.
#[must_use]
pub const fn on(step: u32) -> Hit {
    Hit {
        at: step * STEP,
        force: None,
        degree: 0,
    }
}

/// Les pistes d'une cellule.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pattern {
    tracks: Vec<(TrackKey, Vec<Hit>)>,
    /// La ligne de basse de chaque mesure, dans [`crate::maker::sheet::Low::lines`] ; elle dit combien de temps ses notes
    /// tiennent.
    pub lines: [usize; 2],
}

impl Pattern {
    /// Les coups d'une piste.
    #[must_use]
    pub fn hits(&self, key: TrackKey) -> &[Hit] {
        self.tracks.iter().find(|(k, _)| *k == key).map_or(&[], |(_, h)| h)
    }

    /// Les pistes et leurs coups.
    pub fn tracks(&self) -> impl Iterator<Item = (TrackKey, &[Hit])> {
        self.tracks.iter().map(|(k, h)| (*k, h.as_slice()))
    }

    /// Remplace les coups d'une piste ; ils sont triés, et jamais deux au même tick.
    pub fn set(&mut self, key: TrackKey, mut hits: Vec<Hit>) {
        hits.sort_by_key(|h| h.at);
        hits.dedup_by_key(|h| h.at);
        if let Some((_, old)) = self.tracks.iter_mut().find(|(k, _)| *k == key) {
            *old = hits;
        } else {
            self.tracks.push((key, hits));
        }
    }

    /// Ajoute un coup.
    pub fn add(&mut self, key: TrackKey, hit: Hit) {
        let mut hits = self.hits(key).to_vec();
        hits.push(hit);
        self.set(key, hits);
    }

    /// Ne garde que les coups voulus d'une piste.
    pub fn keep(&mut self, key: TrackKey, wanted: impl Fn(&Hit) -> bool) {
        if let Some((_, hits)) = self.tracks.iter_mut().find(|(k, _)| *k == key) {
            hits.retain(wanted);
        }
    }

    /// Vrai si la piste joue sur ce tick.
    #[must_use]
    pub fn plays(&self, key: TrackKey, at: u32) -> bool {
        self.hits(key).iter().any(|h| h.at == at)
    }

    /// Vrai si aucun coup de la piste n'est à moins de deux pas de ce tick.
    #[must_use]
    pub fn free(&self, key: TrackKey, at: u32) -> bool {
        self.hits(key).iter().all(|h| h.at.abs_diff(at) >= 2 * STEP)
    }
}

/// Le nombre de coups qui jouent dans une cellule et pas dans l'autre, entre ces ticks.
#[must_use]
pub fn distance(a: &Pattern, b: &Pattern, within: Range<u32>) -> usize {
    let alone = |x: &Pattern, y: &Pattern| -> usize {
        x.tracks()
            .map(|(k, hits)| {
                hits.iter()
                    .filter(|h| within.contains(&h.at) && !y.plays(k, h.at))
                    .count()
            })
            .sum()
    };
    alone(a, b) + alone(b, a)
}

#[cfg(test)]
mod tests {
    use super::{CELL, Pattern, distance, on};
    use crate::note::TrackKey::{Hat, Kick};

    #[test]
    fn distance_counts_hits_on_one_side_only() {
        let (mut a, mut b) = (Pattern::default(), Pattern::default());
        a.set(Kick, vec![on(0), on(6)]);
        b.set(Kick, vec![on(0), on(20)]);
        b.set(Hat, vec![on(4)]);
        assert_eq!(distance(&a, &b, 0..CELL), 3);
        assert_eq!(distance(&a, &b, 0..1920), 2);
        assert_eq!(distance(&a, &a, 0..CELL), 0);
    }

    #[test]
    fn a_track_never_holds_two_hits_on_a_tick() {
        let mut a = Pattern::default();
        a.set(Kick, vec![on(6), on(0), on(6)]);
        assert_eq!(a.hits(Kick).len(), 2);
        assert!(a.plays(Kick, 720) && !a.free(Kick, 840) && a.free(Kick, 1200));
    }
}
