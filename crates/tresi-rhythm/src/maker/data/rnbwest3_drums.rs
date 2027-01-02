//! Les grilles de `rnbwest-3`, prises dans la version 2, validée à l'écoute (`docs/rythmes/RNB-WESTCOAST.md`).

use crate::maker::data::{ON_KICKS, band, bars, eighths, forces, groove, manner, often, sure};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{Band, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker, Tom};

/// Les grosses caisses des six modèles.
pub const KICKS: &[Family] = &[
    Family {
        weight: 16.7,
        kick: often(&[0, 3, 6, 26], &[(30, 30)]),
        line: 0,
    },
    Family {
        weight: 16.7,
        kick: often(&[0, 3, 6, 24], &[(30, 30)]),
        line: 0,
    },
    Family {
        weight: 16.7,
        kick: often(&[0, 6, 16, 22], &[(30, 40)]),
        line: 0,
    },
    Family {
        weight: 16.7,
        kick: often(&[0, 6, 16], &[(8, 60), (22, 80)]),
        line: 0,
    },
    Family {
        weight: 16.7,
        kick: often(&[0, 6, 8, 16, 20, 22], &[(30, 40)]),
        line: 0,
    },
    Family {
        weight: 16.7,
        kick: often(&[0, 8, 16, 22], &[(30, 40)]),
        line: 0,
    },
];

/// Les lignes de basse de la version validée.
pub const LINES: &[Line] = &[ON_KICKS];

/// Le claquement sur 2 et 4.
pub const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston trouée, ou en croches.
pub const HATS: &[Manner] = &[
    manner(16.7, sure(&[0, 3, 6, 26, 29, 31]), 0.0),
    manner(16.7, sure(&[0, 3, 4, 6, 10, 24, 26, 27, 28, 29, 30]), 0.0),
    manner(16.7, sure(&[0, 3, 7, 8, 9, 10, 16, 19, 22, 26]), 0.0),
    manner(16.7, sure(&[0, 1, 3, 10, 16, 17, 19, 26, 29]), 0.0),
    manner(33.3, eighths(0), 0.0),
];

/// Les petites percussions, chacune rare.
pub const COLOURS: &[Colour] = &[
    groove(
        OpenHat,
        20,
        &[
            (10.0, often(&[], &[(0, 80), (6, 80), (24, 80)])),
            (10.0, often(&[], &[(0, 80), (10, 80), (16, 80)])),
        ],
    ),
    groove(
        Perc,
        48,
        &[
            (12.5, often(&[], &[(6, 90)])),
            (12.5, often(&[], &[(10, 90)])),
            (
                11.7,
                often(&[], &[(9, 80), (10, 80), (15, 80), (22, 80), (28, 80), (31, 80)]),
            ),
            (11.7, often(&[], &[(6, 80), (7, 80), (10, 80), (26, 80), (29, 80)])),
        ],
    ),
    groove(
        Rim,
        32,
        &[
            (11.7, often(&[], &[(22, 90), (23, 90), (26, 90)])),
            (11.7, often(&[], &[(7, 90), (26, 90)])),
            (8.3, often(&[], &[(27, 80)])),
        ],
    ),
    groove(
        Shaker,
        35,
        &[
            (12.5, often(&[], &[(18, 80), (19, 80)])),
            (12.5, often(&[], &[(18, 80), (19, 80), (26, 80), (27, 80)])),
            (10.0, bars(&[], &[(6, 80), (14, 80)])),
        ],
    ),
    groove(
        Tom,
        20,
        &[
            (10.0, often(&[], &[(29, 80)])),
            (10.0, often(&[], &[(26, 80), (27, 80), (30, 80)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
pub const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (85, 105)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Rim, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(55, 78), (55, 78), (55, 78)]),
    forces(Tom, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
pub const DENSITY: &[Band] = &[
    band(Kick, 1.25, 4.25),
    band(Clap, 1.5, 2.75),
    band(Hat, 2.5, 8.75),
    band(OpenHat, 0.0, 2.25),
    band(Perc, 0.0, 3.75),
    band(Rim, 0.0, 2.25),
    band(Shaker, 0.0, 2.5),
    band(Tom, 0.0, 2.25),
    band(Bass808, 1.25, 4.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
pub const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[10, 14]), 50.0),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 50.0),
];

/// Une section qui revient perd un coup hors des temps.
pub const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Tom), 1.0),
    (Touch::Less(Bass808), 1.0),
];
