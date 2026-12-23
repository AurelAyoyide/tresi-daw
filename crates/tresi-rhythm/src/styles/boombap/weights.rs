//! Les poids du boom bap, mesurés sur les kits (`docs/RYTHMIQUE-BOOM-BAP.md`).
//! Chaque table suit l'ordre de `Object.entries` du JavaScript : positives croissantes, puis négatives.

use tresi_core::weights::Weights;

/// Snare forte : le 2 et le 4.
pub const SNARE: [i32; 2] = [4, 12];
/// Kick, version 1 : le kit Samplephonics seul.
const KICK_V1: &Weights = &[
    (1, 0.32),
    (2, 0.3),
    (3, 0.28),
    (6, 0.19),
    (7, 0.31),
    (8, 0.79),
    (9, 0.27),
    (10, 0.57),
    (11, 0.37),
    (13, 0.1),
    (14, 0.15),
    (15, 0.2),
];
/// Kick, version 2 : 2/3 Samplephonics et 1/3 Clark Audio.
const KICK_V2: &Weights = &[
    (1, 0.25),
    (2, 0.44),
    (3, 0.21),
    (6, 0.22),
    (7, 0.23),
    (8, 0.7),
    (9, 0.18),
    (10, 0.66),
    (11, 0.25),
    (13, 0.07),
    (14, 0.14),
    (15, 0.16),
];
/// Coups doux de snare.
pub const GHOST: &Weights = &[
    (2, 15.0),
    (6, 18.0),
    (7, 14.0),
    (9, 7.0),
    (10, 31.0),
    (14, 13.0),
    (15, 11.0),
];
/// Charleston : probabilité des doubles croches.
pub const HAT_SIXTEENTHS: &Weights = &[
    (1, 0.09),
    (3, 0.14),
    (5, 0.17),
    (7, 0.28),
    (9, 0.18),
    (11, 0.12),
    (13, 0.15),
    (15, 0.24),
];
/// Basse : la fondamentale surtout, puis quinte, septième, octave (ligne jazzy).
pub const BASS_INTERVALS: &Weights = &[(0, 6.0), (3, 1.0), (5, 1.0), (7, 2.2), (10, 1.6), (12, 1.2)];
/// Basse : la note de la dernière cellule.
pub const BASS_LAST_CELL: &Weights = &[(3, 1.0), (5, 1.0), (10, 1.0)];

/// Les poids du kick de cette version du moteur.
pub const fn kick(version: u32) -> &'static Weights {
    if version == 1 { KICK_V1 } else { KICK_V2 }
}
