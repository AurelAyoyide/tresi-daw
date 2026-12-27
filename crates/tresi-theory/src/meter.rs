//! Les mesures : comment les temps se groupent et où tombent les appuis, en 4/4 comme en 3/4, 6/8, 5/4, 7/8, 12/8.
//!
//! - mesure simple (unité noire ou blanche) : chaque temps se divise en deux ; 4/4 se groupe 2 + 2, 3/4 en 3, 5/4 en
//!   3 + 2, 7/4 en 4 + 3 ;
//! - mesure composée (unité croche, temps multiple de trois) : 6/8, 9/8, 12/8 se groupent par trois croches, la
//!   noire pointée est le temps ; la mesure des musiques d'Afrique de l'Ouest, du blues lent, de la gigue ;
//! - mesure boiteuse (unité croche, nombre impair) : 5/8 = 2 + 3, 7/8 = 2 + 2 + 3, 11/8 = 2 + 2 + 2 + 2 + 3 ; les
//!   Balkans, la Turquie (aksak), le rock progressif. Un autre groupement se donne à la main.
//!
//! Un accord change d'ordinaire au début d'un groupe ; l'appui le plus fort est le premier temps.

use crate::error::TheoryError;

/// Une mesure et le groupement de ses temps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meter {
    beats: u8,
    unit: u8,
    groups: Vec<u8>,
}

impl Meter {
    /// La mesure `beats`/`unit` avec son groupement d'usage.
    ///
    /// # Errors
    ///
    /// [`TheoryError::InvalidMeter`] si `beats` n'est pas entre 1 et 16 ou `unit` n'est pas 2, 4, 8 ou 16.
    pub fn new(beats: u8, unit: u8) -> Result<Self, TheoryError> {
        if !(1..=16).contains(&beats) || !matches!(unit, 2 | 4 | 8 | 16) {
            return Err(TheoryError::InvalidMeter);
        }
        Ok(Self {
            beats,
            unit,
            groups: usual_groups(beats, unit),
        })
    }

    /// La mesure `beats`/`unit` groupée par `groups` (en unités, leur somme vaut `beats`), comme 3 + 2 + 2 en 7/8.
    ///
    /// # Errors
    ///
    /// [`TheoryError::InvalidMeter`] si la mesure est invalide ou si les groupes ne font pas `beats`.
    pub fn grouped(beats: u8, unit: u8, groups: &[u8]) -> Result<Self, TheoryError> {
        let meter = Self::new(beats, unit)?;
        let sum: u32 = groups.iter().map(|&g| u32::from(g)).sum();
        if groups.contains(&0) || sum != u32::from(beats) {
            return Err(TheoryError::InvalidMeter);
        }
        Ok(Self {
            groups: groups.to_vec(),
            ..meter
        })
    }

    /// Le nombre d'unités par mesure.
    #[must_use]
    pub const fn beats(&self) -> u8 {
        self.beats
    }

    /// L'unité : 4 pour la noire, 8 pour la croche.
    #[must_use]
    pub const fn unit(&self) -> u8 {
        self.unit
    }

    /// Les groupes, en unités.
    #[must_use]
    pub fn groups(&self) -> &[u8] {
        &self.groups
    }

    /// Vrai pour une mesure composée (6/8, 9/8, 12/8) : le temps se divise en trois.
    #[must_use]
    pub fn is_compound(&self) -> bool {
        self.unit >= 8 && self.beats.is_multiple_of(3) && self.beats > 3 && self.groups.iter().all(|&g| g == 3)
    }

    /// Les débuts de groupe, en unités depuis le début de la mesure : là où un accord change d'ordinaire.
    #[must_use]
    pub fn group_starts(&self) -> Vec<u8> {
        self.groups
            .iter()
            .scan(0, |at, &g| {
                let start = *at;
                *at += g;
                Some(start)
            })
            .collect()
    }

    /// Le poids de chaque pas d'une mesure découpée en `steps_per_unit` pas par unité : 4 sur le premier temps, 3 au
    /// début d'un groupe, 2 sur chaque unité, 1 au milieu d'une unité, 0 ailleurs.
    #[must_use]
    pub fn accents(&self, steps_per_unit: u8) -> Vec<u8> {
        let per = usize::from(steps_per_unit.max(1));
        let starts = self.group_starts();
        (0..usize::from(self.beats) * per)
            .map(|step| {
                let unit = u8::try_from(step / per).unwrap_or(u8::MAX);
                match (step % per, step) {
                    (_, 0) => 4,
                    (0, _) if starts.contains(&unit) => 3,
                    (0, _) => 2,
                    (r, _) if per % 2 == 0 && r == per / 2 => 1,
                    _ => 0,
                }
            })
            .collect()
    }

    /// Le début de groupe le plus proche de `unit` (en unités depuis le début de la mesure) ; le plus tardif à
    /// égalité, la barre de mesure suivante comprise.
    #[must_use]
    pub fn nearest_group_start(&self, unit: u8) -> u8 {
        let mut points = self.group_starts();
        points.push(self.beats);
        points
            .into_iter()
            .min_by_key(|&p| (p.abs_diff(unit), std::cmp::Reverse(p)))
            .unwrap_or(0)
    }
}

/// Le groupement d'usage de `beats`/`unit`.
fn usual_groups(beats: u8, unit: u8) -> Vec<u8> {
    if unit >= 8 {
        if beats.is_multiple_of(3) {
            return vec![3; usize::from(beats / 3)];
        }
        if beats % 2 == 1 && beats >= 5 {
            let mut groups = vec![2; usize::from((beats - 3) / 2)];
            groups.push(3);
            return groups;
        }
        return vec![2; usize::from(beats / 2).max(1)];
    }
    match beats {
        4 => vec![2, 2],
        5 => vec![3, 2],
        6 => vec![3, 3],
        7 => vec![4, 3],
        _ => vec![beats],
    }
}
