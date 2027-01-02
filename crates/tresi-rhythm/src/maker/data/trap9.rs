//! La trap, pilote du moteur unique. Le numéro 8 reste un code refusé (`fixtures/golden-rhythm.jsonl`) : on passe à 9.
//! Les chiffres viennent de `docs/mesures/FORMES-ET-LIENS.md` ; les choix validés à l'oreille, de la trap 7.

use crate::maker::data::{eighths, steps};
use crate::maker::form::{Echo, Ending, Form, Touch, form};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Link, Low, Manner, Pitch, Proof, Rolls, Rule, Sheet, Skeleton,
    Sound, known,
};
use crate::note::{Rhythm, TrackKey};
use crate::style::TempoRange;
use crate::tracks::SEVEN_TRACKS;
use TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};

const fn measured(songs: u32) -> Proof {
    Proof::Measured {
        source: "docs/mesures/FORMES-ET-LIENS.md",
        songs,
    }
}
const TRAP7: Proof = Proof::Heard("trap 7 validée (docs/rythmes/TRAP.md)");

const fn sound(key: TrackKey) -> Sound {
    Sound {
        key,
        proof: measured(32),
    }
}

const fn band(key: TrackKey, least: f64, most: f64) -> Band {
    Band {
        key,
        hits: (least, most),
    }
}

const fn forces(key: TrackKey, levels: [(i32, i32); 3]) -> Forces {
    Forces { key, levels }
}

/// Le kick de 17 morceaux. Le premier temps est toujours joué (93 % dans les morceaux), le clap jamais couvert.
const KICKS: &[Family] = &[Family {
    weight: 1.0,
    kick: steps(&[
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
    ]),
}];

const GAPS: &[(u8, f64)] = &[
    (2, 0.75),
    (4, 1.09),
    (6, 1.2),
    (10, 0.64),
    (12, 0.82),
    (14, 1.14),
    (18, 0.57),
];

const LOW: Low = Low {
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
    longest: 16,
};

const PITCH: Pitch = Pitch {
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
};

const BACKBEAT: Backbeat = Backbeat {
    key: Clap,
    step: 8,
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

const HATS: &[Manner] = &[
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

const ROLLS: Rolls = Rolls {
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

const COLOURS: &[Colour] = &[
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

const LINKS: &[Link] = &[
    Link {
        of: Kick,
        with: Bass808,
        share: (0.5, 1.0),
    },
    Link {
        of: Perc,
        with: Bass808,
        share: (0.0, 0.5),
    },
];

const FORCES: &[Forces] = &[
    forces(Kick, [(112, 124), (104, 118), (100, 114)]),
    forces(Clap, [(104, 116), (104, 116), (104, 116)]),
    forces(Snare, [(78, 94), (78, 94), (78, 94)]),
    forces(Hat, [(96, 108), (86, 98), (72, 88)]),
    forces(OpenHat, [(84, 98), (84, 98), (84, 98)]),
    forces(Perc, [(80, 98), (80, 98), (80, 98)]),
    forces(Bass808, [(106, 118), (98, 112), (98, 112)]),
];

const DENSITY: &[Band] = &[
    band(Kick, 1.0, 3.25),
    band(Clap, 0.9, 1.0),
    band(Snare, 0.0, 2.0),
    band(Hat, 3.0, 13.0),
    band(OpenHat, 0.0, 0.5),
    band(Perc, 0.0, 0.5),
    band(Bass808, 1.0, 4.5),
];

const S: Echo = Echo::Same;
const T: Echo = Echo::Touched;
const E: Echo = Echo::Ending;
/// Les formes des morceaux, avec une vraie fin. La reprise exacte `A B A B` est la plus fréquente d'un des deux kits,
/// mais l'utilisateur refuse les mesures rejouées note pour note : elle n'est pas permise.
const FORMS: &[(Form, f64)] = &[
    (form("A B A B′", [(0, S), (1, S), (0, S), (1, E)]), 5.0),
    (form("A B A′ B′", [(0, S), (1, S), (0, T), (1, E)]), 2.0),
    (form("A B A C", [(0, S), (1, S), (0, S), (2, E)]), 2.0),
    (form("A B C B′", [(0, S), (1, S), (2, S), (1, E)]), 1.0),
];

const ANSWER: Answer = Answer {
    kick: 75,
    low: 30,
    calls: 37,
    hats: 40,
    motif: 0,
    keeps_first_bar: 55,
};

const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Low, 4.0),
    (Touch::Less(Bass808), 1.5),
    (Touch::Call, 1.0),
    (Touch::Less(Hat), 0.6),
];

const ENDINGS: &[(Ending, f64)] = &[
    (Ending::LowRun(&[10, 14]), 3.0),
    (Ending::LowRun(&[14]), 2.0),
    (Ending::Kick(&[10, 14]), 2.0),
    (Ending::Fill(Snare, &[0, 120, 240]), 2.0),
    (Ending::Fill(Snare, &[240, 300, 360, 420]), 1.0),
    (Ending::Mute(&[Hat], 12), 1.0),
];

/// Vrai si aucune ouverte ne tombe sur le clap.
fn open_off_the_clap(r: &Rhythm) -> bool {
    let claps = r.track(Clap).unwrap_or_default();
    let opens = r.track(OpenHat).unwrap_or_default();
    opens.iter().all(|o| claps.iter().all(|c| c.start_tick != o.start_tick))
}

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "trap",
    version: 9,
    tracks: SEVEN_TRACKS,
    sounds: &[
        sound(Kick),
        sound(Clap),
        sound(Snare),
        sound(Hat),
        sound(OpenHat),
        sound(Perc),
        sound(Bass808),
    ],
    tempo: known(
        TempoRange {
            min: 130,
            max: 160,
            default: 140,
        },
        TRAP7,
    ),
    swing: known(50, TRAP7),
    density: known(DENSITY, measured(17)),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: GAPS,
            count: (3, 5),
        },
        measured(17),
    ),
    low: known(LOW, measured(17)),
    pitch: known(PITCH, TRAP7),
    backbeat: known(BACKBEAT, measured(32)),
    hats: known(HATS, measured(32)),
    rolls: known(ROLLS, measured(32)),
    colours: known(COLOURS, TRAP7),
    links: known(LINKS, measured(17)),
    forces: known(FORCES, TRAP7),
    forms: known(FORMS, measured(68)),
    answer: known(ANSWER, measured(32)),
    touches: known(TOUCHES, measured(32)),
    endings: known(ENDINGS, measured(32)),
    energy: known(
        (0.7, 1.3),
        Proof::Unverified("aucun kit ne donne l'énergie d'un morceau : le facteur vient des anciens moteurs"),
    ),
    variety: known(
        0.99,
        Proof::Unverified("objectif de qualité choisi, pas une valeur mesurée"),
    ),
    rules: known(
        &[Rule {
            name: "l'ouverte ne tombe jamais sur le clap",
            holds: open_off_the_clap,
        }],
        TRAP7,
    ),
};
