//! Les grilles de `dancehalltrap-4`, prises dans la version 3, validée à l'écoute (`docs/rythmes/DANCEHALL.md`).

use crate::maker::data::{ON_KICKS, band, bars, each, forces, groove, manner, often, sure};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{Band, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Snare};

/// Le kick 0, 6, 10, et ses variantes.
pub const KICKS: &[Family] = &each::<8>(&[
    (
        29.0,
        often(&[0, 6, 10, 16, 19, 26], &[(14, 25), (22, 20), (25, 20), (30, 20)]),
    ),
    (16.5, often(&[0, 6, 10, 16, 26], &[(14, 25)])),
    (
        13.0,
        often(&[0, 6, 10, 16, 22, 26, 30], &[(14, 25), (19, 40), (25, 40)]),
    ),
    (8.8, often(&[0, 6, 10, 16, 25, 26], &[(14, 30)])),
    (8.5, often(&[0, 6, 10, 16, 22, 26], &[(14, 25)])),
    (8.2, often(&[0, 6, 10, 16, 25, 26, 30], &[(14, 30), (19, 40)])),
    (8.2, often(&[0, 6, 10, 16, 26, 30], &[(14, 25)])),
    (7.8, often(&[0, 6, 10, 16, 22, 25, 26], &[(14, 25), (19, 40)])),
]);

/// La 808, sous le kick.
pub const LINES: &[Line] = &[
    ON_KICKS, ON_KICKS, ON_KICKS, ON_KICKS, ON_KICKS, ON_KICKS, ON_KICKS, ON_KICKS,
];

/// La caisse claire : 3 et 12.
pub const WAYS: &[(f64, &[u8])] = &[(100.0, &[3, 12, 19, 28])];

/// La charleston qui rebondit : des rafales de trois ou quatre doubles croches collées, à une place qui change.
pub const HATS: &[Manner] = &[
    manner(
        9.7,
        [
            45, 0, 0, 5, 10, 30, 70, 80, 85, 75, 60, 20, 5, 0, 0, 0, 35, 0, 5, 5, 5, 5, 45, 5, 5, 20, 60, 65, 90, 80,
            55, 25,
        ],
        0.0,
    ),
    manner(
        9.7,
        [
            40, 0, 0, 0, 0, 10, 60, 50, 70, 75, 80, 50, 30, 15, 0, 0, 45, 0, 0, 0, 0, 10, 60, 60, 90, 85, 75, 30, 5, 0,
            0, 0,
        ],
        0.0,
    ),
    manner(
        9.4,
        [
            45, 0, 0, 5, 5, 10, 50, 5, 5, 15, 55, 70, 95, 85, 55, 20, 35, 0, 5, 5, 10, 10, 45, 10, 10, 25, 65, 70, 85,
            75, 50, 25,
        ],
        0.0,
    ),
    manner(
        9.0,
        [
            55, 40, 70, 85, 80, 55, 60, 15, 10, 10, 30, 10, 5, 0, 0, 0, 40, 0, 0, 0, 5, 10, 45, 0, 0, 5, 45, 55, 85,
            95, 70, 35,
        ],
        0.0,
    ),
    manner(
        8.8,
        [
            45, 0, 25, 65, 90, 100, 80, 30, 10, 10, 30, 5, 5, 5, 0, 0, 40, 0, 0, 0, 10, 30, 70, 70, 70, 65, 65, 30, 15,
            0, 0, 0,
        ],
        0.0,
    ),
    manner(
        8.7,
        [
            50, 0, 0, 0, 5, 10, 45, 10, 5, 0, 25, 20, 75, 100, 100, 65, 50, 15, 25, 30, 35, 45, 75, 55, 55, 45, 50, 20,
            10, 5, 0, 0,
        ],
        0.0,
    ),
    manner(
        8.2,
        [
            65, 80, 100, 85, 50, 15, 40, 0, 5, 10, 35, 10, 10, 10, 5, 0, 50, 35, 60, 80, 80, 60, 65, 15, 5, 5, 35, 10,
            10, 5, 0, 0,
        ],
        0.0,
    ),
    manner(
        7.8,
        [
            40, 0, 0, 5, 20, 45, 80, 90, 80, 55, 50, 5, 0, 0, 0, 0, 40, 5, 25, 55, 85, 95, 85, 40, 15, 0, 25, 5, 5, 5,
            0, 0,
        ],
        0.0,
    ),
    manner(
        7.6,
        [
            45, 0, 0, 0, 0, 0, 50, 35, 55, 70, 75, 65, 45, 25, 10, 0, 70, 90, 100, 85, 40, 10, 45, 5, 10, 10, 35, 10,
            10, 0, 0, 0,
        ],
        0.0,
    ),
    manner(
        7.5,
        [
            40, 0, 0, 0, 5, 10, 45, 10, 15, 45, 85, 100, 85, 50, 20, 0, 40, 0, 30, 55, 85, 90, 85, 40, 15, 10, 30, 5,
            5, 0, 0, 0,
        ],
        0.0,
    ),
    manner(
        7.0,
        [
            45, 0, 25, 55, 85, 100, 85, 35, 15, 10, 35, 10, 10, 10, 5, 0, 60, 70, 95, 85, 55, 20, 45, 5, 10, 10, 35,
            10, 10, 5, 0, 0,
        ],
        0.0,
    ),
    manner(
        6.8,
        [
            70, 90, 100, 80, 35, 5, 35, 5, 5, 10, 30, 10, 10, 10, 0, 0, 35, 0, 0, 0, 5, 25, 65, 60, 75, 75, 70, 40, 20,
            5, 0, 0,
        ],
        0.0,
    ),
];

/// Le clap, sur le 12 seulement.
pub const COLOURS: &[Colour] = &[groove(
    Clap,
    39,
    &[(15.0, sure(&[28])), (14.7, bars(&[12], &[])), (9.7, sure(&[12]))],
)];

/// Les vélocités de la version validée, du plus fort au plus doux.
pub const FORCES: &[Forces] = &[
    forces(Kick, [(106, 121), (89, 121), (86, 104)]),
    forces(Snare, [(106, 121), (106, 121), (106, 121)]),
    forces(Clap, [(86, 104), (86, 104), (86, 104)]),
    forces(Hat, [(57, 102), (57, 101), (58, 103)]),
    forces(Bass808, [(101, 117), (101, 117), (101, 117)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
pub const DENSITY: &[Band] = &[
    band(Kick, 2.25, 5.5),
    band(Snare, 1.5, 2.75),
    band(Clap, 0.0, 1.75),
    band(Hat, 3.0, 8.0),
    band(Bass808, 2.25, 5.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
pub const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[9, 10, 14]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
pub const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 1.0), (Touch::Less(Bass808), 1.0)];
