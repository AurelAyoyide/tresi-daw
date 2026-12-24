//! Les poids du hood trap, mesurés sur les 10 grooves complets à 171 BPM du kit `JayStacksBeats`
//! (`docs/rythmes/HOOD-TRAP.md`) : pas de la cellule de deux mesures (0 à 31), nombre de fois sur les 10 cellules.
//! Chaque table suit l'ordre fixé par `tresi_core::weights` : positives croissantes, puis négatives.

use tresi_core::weights::Weights;

/// Kicks hors du 1 (la 808 part avec chacun).
pub const KICK: &Weights = &[
    (3, 1.0),
    (4, 1.0),
    (6, 7.0),
    (8, 1.0),
    (10, 2.0),
    (11, 1.0),
    (12, 8.0),
    (14, 2.0),
    (16, 1.0),
    (18, 3.0),
    (19, 1.0),
    (20, 5.0),
    (22, 4.0),
    (24, 3.0),
    (26, 5.0),
    (27, 1.0),
    (28, 2.0),
    (30, 1.0),
];

/// Accents de snare hors des pas 0 et 28, qui en ont toujours un.
pub const ACCENT: &Weights = &[
    (4, 1.0),
    (6, 8.0),
    (8, 2.0),
    (10, 1.0),
    (12, 8.0),
    (14, 2.0),
    (16, 3.0),
    (18, 3.0),
    (20, 4.0),
    (22, 6.0),
    (24, 2.0),
    (26, 1.0),
];

/// Notes fantômes de snare (coups doux d'une double croche).
pub const GHOST: &Weights = &[
    (2, 3.0),
    (3, 3.0),
    (4, 4.0),
    (6, 2.0),
    (8, 3.0),
    (10, 4.0),
    (11, 2.0),
    (12, 1.0),
    (14, 2.0),
    (16, 2.0),
    (18, 1.0),
    (20, 2.0),
    (22, 2.0),
    (23, 1.0),
    (24, 5.0),
    (25, 1.0),
    (26, 3.0),
    (27, 1.0),
];

/// Charleston ouverte.
pub const OPEN: &Weights = &[
    (0, 3.0),
    (4, 3.0),
    (6, 4.0),
    (8, 3.0),
    (12, 8.0),
    (14, 1.0),
    (16, 1.0),
    (20, 3.0),
    (22, 2.0),
    (24, 2.0),
    (28, 5.0),
];

/// Pas entre deux coups d'un roulement de charleston, en 24es de double croche : quadruples croches (6), triples
/// croches (12), octuples croches (3).
pub const HAT_ROLL_EVERY: &Weights = &[(3, 1.0), (6, 12.0), (12, 3.0)];

/// Pente d'un roulement : 0 monte, 1 descend, 2 plat.
pub const RAMP: &Weights = &[(0, 8.0), (1, 5.0), (2, 3.0)];
