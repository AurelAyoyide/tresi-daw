//! Les tables de la trap 9 : kick, basse, appels, charleston, couleurs, forces, comptés ou validés
//! (`docs/mesures/FORMES-ET-LIENS.md`, `docs/rythmes/TRAP.md`).

use crate::maker::data::{band, eighths, family, forces, steps};
use crate::maker::sheet::{Backbeat, Band, Colour, Family, Forces, Line, Link, Low, Manner, Pitch, Rolls};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};

/// Le kick de 17 morceaux. Le premier temps est toujours joué (93 % dans les morceaux), le clap jamais couvert.
pub const KICKS: &[Family] = &[family(steps(&[
    (0, 100),
    (2, 3),
    (4, 3),
    (6, 32),
    (10, 3),
    (12, 71),
    (14, 21),
    (18, 28),
    (20, 60),
    (22, 9),
    (26, 44),
    (28, 6),
    (30, 12),
]))];

pub const GAPS: &[(u8, f64)] = &[
    (2, 0.75),
    (4, 1.09),
    (6, 1.2),
    (10, 0.64),
    (12, 0.82),
    (14, 1.14),
    (18, 0.57),
];

pub const LOW: Low = Low {
    lines: &[Line {
        with: steps(&[
            (0, 98),
            (2, 50),
            (4, 50),
            (6, 9),
            (10, 50),
            (12, 77),
            (14, 71),
            (18, 37),
            (20, 83),
            (22, 50),
            (26, 63),
            (28, 75),
            (30, 50),
        ]),
        alone: steps(&[
            (2, 7),
            (4, 7),
            (6, 15),
            (12, 25),
            (14, 11),
            (16, 15),
            (18, 14),
            (20, 48),
            (22, 10),
            (24, 29),
            (26, 4),
            (28, 28),
            (30, 17),
        ]),
        longest: None,
    }],
    near: false,
    longest: 16,
};

pub const PITCH: Pitch = Pitch {
    degrees: &[
        (0, 62.6),
        (1, 1.2),
        (2, 5.6),
        (3, 6.6),
        (5, 4.6),
        (6, 2.8),
        (7, 11.1),
        (8, 1.0),
        (-4, 2.6),
        (-2, 1.4),
    ],
    glide: (0.04, 0.16),
    hats: &[],
};

pub const BACKBEAT: Backbeat = Backbeat {
    key: Clap,
    ways: &[(1.0, &[8, 24])],
    over_kick: false,
    relay: None,
    calls_on: Some(Snare),
    calls: &[
        (51.0, &[]),
        (9.0, &[14]),
        (6.0, &[18]),
        (6.0, &[14, 18]),
        (5.0, &[18, 30]),
        (5.0, &[30]),
        (3.0, &[14, 18, 30]),
        (2.0, &[26]),
        (2.0, &[2]),
    ],
};

pub const HATS: &[Manner] = &[
    Manner {
        weight: (18.0, 10.0),
        steps: eighths(1),
        roll: 0.12,
    },
    Manner {
        weight: (8.0, 22.0),
        steps: eighths(4),
        roll: 0.6,
    },
    Manner {
        weight: (4.0, 2.0),
        steps: steps(&[
            (0, 100),
            (4, 100),
            (8, 100),
            (12, 100),
            (14, 30),
            (16, 100),
            (20, 100),
            (24, 100),
            (28, 100),
            (30, 30),
        ]),
        roll: 0.1,
    },
];

pub const ROLLS: Rolls = Rolls {
    kinds: &[(60, 2, 36.0), (80, 2, 19.0), (60, 4, 7.0), (80, 4, 4.0)],
    starts: &[
        (0, 10.0),
        (2, 5.0),
        (4, 16.0),
        (6, 6.0),
        (8, 8.0),
        (10, 4.0),
        (12, 25.0),
    ],
    most: 4,
};

pub const COLOURS: &[Colour] = &[
    Colour::Spot {
        key: OpenHat,
        presence: 82,
        places: &[(0, 0.25), (4, 0.35), (12, 0.45)],
        figures: &[(2.0, &[3, 7]), (1.5, &[1, 5]), (1.5, &[1, 3, 5, 7])],
        avoid: &[Clap],
    },
    Colour::Spot {
        key: Perc,
        presence: 60,
        places: &[(10, 1.0), (12, 2.0), (14, 3.0)],
        figures: &[(1.0, &[7]), (2.0, &[3, 7]), (1.5, &[1, 3, 5, 7])],
        avoid: &[Kick, Bass808, Snare, OpenHat],
    },
];

pub const LINKS: &[Link] = &[Link {
    of: Kick,
    with: Bass808,
    share: (0.5, 1.0),
}];

pub const FORCES: &[Forces] = &[
    forces(Kick, [(112, 124), (104, 118), (100, 114)]),
    forces(Clap, [(104, 116), (104, 116), (104, 116)]),
    forces(Snare, [(78, 94), (78, 94), (78, 94)]),
    forces(Hat, [(96, 108), (86, 98), (72, 88)]),
    forces(OpenHat, [(84, 98), (84, 98), (84, 98)]),
    forces(Perc, [(80, 98), (80, 98), (80, 98)]),
    forces(Bass808, [(106, 118), (98, 112), (98, 112)]),
];

pub const DENSITY: &[Band] = &[
    band(Kick, 1.0, 3.25),
    band(Clap, 0.9, 1.0),
    band(Snare, 0.0, 2.0),
    band(Hat, 3.0, 13.0),
    band(OpenHat, 0.0, 0.5),
    band(Perc, 0.0, 0.5),
    band(Bass808, 1.0, 4.5),
];
