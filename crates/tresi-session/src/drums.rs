//! Ce que la mélodie entend de la batterie : où tombent les kicks et les coups de snare (ou de clap), pas par pas.
//!
//! La batterie l'écrit (`tresi_rhythm::Rhythm::drums`), la mélodie le lit pour jouer avec elle plutôt qu'à côté.
//! Une batterie vide ([`Drums::none`]) laisse la mélodie telle qu'elle s'écrit seule.

use tresi_core::time::STEP_TICKS;

/// Les coups de batterie d'une boucle, sur la grille de doubles croches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Drums {
    /// Les pas où un kick attaque, rangés, sans doublon.
    kicks: Vec<u32>,
    /// Les pas où une snare ou un clap attaque, rangés, sans doublon.
    snares: Vec<u32>,
}

impl Drums {
    /// Aucune batterie : la mélodie s'écrit seule.
    #[must_use]
    pub const fn none() -> Self {
        Self {
            kicks: Vec::new(),
            snares: Vec::new(),
        }
    }

    /// Les coups dont on donne les départs en ticks : chacun compte pour le pas où il tombe (un roulement plus fin
    /// que la double croche compte une fois par pas).
    #[must_use]
    pub fn from_ticks(kicks: impl IntoIterator<Item = u32>, snares: impl IntoIterator<Item = u32>) -> Self {
        Self {
            kicks: steps(kicks),
            snares: steps(snares),
        }
    }

    /// Vrai si aucun coup n'est connu.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.kicks.is_empty() && self.snares.is_empty()
    }

    /// Le nombre de kicks dans les pas `from..to`.
    #[must_use]
    pub fn kicks_in(&self, from: u32, to: u32) -> usize {
        count(&self.kicks, from, to)
    }

    /// Le nombre de coups de snare ou de clap dans les pas `from..to`.
    #[must_use]
    pub fn snares_in(&self, from: u32, to: u32) -> usize {
        count(&self.snares, from, to)
    }
}

fn steps(ticks: impl IntoIterator<Item = u32>) -> Vec<u32> {
    let mut out: Vec<u32> = ticks.into_iter().map(|t| t / STEP_TICKS).collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn count(sorted: &[u32], from: u32, to: u32) -> usize {
    let start = sorted.partition_point(|&s| s < from);
    let end = sorted.partition_point(|&s| s < to);
    end.saturating_sub(start)
}

#[cfg(test)]
mod tests {
    use super::Drums;
    use tresi_core::time::STEP_TICKS;

    #[test]
    fn hits_count_once_per_step() {
        let drums = Drums::from_ticks(
            [0, 10, 8 * STEP_TICKS],
            [4 * STEP_TICKS, 4 * STEP_TICKS + 30, 12 * STEP_TICKS],
        );
        assert_eq!(drums.kicks_in(0, 16), 2);
        assert_eq!(drums.snares_in(0, 16), 2);
        assert_eq!(drums.snares_in(5, 12), 0);
        assert_eq!(drums.kicks_in(1, 8), 0);
        assert!(!drums.is_empty());
        assert!(Drums::none().is_empty());
    }
}
