//! Les poids de la rage, mesurés sur le kit `GoSipGreen` (`docs/RYTHMIQUE-RAGE.md`).
//! Chaque table suit l'ordre de `Object.entries` du JavaScript : positives croissantes, puis négatives.

use tresi_core::weights::Weights;

/// Départs de la 808 hors du 1.
pub const BASS_STEPS: &Weights = &[
    (2, 6.0),
    (4, 5.0),
    (6, 4.0),
    (8, 6.0),
    (10, 4.0),
    (12, 23.0),
    (14, 14.0),
];
/// Hauteurs de la 808 par rapport à la fondamentale.
pub const BASS_INTERVALS: &Weights = &[
    (0, 22.0),
    (2, 6.0),
    (3, 4.0),
    (5, 1.0),
    (7, 7.0),
    (8, 2.0),
    (-5, 1.0),
    (-4, 1.0),
];
/// Coups de clap en plus dans la 2e mesure d'une cellule.
pub const CLAP_EXTRA: &Weights = &[(4, 1.0), (6, 1.0), (12, 2.0), (14, 1.5)];
/// Charleston ouverte.
pub const OPEN_STEPS: &Weights = &[(0, 8.0), (4, 5.0), (6, 2.0), (8, 2.0), (10, 2.0), (12, 2.0)];
/// Perc (rim, perc).
pub const PERC_STEPS: &Weights = &[(0, 1.0), (6, 1.0), (10, 1.0), (12, 4.0), (14, 1.0)];
/// Départ des rafales de trois doubles croches de la charleston.
pub const BURST_STARTS: &Weights = &[(0, 2.0), (4, 1.2), (8, 1.5), (10, 0.8), (12, 0.6)];
/// Départ du roulement de snare de fin de boucle.
pub const SNARE_ROLL_FROM: &Weights = &[(8, 1.0), (12, 2.0)];
