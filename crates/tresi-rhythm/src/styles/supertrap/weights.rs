//! Les poids de la super trap, mesurés sur le kit DEMON DRUMS de `YUNGVLONESMOK` (`docs/rythmes/SUPER-TRAP.md`) :
//! en % des coups du kit, sauf mention. Chaque table suit l'ordre fixé par `tresi_core::weights` : positives
//! croissantes, puis négatives.

use tresi_core::weights::Weights;

/// La seconde cellule d'une piste : la même (0), la même avec une autre 2e mesure (1), une autre (2). Comptes des
/// fichiers du kit, cellule 1 contre cellule 2.
pub const VARIANT_808: &Weights = &[(0, 7.0), (1, 17.0), (2, 11.0)];
pub const VARIANT_HAT: &Weights = &[(0, 8.0), (1, 7.0), (2, 9.0)];

/// Départs de 808 hors du 1 de la cellule (35 fichiers ; le 1 en a 17 %).
pub const BASS_STEPS: &Weights = &[
    (6, 10.0),
    (8, 3.0),
    (10, 1.0),
    (12, 12.0),
    (14, 3.0),
    (16, 2.0),
    (18, 3.0),
    (20, 14.0),
    (22, 3.0),
    (24, 5.0),
    (26, 9.0),
    (27, 1.0),
    (28, 7.0),
    (29, 1.0),
    (30, 7.0),
];

/// Hauteur d'une note de 808 avant le pas 24 (hors le 1), depuis la fondamentale : comptes des 466 notes du kit,
/// la fondamentale 62 %.
pub const EARLY: &Weights = &[
    (0, 291.0),
    (1, 9.0),
    (3, 19.0),
    (5, 18.0),
    (6, 9.0),
    (8, 6.0),
    (12, 19.0),
    (-7, 18.0),
    (-1, 15.0),
    (-12, 15.0),
    (-5, 11.0),
    (-4, 6.0),
];

/// Hauteur d'une note de 808 à partir du pas 24 : 336 notes, la fondamentale 34 % ; la fin de cellule monte à
/// l'octave et à la quinte, ou descend à la quinte du dessous.
pub const LATE: &Weights = &[
    (0, 115.0),
    (2, 6.0),
    (3, 6.0),
    (5, 17.0),
    (6, 8.0),
    (7, 35.0),
    (8, 7.0),
    (12, 41.0),
    (-5, 30.0),
    (-4, 21.0),
    (-12, 10.0),
    (-8, 5.0),
];

/// Charleston principale : chance qu'un pas de la mesure ait un coup, hors roulement. La forme suit la part des coups
/// sur la grille du kit ; le niveau est réglé pour ses 14 coups par mesure (médiane, quartiles 9 et 19).
pub const HAT_ON: [f64; 16] = [
    0.76, 0.4, 0.76, 0.08, 0.64, 0.48, 0.76, 0.16, 0.64, 0.16, 0.72, 0.16, 0.72, 0.4, 0.76, 0.24,
];

/// Écart entre deux coups d'un roulement, en 24es de pas : sextolets (4) 1313 fois, triolets (8) 598, quadruples
/// croches (6) 64, 12es de pas (2) 56.
pub const HAT_ROLL_EVERY: &Weights = &[(2, 56.0), (4, 1313.0), (6, 64.0), (8, 598.0)];

/// Durée d'un roulement de charleston, en pas (médiane 1, quartiles 0,83 et 2).
pub const HAT_ROLL_SPAN: &Weights = &[(1, 3.0), (2, 1.0)];

/// Ouvertes, pas de la mesure (4 fichiers).
pub const OPEN: &Weights = &[
    (0, 8.0),
    (2, 8.0),
    (4, 5.0),
    (6, 9.0),
    (8, 9.0),
    (10, 10.0),
    (12, 12.0),
    (14, 8.0),
];

/// Snare d'accent et de remplissage, sur une phrase de 4 mesures (17 fichiers ; le pas 8, celui du clap, est laissé
/// au clap) : coups par mesure, puis pas de chaque mesure.
pub const SNARE_PER_BAR: [f64; 4] = [1.8, 4.1, 1.0, 5.8];
pub const SNARE_BARS: [&Weights; 4] = [
    &[
        (0, 3.0),
        (2, 13.0),
        (4, 3.0),
        (6, 3.0),
        (10, 10.0),
        (12, 16.0),
        (13, 6.0),
        (14, 23.0),
    ],
    &[
        (0, 7.0),
        (2, 11.0),
        (4, 3.0),
        (6, 10.0),
        (10, 6.0),
        (12, 29.0),
        (13, 7.0),
        (14, 10.0),
    ],
    &[(0, 6.0), (2, 24.0), (4, 6.0), (6, 6.0), (14, 29.0)],
    &[
        (2, 6.0),
        (4, 8.0),
        (6, 10.0),
        (7, 3.0),
        (10, 18.0),
        (11, 3.0),
        (12, 15.0),
        (13, 3.0),
        (14, 14.0),
        (15, 4.0),
    ],
];
/// Écart d'un roulement de snare, en 24es de pas : triolets (8) 84 fois, quadruples croches (6) 28, triolets de
/// croches (16) 15.
pub const SNARE_ROLL_EVERY: &Weights = &[(6, 28.0), (8, 84.0), (16, 15.0)];

/// Figures de perc d'une cellule, en pas (7 fichiers : un motif par fichier, joué à chaque cellule).
pub const PERC_FIGURES: [&[i32]; 5] = [&[2, 4, 6], &[10, 14], &[18, 20], &[10, 12, 30], &[14, 16, 18]];
pub const PERC_WEIGHTS: [f64; 5] = [2.0, 1.0, 2.0, 1.0, 1.0];
