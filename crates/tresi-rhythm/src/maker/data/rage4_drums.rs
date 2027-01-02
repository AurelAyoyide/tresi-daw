//! Les grilles de `rage-4`, prises dans la version 2, validée à l'écoute (`docs/rythmes/RAGE.md`).

use crate::maker::data::{ALL, band, each, forces, groove, line, manner, often, sure};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{Band, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};

/// Les grosses caisses que joue la version 2, chacune avec sa 808.
pub const KICKS: &[Family] = &each::<8>(&[
    (
        19.2,
        [
            100, 0, 5, 0, 15, 0, 15, 0, 0, 0, 10, 0, 70, 0, 0, 0, 90, 0, 10, 0, 15, 0, 10, 0, 0, 0, 10, 0, 75, 0, 0, 0,
        ],
    ),
    (
        16.3,
        [
            100, 0, 15, 0, 10, 0, 5, 0, 0, 0, 10, 0, 15, 0, 10, 0, 0, 0, 10, 0, 10, 0, 10, 0, 0, 0, 10, 0, 25, 0, 10, 0,
        ],
    ),
    (
        14.1,
        [
            100, 0, 30, 0, 10, 0, 10, 0, 0, 0, 10, 0, 0, 0, 0, 0, 100, 0, 10, 0, 20, 0, 10, 0, 0, 0, 10, 0, 10, 0, 0, 0,
        ],
    ),
    (
        12.2,
        [
            100, 0, 15, 0, 10, 0, 15, 0, 0, 0, 10, 0, 45, 0, 30, 0, 80, 0, 0, 0, 5, 0, 5, 0, 0, 0, 0, 0, 95, 0, 95, 0,
        ],
    ),
    (
        10.4,
        [
            100, 0, 10, 0, 10, 0, 5, 0, 0, 0, 5, 0, 80, 0, 10, 0, 75, 0, 15, 0, 10, 0, 5, 0, 0, 0, 10, 0, 0, 0, 80, 0,
        ],
    ),
    (
        10.0,
        [
            100, 0, 10, 0, 5, 0, 0, 0, 0, 0, 0, 0, 25, 0, 90, 0, 85, 0, 10, 0, 10, 0, 10, 0, 0, 0, 10, 0, 90, 0, 0, 0,
        ],
    ),
    (
        9.3,
        [
            100, 0, 5, 0, 15, 0, 10, 0, 0, 0, 10, 0, 0, 0, 65, 0, 90, 0, 10, 0, 15, 0, 10, 0, 0, 0, 10, 0, 0, 0, 70, 0,
        ],
    ),
    (
        8.5,
        [
            100, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 75, 0, 70, 0, 80, 0, 55, 0, 15, 0, 15, 0, 0, 0, 15, 0, 10, 0, 0, 0,
        ],
    ),
]);

/// La 808 de chaque grosse caisse : sous le kick, puis seule.
pub const LINES: &[Line] = &[
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 5, 0, 35, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 15, 0, 0, 0, 40, 0, 0, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 5, 0, 0, 0, 20, 0, 0, 0, 20, 0, 10, 0, 0, 0, 5, 0, 0, 0, 0, 0, 20, 0, 0, 0, 25, 0, 10, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 15, 0, 5, 0, 5, 0, 20, 0, 0, 0, 15, 0, 10, 0, 0, 0, 10, 0, 5, 0, 5, 0, 25, 0, 5, 0, 20, 0, 15, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 5, 0, 0, 0, 20, 0, 5, 0, 20, 0, 5, 0, 0, 0, 5, 0, 0, 0, 0, 0, 5, 0, 0, 0, 100, 0, 100, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 100, 0, 5, 0, 0, 0, 0, 0, 5, 0, 0, 0, 15, 0, 0, 0, 10, 0, 100, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 5, 0, 15, 0, 0, 0, 15, 0, 100, 0, 0, 0, 0, 0, 0, 0, 5, 0, 15, 0, 0, 0, 100, 0, 10, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 5, 0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0, 5, 0, 15, 0, 0, 0, 5, 0, 35, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 40, 0, 35, 0, 0, 0, 10, 0, 0, 0, 0, 0, 20, 0, 5, 0, 10, 0, 10, 0,
        ],
    ),
];

