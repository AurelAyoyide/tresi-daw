//! Les poids de la trap, par version (`docs/RYTHMIQUE-TRAP.md`).
//! Chaque table suit l'ordre de `Object.entries` du JavaScript : positives croissantes, puis négatives.

use tresi_core::weights::Weights;

// ── Version 1 ──
pub const KICK_V1: &Weights = &[
    (2, 0.3),
    (3, 0.5),
    (6, 0.6),
    (7, 0.9),
    (10, 1.2),
    (11, 0.9),
    (12, 0.4),
    (13, 0.5),
    (14, 0.8),
    (15, 0.4),
];
pub const PERC_V1: &Weights = &[
    (3, 1.0),
    (5, 0.6),
    (7, 0.8),
    (11, 1.0),
    (13, 0.7),
    (15, 0.9),
    (19, 0.8),
    (21, 0.5),
    (23, 0.7),
    (27, 0.9),
    (29, 0.6),
    (31, 0.8),
];
pub const BASS_INTERVALS_V1: &Weights = &[(0, 10.0), (3, 1.5), (5, 1.0), (7, 2.0), (10, 1.5), (12, 1.5), (-2, 1.0)];
pub const PICKUP_V1: &Weights = &[(13, 0.5), (14, 1.0), (15, 1.4)];
pub const OPEN_AT_V1: &Weights = &[(6, 1.0), (14, 2.0)];
pub const BASS_TURN_V1: &Weights = &[(7, 1.0), (12, 2.0), (-5, 1.0)];

// ── Versions 1 et 2 : roulements de charleston ──
pub const ROLL_TYPE: &Weights = &[(0, 0.45), (1, 0.35), (2, 0.2)];
pub const ROLL_END: &Weights = &[(4, 0.5), (8, 1.0), (12, 0.6), (16, 1.3)];
/// Roulement de snare de fin de boucle : son départ dans la 8e mesure.
pub const SNARE_ROLL_FROM: &Weights = &[(12, 2.0), (13, 1.0), (14, 1.0)];

// ── Version 2 ──
pub const KICK_V2: &Weights = &[
    (1, 0.04),
    (2, 0.4),
    (4, 0.85),
    (6, 0.6),
    (10, 0.85),
    (12, 1.0),
    (13, 0.04),
    (14, 0.28),
    (15, 0.04),
];
/// Probabilité de chaque croche de charleston (pas 0, 2, …, 14).
pub const HAT_EIGHTH_PROB_V2: [f64; 8] = [0.95, 0.8, 0.95, 0.9, 0.95, 0.8, 0.85, 0.75];
pub const HAT_16TH_V2: &Weights = &[
    (1, 0.24),
    (3, 0.18),
    (5, 0.34),
    (7, 0.45),
    (9, 0.18),
    (11, 0.17),
    (13, 0.17),
    (15, 0.1),
];
pub const OPEN_V2: &Weights = &[(0, 1.0), (4, 3.0), (8, 0.8), (12, 3.0), (14, 0.6)];
pub const PERC_V2: &Weights = &[
    (0, 0.35),
    (2, 0.95),
    (4, 1.3),
    (6, 1.9),
    (12, 0.6),
    (13, 0.15),
    (14, 1.9),
    (15, 0.15),
];
/// Snare/clap d'appel (versions 2 à 4).
pub const SNARE_EXTRA: &Weights = &[(2, 1.5), (6, 0.3), (10, 0.5), (14, 1.4)];
pub const BASS_STEPS_V2: &Weights = &[
    (0, 4.2),
    (1, 1.2),
    (2, 1.2),
    (3, 0.4),
    (4, 1.6),
    (5, 0.8),
    (6, 1.0),
    (7, 0.5),
    (8, 1.4),
    (9, 0.3),
    (10, 2.1),
    (11, 0.6),
    (12, 3.6),
    (13, 1.1),
    (14, 2.2),
    (15, 0.7),
];
pub const BASS_INTERVALS_V2: &Weights = &[
    (0, 5.7),
    (1, 0.6),
    (2, 1.6),
    (3, 0.7),
    (4, 0.7),
    (5, 1.7),
    (7, 0.3),
    (10, 0.2),
    (12, 0.2),
    (-3, 1.9),
    (-5, 1.1),
    (-4, 0.9),
    (-2, 0.4),
    (-6, 0.4),
    (-1, 0.2),
];
pub const GLIDE_ALT_V2: &Weights = &[(2, 1.4), (3, 1.4), (5, 1.4), (-5, 1.0), (-4, 1.0), (-2, 1.2)];

// ── Versions 3 et 4 ──
pub const BASS_CELL_V3: &Weights = &[
    (6, 0.12),
    (10, 0.04),
    (12, 0.37),
    (14, 0.04),
    (18, 0.12),
    (20, 0.23),
    (24, 0.19),
    (26, 0.25),
    (28, 0.08),
    (30, 0.1),
];
pub const KICK_CELL_V3: &Weights = &[
    (2, 0.1),
    (4, 0.12),
    (6, 0.25),
    (10, 0.23),
    (12, 0.27),
    (14, 0.04),
    (18, 0.23),
    (20, 0.31),
    (22, 0.23),
    (26, 0.33),
    (28, 0.25),
    (30, 0.21),
];
/// Une note de 808 hors du départ de la cellule a un kick avec elle 4 fois sur 10 (hors clap).
pub const BASS_WITH_KICK_V3: f64 = 0.4;
pub const BASS_INTERVALS_V3: &Weights = &[
    (0, 4.5),
    (1, 0.7),
    (3, 0.9),
    (5, 0.8),
    (7, 0.6),
    (12, 0.25),
    (-2, 1.0),
    (-5, 0.7),
    (-1, 0.4),
    (-4, 0.3),
    (-12, 0.2),
];
/// Charleston : poids des doubles croches impaires (pas 1, 3, …, 15).
pub const HAT_ODD_V3: [f64; 8] = [0.1, 0.14, 0.22, 0.3, 0.08, 0.1, 0.18, 0.12];
pub const ROLL_TYPES_V3: &Weights = &[(0, 0.62), (1, 0.25), (2, 0.11), (3, 0.02)];
pub const ROLL_LAND_V3: &Weights = &[(4, 1.5), (6, 0.5), (8, 3.0), (10, 0.5), (12, 1.2), (14, 0.6), (16, 2.2)];
pub const OPEN_V3: &Weights = &[(0, 2.5), (2, 0.4), (4, 3.5), (8, 0.8), (12, 4.5), (14, 0.7)];
pub const PERC_V3: &Weights = &[
    (0, 1.2),
    (2, 1.0),
    (4, 1.6),
    (5, 0.5),
    (6, 1.5),
    (8, 0.9),
    (12, 0.8),
    (13, 0.5),
    (14, 1.8),
];
/// Version 4 : la perc reste sur les croches (sans les pas 5 et 13).
pub const PERC_V4: &Weights = &[(0, 1.2), (2, 1.0), (4, 1.6), (6, 1.5), (8, 0.9), (12, 0.8), (14, 1.8)];
pub const MODE_SNARE_K_V3: &Weights = &[(2, 0.55), (3, 0.3), (4, 0.15)];
