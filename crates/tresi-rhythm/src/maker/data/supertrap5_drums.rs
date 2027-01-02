//! Les grilles de `supertrap-5`, prises dans la version 4, validée à l'écoute (`docs/rythmes/SUPER-TRAP.md`).

use crate::maker::data::{ALL, band, each, forces, groove, line, manner, often};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{Band, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};

/// Les grosses caisses que joue la version 4, chacune avec sa 808.
pub const KICKS: &[Family] = &each::<8>(&[
    (
        20.7,
        [
            100, 0, 0, 0, 0, 0, 100, 0, 0, 0, 15, 0, 90, 0, 20, 0, 15, 0, 20, 0, 100, 0, 25, 0, 0, 0, 85, 0, 35, 0, 45,
            0,
        ],
    ),
    (
        13.1,
        [
            100, 0, 0, 0, 0, 0, 75, 0, 0, 0, 20, 0, 70, 0, 25, 0, 20, 0, 20, 0, 0, 0, 30, 0, 0, 0, 65, 0, 10, 0, 60, 0,
        ],
    ),
    (
        13.0,
        [
            100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 80, 0, 10, 0, 15, 0, 30, 0, 100, 0, 30, 0, 0, 0, 70, 0, 10, 0, 50, 0,
        ],
    ),
    (
        11.9,
        [
            100, 0, 0, 0, 0, 0, 15, 0, 0, 0, 15, 0, 85, 0, 25, 0, 20, 0, 25, 0, 30, 0, 20, 0, 0, 0, 85, 10, 85, 5, 10,
            0,
        ],
    ),
    (
        11.5,
        [
            100, 0, 0, 0, 0, 0, 70, 0, 0, 0, 20, 0, 100, 0, 15, 0, 20, 0, 30, 0, 70, 0, 20, 0, 0, 0, 0, 10, 100, 5, 45,
            0,
        ],
    ),
    (
        11.3,
        [
            100, 0, 0, 0, 0, 0, 80, 0, 0, 0, 10, 0, 0, 0, 15, 0, 15, 0, 15, 0, 80, 0, 25, 0, 0, 0, 70, 10, 100, 5, 35,
            0,
        ],
    ),
    (
        9.5,
        [
            100, 0, 0, 0, 0, 0, 15, 0, 0, 0, 10, 0, 45, 0, 90, 0, 25, 0, 25, 0, 75, 0, 20, 0, 0, 0, 30, 0, 55, 5, 65, 0,
        ],
    ),
    (
        9.1,
        [
            100, 0, 0, 0, 0, 0, 90, 0, 0, 0, 15, 0, 20, 0, 15, 0, 20, 0, 80, 0, 90, 0, 30, 0, 0, 0, 15, 0, 25, 0, 45, 0,
        ],
    ),
]);

/// La 808 de chaque grosse caisse : sous le kick, puis seule.
pub const LINES: &[Line] = &[
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 40, 5, 0, 5, 0, 5, 0, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 45, 10, 0, 10, 0, 5, 0, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 45, 5, 0, 5, 0, 0, 0, 0,
        ],
    ),
    line(
        ALL,
        [
            0, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 40, 10, 0, 5, 0, 0, 0, 0,
        ],
    ),
    line(ALL, often(&[], &[(8, 20), (11, 10), (24, 30), (29, 10)])),
    line(ALL, often(&[], &[(8, 20), (24, 40), (25, 5), (27, 10)])),
    line(ALL, often(&[], &[(8, 20), (15, 5), (24, 35)])),
    line(ALL, often(&[], &[(8, 25), (19, 30), (24, 40)])),
];

/// Le clap sur le 3, parfois un coup de plus.
pub const WAYS: &[(f64, &[u8])] = &[(49.6, &[8, 24]), (38.9, &[8, 18, 24]), (11.6, &[8, 24, 28])];

