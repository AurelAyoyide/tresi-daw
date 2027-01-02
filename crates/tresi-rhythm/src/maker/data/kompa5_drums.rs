//! Les grilles de `kompa-5`, prises dans la version 4, validée à l'écoute (`docs/rythmes/ZOUK.md`).

use crate::maker::data::{band, bars, cross, forces, groove, manner, often, own_line, sure};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{Band, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{Bass, Conga, Cowbell, Hat, Kick, OpenHat, Rim, Shaker, Tom};

/// Le kick sur chaque temps.
pub const KICKS: &[Family] = &cross::<3>(
    &[(100.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 25)]))],
    &[50.0, 30.0, 20.0],
);

/// Les lignes de basse.
pub const LINES: &[Line] = &[
    own_line(often(&[0, 6, 10, 14, 16, 22, 26, 30], &[(29, 60)])),
    own_line(often(&[0, 6, 14, 16, 22, 30], &[(26, 60)])),
    own_line(often(&[0, 14, 16], &[(24, 60), (30, 60)])),
];

/// Le rim en 3 + 3 + 2.
pub const WAYS: &[(f64, &[u8])] = &[
    (65.0, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30]),
    (35.0, &[0, 6, 11, 14, 19, 22, 27, 30]),
];

/// Le « kale », appuyé et doux.
pub const HATS: &[Manner] = &[
    manner(45.0, bars(&[0, 2, 3, 5, 6, 8, 10, 11, 13, 14], &[]), 0.0),
    manner(
        20.0,
        often(
            &[0, 2, 3, 5, 6, 8, 10, 11, 13, 14, 16, 19, 22, 24, 27, 30],
            &[(18, 65), (21, 65), (26, 65), (29, 65)],
        ),
        0.0,
    ),
    manner(
        20.0,
        often(&[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30], &[(26, 60), (29, 60)]),
        0.0,
    ),
    manner(
        15.0,
        often(
            &[0, 2, 3, 6, 8, 10, 11, 14, 16, 19, 22, 24, 27, 30],
            &[(18, 60), (21, 60), (31, 60)],
        ),
        0.0,
    ),
];

/// Le tom grave sur 6 et 14, le « kale » ouvert, la cloche, les congas et le shaker, très doux.
pub const COLOURS: &[Colour] = &[
    groove(
        Tom,
        100,
        &[
            (55.0, often(&[6, 14, 22, 30], &[(29, 35), (31, 35)])),
            (25.0, often(&[14, 22, 30], &[(6, 60), (23, 50)])),
            (20.0, sure(&[6, 14, 22, 29, 30, 31])),
        ],
    ),
    groove(
        OpenHat,
        80,
        &[(60.0, often(&[], &[(14, 90)])), (20.0, bars(&[], &[(6, 80), (14, 80)]))],
    ),
    groove(
        Cowbell,
        80,
        &[
            (40.0, bars(&[0, 3, 4, 8, 10, 12], &[])),
            (20.0, often(&[0, 3, 8, 11, 16, 19, 24, 27], &[(30, 60)])),
            (20.0, sure(&[0, 3, 10, 16, 19, 26, 28])),
        ],
    ),
    groove(
        Conga,
        100,
        &[
            (35.0, sure(&[0, 1, 15, 16, 17, 25, 26, 27, 28, 29, 30, 31])),
            (
                25.0,
                often(
                    &[6, 12, 14, 22, 28, 30],
                    &[(11, 50), (13, 50), (25, 65), (26, 65), (27, 65), (29, 65), (31, 65)],
                ),
            ),
            (
                20.0,
                often(&[4, 6, 14, 20, 22, 30], &[(1, 55), (2, 55), (23, 70), (25, 70)]),
            ),
            (20.0, often(&[4, 8, 20, 24, 27], &[(14, 50), (30, 60), (31, 60)])),
        ],
    ),
    groove(
        Shaker,
        80,
        &[
            (35.0, [100; 32]),
            (
                25.0,
                sure(&[
                    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
                    27, 28, 30,
                ]),
            ),
            (
                20.0,
                sure(&[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 27, 28, 30, 31]),
            ),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
pub const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Rim, [(85, 105), (105, 122), (105, 122)]),
    forces(Tom, [(85, 105), (105, 122), (105, 122)]),
    forces(Hat, [(85, 105), (85, 105), (85, 105)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Cowbell, [(85, 105), (85, 105), (85, 105)]),
    forces(Conga, [(85, 105), (85, 105), (85, 105)]),
    forces(Shaker, [(34, 46), (34, 46), (20, 33)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
pub const DENSITY: &[Band] = &[
    band(Kick, 3.5, 5.25),
    band(Rim, 3.25, 7.25),
    band(Tom, 1.25, 4.25),
    band(Hat, 5.25, 10.75),
    band(OpenHat, 0.0, 2.75),
    band(Cowbell, 0.0, 7.0),
    band(Conga, 2.25, 7.0),
    band(Shaker, 0.0, 16.75),
    band(Bass, 1.25, 5.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
pub const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Tom, &[0, 120, 240, 360]), 20.0),
    (Ending::Fill(Tom, &[240, 360]), 20.0),
    (Ending::Fill(Conga, &[0, 120, 240, 360]), 20.0),
    (Ending::Fill(Conga, &[240, 360]), 20.0),
    (Ending::Fill(Rim, &[0, 120, 240, 360]), 10.0),
    (Ending::Fill(Rim, &[240, 360]), 10.0),
    (Ending::Kick(&[12]), 6.7),
    (Ending::LowRun(&[10, 14]), 6.7),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 6.7),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
pub const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Tom), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
