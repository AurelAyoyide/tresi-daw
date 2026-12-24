//! La grille de la mélodie : des cases d'une double croche, ou de deux en mi-vitesse.
//!
//! Une mélodie mi-vitesse (drill, trap) se compose sur une grille deux fois plus lente puis se pose sur le vrai tempo :
//! sa mesure de mélodie dure deux mesures de batterie (moteur 41, mesuré). Sous le tempo `half_time_from_bpm` du style,
//! elle se compose normalement.

use tresi_core::convert::narrow;
use tresi_core::time::STEP_TICKS;
use tresi_session::drums::Drums;
use tresi_session::groove::{Feel, Groove};
use tresi_style::record::{MelodyFeel, Pulse};

/// La grille d'une boucle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    /// La longueur d'une case, en pas de batterie (1, ou 2 en mi-vitesse).
    pub cell: u32,
    /// Les cases d'une mesure de mélodie.
    pub bar_cells: u32,
    /// Les cases d'une phrase : une mesure de mélodie, ou deux quand la boucle en a plus de quatre.
    pub phrase_cells: u32,
    /// Les cases de la boucle.
    pub loop_cells: u32,
}

impl Grid {
    /// La grille de `groove` pour une mélodie au ressenti `feel`.
    #[must_use]
    pub fn of(groove: Groove, feel: &MelodyFeel) -> Self {
        let slow =
            groove.feel() == Feel::HalfTime && feel.half_time_from_bpm.is_some_and(|bpm| groove.tempo().bpm() >= bpm);
        let cell = if slow { groove.feel().divisor() } else { 1 };
        let bar_cells = groove.meter().steps_per_bar();
        let loop_cells = groove.loop_steps() / cell;
        let bars = (loop_cells / bar_cells).max(1);
        let phrase_cells = bar_cells * if bars <= 4 { 1 } else { 2 };
        Self {
            cell,
            bar_cells,
            phrase_cells: phrase_cells.min(loop_cells),
            loop_cells,
        }
    }

    /// Le nombre de phrases de la boucle.
    #[must_use]
    pub fn phrases(self) -> usize {
        narrow(self.loop_cells.div_ceil(self.phrase_cells))
    }

    /// La durée d'une case, en secondes, à `bpm`.
    #[must_use]
    pub fn cell_seconds(self, bpm: u32) -> f64 {
        f64::from(self.cell * STEP_TICKS) / 480.0 * 60.0 / f64::from(bpm)
    }

    /// La plus longue note tenue, en cases : un peu moins de deux temps. Le moteur 41 mesure très peu de notes de deux
    /// temps ou plus (de 2 à 6 %) : la mélodie respire au lieu de tenir.
    #[must_use]
    pub fn hold(self) -> u32 {
        (2 * 480 / (self.cell * STEP_TICKS)).saturating_sub(1).max(1)
    }

    /// Vrai pour une case d'appui : le premier temps ou le milieu de la mesure de mélodie.
    #[must_use]
    pub fn is_anchor(self, cell: u32) -> bool {
        cell.is_multiple_of(self.bar_cells)
            || (self.bar_cells.is_multiple_of(2) && cell % self.bar_cells == self.bar_cells / 2)
    }
}

/// Le poids de chaque case d'une mesure de 4/4 : le premier temps, les temps, les points 3-3-2 de chaque demi-mesure,
/// puis les croches et doubles croches du contretemps (moteur 47).
const UNIVERSAL_44: [f64; 16] = [
    10.0, 1.5, 4.0, 6.0, 6.0, 1.5, 6.0, 1.5, 8.0, 1.5, 4.0, 5.0, 6.0, 1.5, 6.0, 1.5,
];

/// La part de la couleur du genre dans ces poids (moteur 47).
const PULSE_STRENGTH: f64 = 0.35;

/// Le poids de chaque case d'une mesure de mélodie de `bar_cells` cases.
#[must_use]
pub fn weights(pulse: Pulse, bar_cells: u32) -> Vec<f64> {
    (0..bar_cells)
        .map(|cell| {
            let base = if bar_cells == 16 {
                UNIVERSAL_44[narrow::<usize, u32>(cell)]
            } else {
                generic(cell)
            };
            let odd = cell % 2 == 1;
            let factor = match pulse {
                Pulse::Sixteenth if odd => 2.0,
                Pulse::Laidback if odd => 0.55,
                Pulse::Laidback if cell % 4 == 2 => 1.5,
                _ => 1.0,
            };
            base * (1.0 + (factor - 1.0) * PULSE_STRENGTH)
        })
        .collect()
}

/// Combien la mélodie préfère attaquer avec un kick : elle s'appuie dessus. Une convention d'arrangement, pas encore
/// mesurée (aucun kit n'a la mélodie et la batterie d'un même morceau) : **pas finie**.
pub const WITH_KICK: f64 = 1.3;

/// Combien la mélodie évite d'attaquer sur un coup de snare ou de clap : elle lui laisse la place, et répond plutôt
/// dans les trous de la batterie. Même convention, **pas finie**.
pub const UNDER_SNARE: f64 = 0.6;

/// Le poids de chaque case de la boucle : celui de sa place dans la mesure (`bar`), appuyé là où la batterie frappe un
/// kick, retenu là où elle frappe une snare. Sans batterie, chaque mesure garde les poids de `bar`.
#[must_use]
pub fn loop_weights(bar: &[f64], grid: Grid, drums: &Drums) -> Vec<f64> {
    (0..grid.loop_cells)
        .map(|cell| {
            let base = bar
                .get(narrow::<usize, u32>(cell % grid.bar_cells))
                .copied()
                .unwrap_or(1.0);
            let (from, to) = (cell * grid.cell, (cell + 1) * grid.cell);
            let factor = if drums.snares_in(from, to) > 0 {
                UNDER_SNARE
            } else if drums.kicks_in(from, to) > 0 {
                WITH_KICK
            } else {
                1.0
            };
            base * factor
        })
        .collect()
}

fn generic(cell: u32) -> f64 {
    match cell {
        0 => 10.0,
        c if c % 4 == 0 => 5.0,
        c if c % 2 == 0 => 3.5,
        _ => 1.5,
    }
}
