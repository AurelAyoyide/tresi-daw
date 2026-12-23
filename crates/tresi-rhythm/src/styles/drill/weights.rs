//! Les poids de la drill, mesurés sur le kit (`docs/rythmes/DRILL.md`).
//! Chaque table suit l'ordre fixé par `tresi_core::weights` : positives croissantes, puis négatives.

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
/// 808 de la drill 3 : intervalles quand elle change de note, depuis la fondamentale. Mesurés sur les 808 de 46
/// morceaux de UK drill (docs/mesures/JAYSTACKS.md), fondamentale retirée : quinte 9,5 %, sixte mineure 8,5 %…
pub const BASS_MOVES_V3: &Weights = &[
    (1, 5.1),
    (2, 2.7),
    (3, 3.6),
    (5, 4.1),
    (7, 9.5),
    (8, 8.5),
    (10, 1.5),
    (11, 2.8),
];
/// 808 de la drill 3 : l'écart d'un glissé, toujours vers le haut, au plus une octave (mesuré : octave 22 %, quinte et
/// sixte mineure 7 %… ; les glissés de plus d'une octave du kit sont laissés de côté, règle de la drill 2).
pub const SLIDE_UP_V3: &Weights = &[(5, 4.0), (7, 7.0), (8, 7.0), (10, 5.0), (11, 4.0), (12, 22.0)];
/// 808 de la drill 3 : où tombe un glissé dans la cellule de 2 mesures (pas de départ, poids mesurés).
pub const SLIDE_AT_V3: &Weights = &[(16, 5.0), (20, 12.0), (24, 32.0), (28, 42.0)];
