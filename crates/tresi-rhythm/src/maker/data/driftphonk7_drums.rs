//! Les grilles de `driftphonk-7`, prises dans la version 6, validée à l'écoute (`docs/rythmes/DRIFT-PHONK.md`).

use crate::maker::data::{ON_KICKS, SILENT, band, bars, cross, forces, groove, manner, often, own_line, sure};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{Band, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Snare};

/// Le kick sur chaque temps ; les levées sont rares et en fin de mesure.
pub const KICKS: &[Family] = &cross::<12>(
    &[
        (45.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 20)])),
        (25.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 60)])),
        (15.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(26, 50)])),
        (
            15.0,
            often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(14, 30), (26, 30), (30, 30)]),
        ),
    ],
    &[55.0, 25.0, 20.0],
);

/// La 808 : sur chaque kick, pompée entre les temps, ou tenue.
pub const LINES: &[Line] = &[
    ON_KICKS,
    own_line(sure(&[0, 2, 6, 10, 14, 18, 22, 26, 30])),
    own_line(often(&[0, 8, 16, 24], &[(28, 45)])),
];

/// Le clap sur le 2 et le 4, avec une levée de temps en temps.
pub const WAYS: &[(f64, &[u8])] = &[(94.8, &[4, 12, 20, 28]), (5.3, &[4, 12, 20, 28, 30])];

/// La fermée : absente sous l'ouverte, en doubles croches douces, ou entre les temps.
pub const HATS: &[Manner] = &[
    manner(45.0, SILENT, 0.0),
    manner(
        25.0,
        bars(
            &[0, 4, 8, 12],
            &[
                (1, 45),
                (3, 45),
                (5, 45),
                (7, 45),
                (9, 45),
                (11, 45),
                (13, 45),
                (15, 45),
            ],
        ),
        0.07,
    ),
    manner(15.0, often(&[2, 6, 10, 14, 18, 22, 26, 30], &[(31, 35)]), 0.07),
    manner(15.0, sure(&[2, 6, 10, 14, 18, 22, 26]), 0.07),
];

/// La caisse claire qui double le clap, l'ouverte entre les temps, les petits sons et la cloche.
pub const COLOURS: &[Colour] = &[
    groove(Snare, 30, &[(20.0, bars(&[4], &[])), (10.0, bars(&[4, 12], &[]))]),
    groove(OpenHat, 85, &[(70.0, bars(&[2, 6, 10, 14], &[])), (15.0, sure(&[30]))]),
    groove(
        Perc,
        50,
        &[
            (25.0, bars(&[], &[(2, 90), (5, 80)])),
            (15.0, often(&[], &[(29, 70), (31, 50)])),
            (10.0, often(&[], &[(6, 80), (22, 80), (30, 60)])),
        ],
    ),
    groove(
        Cowbell,
        100,
        &[
            (
                18.0,
                often(
                    &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
                    &[(21, 35), (25, 35)],
                ),
            ),
            (
                14.0,
                often(
                    &[0, 2, 4, 6, 8, 10, 16, 18, 20, 22, 24, 26],
                    &[(12, 60), (14, 60), (17, 55), (28, 55), (30, 55)],
                ),
            ),
            (
                12.0,
                often(&[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30], &[(18, 40), (28, 40)]),
            ),
            (
                12.0,
                often(&[0, 6, 7, 10, 12, 14, 16, 22, 23, 26, 28, 30], &[(20, 45), (29, 45)]),
            ),
            (
                12.0,
                often(&[0, 3, 6, 8, 10, 12, 14, 16, 19, 22, 24, 26, 28], &[(30, 50), (31, 50)]),
            ),
            (7.0, often(&[0, 4, 7, 10, 12, 14, 16, 20, 22, 23, 26, 28], &[(30, 50)])),
            (6.0, often(&[0, 3, 6, 9, 12, 14, 16, 19, 22, 25, 28], &[(30, 50)])),
            (
                5.0,
                often(
                    &[0, 4, 8, 12, 16, 20, 24, 28],
                    &[(18, 50), (22, 50), (26, 50), (30, 50)],
                ),
            ),
            (
                4.0,
                often(
                    &[
                        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
                        26, 27, 28, 30,
                    ],
                    &[(29, 50), (31, 50)],
                ),
            ),
            (
                10.0,
                often(
                    &[0, 6, 16, 22],
                    &[
                        (3, 45),
                        (4, 45),
                        (10, 70),
                        (12, 70),
                        (14, 70),
                        (18, 45),
                        (20, 45),
                        (23, 45),
                        (24, 45),
                        (26, 70),
                        (28, 70),
                        (30, 70),
                    ],
                ),
            ),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
pub const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(85, 105), (55, 78), (55, 78)]),
    forces(Hat, [(35, 55), (85, 105), (35, 78)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Cowbell, [(105, 122), (105, 122), (105, 122)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
pub const DENSITY: &[Band] = &[
    band(Kick, 3.5, 6.25),
    band(Clap, 1.5, 3.5),
    band(Snare, 0.0, 2.75),
    band(Hat, 0.0, 9.5),
    band(OpenHat, 0.0, 5.0),
    band(Perc, 0.0, 2.75),
    band(Cowbell, 4.0, 14.75),
    band(Bass808, 1.75, 6.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
pub const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 16.5),
    (Ending::Fill(Clap, &[240, 360]), 16.5),
    (Ending::Kick(&[10]), 22.3),
    (Ending::LowRun(&[14]), 22.3),
    (Ending::Mute(&[Hat], 12), 22.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
pub const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