/// La charleston, très dense, ou des croches simples.
pub const HATS: &[Manner] = &[
    manner(
        42.3,
        [
            85, 30, 80, 10, 75, 40, 85, 15, 75, 15, 80, 15, 80, 30, 80, 20, 85, 35, 85, 10, 70, 40, 80, 15, 75, 15, 80,
            15, 80, 35, 0, 20,
        ],
        0.6,
    ),
    manner(
        21.4,
        [
            85, 30, 85, 10, 75, 40, 85, 15, 80, 15, 80, 15, 80, 30, 75, 15, 85, 35, 80, 10, 75, 40, 0, 15, 70, 15, 75,
            15, 80, 35, 100, 15,
        ],
        0.6,
    ),
    manner(
        20.2,
        [
            85, 25, 85, 10, 80, 30, 85, 15, 80, 10, 80, 15, 85, 25, 100, 15, 85, 30, 85, 5, 75, 40, 100, 10, 80, 10,
            80, 15, 80, 30, 100, 15,
        ],
        0.6,
    ),
    manner(
        16.0,
        [
            90, 30, 85, 10, 80, 40, 80, 15, 80, 15, 80, 15, 80, 30, 0, 20, 85, 35, 80, 10, 75, 40, 100, 15, 80, 15, 80,
            15, 80, 35, 100, 15,
        ],
        0.6,
    ),
];

/// La caisse claire de remplissage, l'ouverte et l'ornement, chacun à une place.
pub const COLOURS: &[Colour] = &[
    groove(
        Snare,
        100,
        &[
            (
                37.7,
                [
                    5, 0, 15, 0, 0, 0, 0, 0, 0, 0, 5, 0, 5, 0, 55, 0, 5, 0, 35, 0, 55, 0, 65, 0, 0, 0, 65, 10, 85, 5,
                    65, 0,
                ],
            ),
            (
                35.7,
                [
                    0, 0, 30, 0, 0, 0, 5, 0, 0, 0, 20, 0, 40, 0, 15, 0, 35, 0, 45, 0, 30, 0, 25, 0, 0, 0, 35, 0, 90,
                    30, 35, 0,
                ],
            ),
            (
                26.7,
                [
                    5, 0, 40, 0, 5, 0, 10, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 60, 0, 80, 0, 90, 30, 0, 0, 90, 35, 90,
                    30, 95, 55,
                ],
            ),
        ],
    ),
    Colour::Spot {
        key: OpenHat,
        presence: 80,
        places: &[(14, 3.0), (6, 1.0)],
        figures: &[(1.0, &[0, 2, 4, 6]), (1.0, &[1, 3, 5, 7])],
        avoid: &[],
    },
    Colour::Spot {
        key: Perc,
        presence: 60,
        places: &[(10, 1.0), (12, 2.0), (14, 3.0)],
        figures: &[(1.0, &[7]), (2.0, &[3, 7]), (1.5, &[1, 3, 5, 7])],
        avoid: &[],
    },
];

/// Les vélocités de la version validée, du plus fort au plus doux.
pub const FORCES: &[Forces] = &[
    forces(Kick, [(115, 126), (101, 117), (101, 117)]),
    forces(Clap, [(110, 125), (97, 111), (97, 111)]),
    forces(Snare, [(90, 121), (97, 121), (97, 121)]),
    forces(Hat, [(97, 120), (83, 120), (80, 103)]),
    forces(OpenHat, [(77, 102), (77, 102), (77, 102)]),
    forces(Perc, [(81, 97), (81, 97), (81, 97)]),
    forces(Bass808, [(118, 127), (84, 123), (90, 114)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
pub const DENSITY: &[Band] = &[
    band(Kick, 0.5, 5.75),
    band(Clap, 0.5, 2.25),
    band(Snare, 0.75, 6.0),
    band(Hat, 5.5, 13.75),
    band(OpenHat, 0.0, 1.25),
    band(Perc, 0.0, 1.25),
    band(Bass808, 1.0, 6.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
pub const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 30.0),
    (Ending::Fill(Snare, &[240, 300, 360, 420]), 30.0),
    (Ending::Kick(&[10, 11, 13, 14]), 13.3),
    (Ending::LowRun(&[14]), 13.3),
    (Ending::Mute(&[Hat], 12), 13.3),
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
