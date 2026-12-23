//! Les poids de la drill, mesurés sur le kit (`docs/RYTHMIQUE-DRILL.md`).
//! Chaque table suit l'ordre de `Object.entries` du JavaScript : positives croissantes, puis négatives.

use tresi_core::weights::Weights;

/// Kicks de la cellule (hors du 1).
pub const KICK: &Weights = &[
    (2, 0.1),
    (6, 0.7),
    (10, 0.3),
    (12, 0.7),
    (14, 0.4),
    (16, 0.4),
    (18, 0.3),
    (20, 1.4),
    (22, 0.9),
    (24, 1.9),
    (26, 1.0),
    (27, 0.3),
    (28, 0.4),
    (30, 0.6),
];
/// Charleston : les coups de base (groupes de 3, 3 et 2).
pub const HAT_BASE: [i32; 6] = [0, 3, 6, 8, 11, 14];
/// Charleston : probabilité de chaque coup en plus.
pub const HAT_EXTRA: &Weights = &[
    (1, 0.19),
    (2, 0.44),
    (4, 0.09),
    (5, 0.3),
    (7, 0.25),
    (9, 0.51),
    (10, 0.29),
    (12, 0.16),
    (13, 0.55),
    (15, 0.2),
];
/// Petits coups de snare après la snare (positions 9 et 10 du kit).
pub const GHOST: &Weights = &[(1, 1.0), (9, 2.0), (10, 6.0), (11, 1.0)];
/// Perc : une ponctuation, pas une boucle.
pub const PERC: &Weights = &[
    (11, 0.4),
    (12, 0.6),
    (14, 0.7),
    (16, 0.7),
    (19, 0.3),
    (20, 0.4),
    (22, 1.6),
    (24, 0.9),
    (27, 0.3),
    (28, 0.4),
    (30, 0.9),
];
/// 808 : intervalles depuis la fondamentale.
pub const BASS_INTERVALS: &Weights = &[
    (0, 10.0),
    (1, 2.0),
    (3, 2.0),
    (5, 1.5),
    (7, 1.5),
    (8, 2.0),
    (10, 1.5),
    (12, 0.8),
    (-2, 1.0),
];
/// 808 : départs libres dans la cellule, avec leur probabilité.
pub const BASS_FREE: &Weights = &[(12, 0.65), (20, 0.5), (22, 0.28)];
/// 808 : la note de la dernière cellule.
pub const BASS_LAST_CELL: &Weights = &[(3, 1.0), (8, 1.0), (10, 1.0)];
/// 808 : départ de la rafale de fin de phrase.
pub const BURST_START: &Weights = &[(20, 1.0), (24, 3.0), (26, 2.0)];
/// 808 : hauteur de chaque croche de la rafale (l'octave, puis on redescend par degrés).
pub const GLIDE_STEPS: [i32; 8] = [12, 12, 10, 10, 7, 7, 5, 5];
/// Roulements de charleston : où ils tombent dans la phrase.
pub const HAT_ROLL_AT: &Weights = &[(12, 24.0), (44, 14.0), (48, 22.0)];
/// Roulements de charleston : coups par pas.
pub const HAT_ROLL_K: &Weights = &[(2, 0.35), (3, 0.45), (4, 0.2)];
