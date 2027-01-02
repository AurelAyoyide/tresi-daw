//! Les grilles de `hoodtrap-7`, prises dans la version 6, validée à l'écoute (`docs/rythmes/HOOD-TRAP.md`).

use crate::maker::data::{ALL, ON_KICKS, SILENT, band, each, forces, groove, line, manner, often, sure};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{Band, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{Bass808, Clap, Fx, Hat, Kick, OpenHat, Snare};

/// Le rebond 0, 6, 12 puis sa réponse : la grosse caisse, parfois allégée, avec sa 808.
pub const KICKS: &[Family] = &each::<12>(&[
    (20.0, often(&[0], &[(14, 35), (20, 85), (26, 80), (30, 20)])),
    (13.9, often(&[0, 6, 12, 20, 26], &[(2, 10), (22, 5)])),
    (
        13.7,
        [
            100, 0, 5, 0, 0, 0, 60, 0, 0, 0, 0, 0, 60, 0, 15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 30, 0,
        ],
    ),
    (10.7, often(&[0, 18, 20], &[(14, 30), (26, 80), (30, 20)])),
    (9.3, often(&[0, 6, 12, 18, 20, 26], &[(2, 15)])),
    (
        8.7,
        [
            100, 0, 10, 0, 0, 0, 85, 0, 0, 0, 0, 0, 85, 0, 5, 0, 0, 0, 0, 0, 100, 0, 30, 0, 0, 0, 0, 0, 30, 0, 0, 0,
        ],
    ),
    (6.5, often(&[0, 6, 12, 26, 30], &[(2, 15), (20, 75), (28, 10)])),
    (
        3.7,
        [
            100, 0, 10, 0, 0, 0, 65, 0, 0, 0, 0, 0, 65, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 0, 70, 0, 0, 0, 0, 0,
        ],
    ),
    (3.5, often(&[0, 6, 12, 18, 20], &[(2, 15)])),
    (
        3.4,
        [
            100, 0, 10, 0, 0, 0, 65, 0, 0, 0, 0, 0, 65, 0, 15, 0, 0, 0, 100, 0, 100, 0, 0, 0, 100, 0, 0, 0, 75, 0, 0, 0,
        ],
    ),
    (3.3, often(&[0, 6, 12, 26], &[(2, 15), (28, 10)])),
    (3.2, often(&[0, 6, 12, 18, 20, 26, 30], &[(2, 15)])),
]);

/// La 808 de chaque grosse caisse, qui joue le rebond entier.
pub const LINES: &[Line] = &[
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100,
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[6, 12], &[(2, 15)]),
    ),
    line(ALL, often(&[], &[(2, 5)])),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100,
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        ],
        sure(&[6, 12]),
    ),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100,
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[6, 12], &[(2, 15)]),
    ),
    ON_KICKS,
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100,
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[6, 12], &[(2, 5)]),
    ),
    line(ALL, often(&[], &[(28, 5)])),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100,
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[6, 12], &[(2, 5)]),
    ),
    ON_KICKS,
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100,
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[6, 12], &[(2, 5)]),
    ),
    line(ALL, often(&[], &[(28, 5)])),
    ON_KICKS,
];

/// Le clap doux, sur le 3 ou absent.
pub const WAYS: &[(f64, &[u8])] = &[
    (47.7, &[8, 24]),
    (14.1, &[24]),
    (10.9, &[8, 22, 28]),
    (9.6, &[]),
    (8.9, &[8]),
    (8.9, &[8, 24, 30]),
];

/// La charleston, souvent absente.
pub const HATS: &[Manner] = &[
    manner(18.6, sure(&[4, 5]), 0.0),
    manner(
        9.5,
        [
            80, 30, 70, 35, 80, 35, 70, 40, 75, 35, 65, 35, 75, 35, 65, 40, 75, 35, 70, 35, 80, 30, 60, 35, 80, 30, 65,
            35, 85, 40, 65, 30,
        ],
        0.0,
    ),
    manner(8.2, sure(&[28, 29, 30, 31]), 0.0),
    manner(63.7, SILENT, 0.0),
];

/// La caisse claire suit la 808 ; l'ouverte et les effets sont rares.
pub const COLOURS: &[Colour] = &[
    groove(
        Snare,
        100,
        &[
            (
                42.5,
                [
                    100, 0, 10, 0, 0, 0, 100, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 0, 75, 0, 0, 0, 5, 0, 100, 0, 5, 0,
                    20, 0,
                ],
            ),
            (
                30.2,
                [
                    100, 0, 15, 0, 0, 0, 100, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 100, 0, 100, 0, 0, 0, 10, 0, 70, 0,
                    10, 0, 15, 0,
                ],
            ),
            (14.8, often(&[0, 6, 12], &[(2, 10), (24, 10), (28, 15), (30, 25)])),
            (12.5, often(&[0, 6, 12, 20], &[(2, 15), (22, 20), (28, 20)])),
        ],
    ),
    groove(
        OpenHat,
        29,
        &[(10.4, sure(&[4])), (9.5, sure(&[0, 12])), (9.3, sure(&[8]))],
    ),
    Colour::Spot {
        key: Fx,
        presence: 100,
        places: &[(0, 1.0)],
        figures: &[(1.0, &[0])],
        avoid: &[],
    },
];

/// Les vélocités de la version validée, du plus fort au plus doux.
pub const FORCES: &[Forces] = &[
    forces(Kick, [(113, 126), (88, 126), (88, 126)]),
    forces(Snare, [(98, 123), (77, 123), (77, 123)]),
    forces(Clap, [(52, 110), (50, 98), (81, 103)]),
    forces(Hat, [(72, 123), (30, 124), (74, 108)]),
    forces(OpenHat, [(91, 109), (91, 109), (91, 109)]),
    forces(Fx, [(86, 114), (86, 114), (86, 114)]),
    forces(Bass808, [(109, 119), (99, 111), (99, 111)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
pub const DENSITY: &[Band] = &[
    band(Kick, 0.25, 4.75),
    band(Snare, 1.0, 5.75),
    band(Clap, 0.25, 2.75),
    band(Hat, 0.0, 12.75),
    band(OpenHat, 0.0, 1.75),
    band(Fx, 0.0, 1.5),
    band(Bass808, 1.0, 4.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
pub const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[240, 300, 360, 420]), 45.0),
    (Ending::Kick(&[10]), 18.3),
    (Ending::LowRun(&[14]), 18.3),
    (Ending::Mute(&[Hat], 12), 18.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
pub const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Clap), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