/// Le clap sur le 3, et ses coups en plus.
pub const WAYS: &[(f64, &[u8])] = &[
    (50.6, &[8, 24]),
    (18.3, &[8, 24, 28]),
    (13.2, &[8, 24, 30]),
    (9.2, &[8, 20, 24]),
    (8.8, &[8, 22, 24]),
];

/// Les trois manières de la charleston : clairsemée, en croches, en rafales.
pub const HATS: &[Manner] = &[
    manner(
        53.1,
        [
            70, 0, 85, 0, 80, 10, 75, 0, 100, 10, 80, 5, 100, 0, 80, 0, 100, 0, 80, 0, 100, 10, 80, 0, 100, 10, 80, 5,
            100, 0, 70, 0,
        ],
        0.6,
    ),
    manner(
        20.3,
        [
            70, 55, 100, 0, 85, 10, 90, 0, 100, 15, 95, 10, 100, 5, 95, 0, 100, 60, 100, 0, 100, 10, 95, 0, 100, 10,
            95, 5, 100, 5, 80, 0,
        ],
        0.6,
    ),
    manner(
        18.4,
        [
            100, 100, 100, 0, 0, 0, 75, 0, 0, 0, 0, 0, 0, 0, 10, 0, 100, 100, 100, 0, 0, 0, 0, 0, 80, 0, 80, 0, 80, 0,
            10, 0,
        ],
        0.6,
    ),
    manner(
        8.2,
        [
            0, 100, 100, 0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0, 15, 0, 100, 100, 100, 0, 0, 0, 0, 0, 85, 0, 80, 0, 80, 0,
            10, 0,
        ],
        0.6,
    ),
];

/// La caisse claire sur le 2, l'ouverte à une place, la perc rare.
pub const COLOURS: &[Colour] = &[
    groove(Snare, 45, &[(1.0, sure(&[4]))]),
    Colour::Spot {
        key: OpenHat,
        presence: 100,
        places: &[(0, 6.0), (4, 3.0), (6, 1.0)],
        figures: &[(2.0, &[2]), (2.0, &[2, 6]), (1.0, &[0, 2, 4, 6])],
        avoid: &[],
    },
    groove(
        Perc,
        94,
        &[
            (
                65.5,
                [
                    5, 0, 0, 0, 0, 0, 5, 0, 0, 0, 5, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 15, 0, 45, 0, 15, 0,
                ],
            ),
            (20.2, often(&[12], &[(28, 15)])),
            (8.6, often(&[16], &[(28, 10)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
pub const FORCES: &[Forces] = &[
    forces(Kick, [(117, 126), (105, 117), (105, 117)]),
    forces(Clap, [(103, 119), (99, 109), (99, 109)]),
    forces(Snare, [(52, 103), (68, 99), (60, 106)]),
    forces(Hat, [(97, 109), (87, 99), (77, 91)]),
    forces(OpenHat, [(91, 103), (91, 104), (91, 104)]),
    forces(Perc, [(85, 99), (85, 99), (85, 99)]),
    forces(Bass808, [(111, 121), (101, 115), (101, 115)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
pub const DENSITY: &[Band] = &[
    band(Kick, 0.25, 4.5),
    band(Clap, 0.5, 2.25),
    band(Snare, 0.0, 2.25),
    band(Hat, 3.0, 14.5),
    band(OpenHat, 0.25, 1.25),
    band(Perc, 0.0, 1.75),
    band(Bass808, 0.75, 4.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
pub const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 45.0),
    (Ending::Kick(&[10]), 18.3),
    (Ending::LowRun(&[14]), 18.3),
    (Ending::Mute(&[Hat], 12), 18.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
pub const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
