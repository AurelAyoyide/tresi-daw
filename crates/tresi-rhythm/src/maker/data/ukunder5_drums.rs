//! Les grilles du rap UK underground, prises dans la version 4 (`world/data/ukunder4.rs`, `docs/rythmes/UK-UNDERGROUND.md`).

use crate::maker::data::{band, cross, eighths, forces, steps, sure};
use crate::maker::sheet::{Band, Chances, Colour, Family, Forces, Line, Manner};
use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Snare, Stomp, Triangle, Voice};

const NONE: Chances = [0; 32];

/// Sept morceaux sur onze n'ont pas de grosse caisse : la 808 tient le grave. Kick et ligne se tirent à part, avec les poids de
/// la version 4.
pub const KICKS: &[Family] = &cross::<36>(
    &[
        (55.0, NONE),
        (10.0, sure(&[0, 20])),
        (10.0, steps(&[(0, 100), (14, 70), (20, 100)])),
        (10.0, sure(&[0, 12, 18, 26])),
        (
            8.0,
            steps(&[(0, 100), (6, 100), (12, 30), (16, 50), (20, 100), (28, 50)]),
        ),
        (7.0, sure(&[0])),
    ],
    &[30.0, 30.0, 10.0, 10.0, 10.0, 10.0],
);

/// La 808 joue sa ligne, kick ou pas.
const fn line(table: Chances) -> Line {
    Line {
        with: table,
        alone: table,
    }
}

/// Les six lignes de la version 4, avec leur levée de temps en temps.
pub const LINES: &[Line] = &[
    line(steps(&[(0, 100), (16, 100), (30, 25)])),
    line(steps(&[(0, 100), (20, 100), (30, 25)])),
    line(steps(&[(0, 100), (6, 80), (12, 80), (20, 100), (30, 25)])),
    line(steps(&[(0, 100), (10, 100), (14, 100), (20, 100), (30, 25)])),
    line(steps(&[(0, 100), (14, 100), (20, 100), (30, 25)])),
    line(steps(&[(0, 100), (12, 100), (16, 100), (28, 70), (30, 25)])),
];

/// La caisse claire autour du clap : le 3+3+2 et sa réponse en tête (trois morceaux, deux tutos).
const SNARES: &[(f64, Chances)] = &[
    (
        30.0,
        steps(&[(0, 100), (6, 100), (12, 100), (18, 100), (20, 100), (26, 100), (30, 20)]),
    ),
    (
        8.0,
        steps(&[(0, 100), (6, 100), (12, 100), (18, 25), (20, 100), (24, 100), (26, 100)]),
    ),
    (8.0, steps(&[(2, 20), (8, 100), (22, 25), (28, 100)])),
    (8.0, steps(&[(14, 60), (18, 30), (22, 40)])),
    (10.0, steps(&[(0, 100), (6, 25), (12, 100), (20, 100), (26, 100)])),
    (10.0, steps(&[(2, 70), (18, 100), (26, 100), (30, 30)])),
    (
        6.0,
        steps(&[
            (2, 100),
            (3, 60),
            (6, 100),
            (10, 100),
            (13, 60),
            (16, 100),
            (18, 100),
            (22, 100),
            (26, 100),
        ]),
    ),
];

const CLUSTERS: Chances = steps(&[
    (0, 100),
    (1, 100),
    (2, 100),
    (3, 50),
    (4, 50),
    (8, 100),
    (9, 100),
    (12, 100),
    (14, 50),
    (16, 100),
    (18, 100),
    (20, 50),
    (22, 100),
    (24, 100),
    (26, 50),
    (28, 100),
    (29, 50),
]);

const fn manner(weight: f64, steps: Chances, roll: f64) -> Manner {
    Manner {
        weight: (weight, weight),
        steps,
        roll,
    }
}

/// Une croche sur deux mesures, avec une double croche de temps en temps.
const EIGHTHS: Chances = {
    let mut out = eighths(0);
    out[21] = 40;
    out
};

/// Absente une fois sur deux, sinon en croches, en doubles croches ou en grappes trouées.
pub const HATS: &[Manner] = &[
    manner(50.0, NONE, 0.0),
    manner(18.0, EIGHTHS, 0.2),
    manner(10.0, [100; 32], 0.2),
    manner(22.0, CLUSTERS, 0.2),
];

/// Un petit son qui joue tout au long d'une partie des boucles.
const fn part(key: TrackKey, presence: u8, ways: &'static [(f64, Chances)]) -> Colour {
    Colour::Groove { key, presence, ways }
}

pub const COLOURS: &[Colour] = &[
    part(Snare, 100, SNARES),
    part(
        OpenHat,
        20,
        &[
            (1.0, steps(&[(12, 100), (28, 60)])),
            (1.0, steps(&[(20, 100), (28, 30)])),
        ],
    ),
    part(
        Stomp,
        25,
        &[
            (13.0, sure(&[0, 16])),
            (12.0, steps(&[(16, 100), (24, 100), (26, 35), (29, 35)])),
        ],
    ),
    part(
        Voice,
        60,
        &[
            (20.0, sure(&[4, 12, 20, 28])),
            (25.0, steps(&[(18, 30), (28, 100)])),
            (15.0, steps(&[(20, 100), (28, 30)])),
        ],
    ),
    part(
        Triangle,
        25,
        &[
            (13.0, steps(&[(0, 100), (16, 40)])),
            (12.0, steps(&[(8, 100), (16, 100), (18, 30), (24, 100)])),
        ],
    ),
    part(Cowbell, 10, &[(1.0, sure(&[16, 22, 28]))]),
];

const LOUD: [(i32, i32); 3] = [(105, 122), (105, 122), (85, 105)];
const MID: [(i32, i32); 3] = [(85, 105), (85, 105), (55, 78)];

pub const FORCES: &[Forces] = &[
    forces(Kick, LOUD),
    forces(Clap, LOUD),
    forces(Snare, LOUD),
    forces(Hat, MID),
    forces(OpenHat, MID),
    forces(Stomp, MID),
    forces(Voice, MID),
    forces(Triangle, MID),
    forces(Cowbell, MID),
    forces(Bass808, LOUD),
];

pub const DENSITY: &[Band] = &[
    band(Kick, 0.0, 3.25),
    band(Clap, 0.9, 1.0),
    band(Snare, 0.0, 5.5),
    band(Hat, 0.0, 18.0),
    band(OpenHat, 0.0, 1.0),
    band(Stomp, 0.0, 2.0),
    band(Voice, 0.0, 2.0),
    band(Triangle, 0.0, 2.0),
    band(Cowbell, 0.0, 1.5),
    band(Bass808, 0.9, 3.25),
];
