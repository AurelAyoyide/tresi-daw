//! Le funk carioca (tamborzão) au moteur unique : les ingrédients de la version 3, lus dans cinq modèles.

use crate::maker::data::{ON_KICKS, band, bars, forces, groove, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Kick, Perc, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("quatre bases et une instrumentale, mesurées (docs/rythmes/FUNK-BRESILIEN.md)");
const HEARD: Proof = Proof::Heard("funkcarioca 3 validée (docs/rythmes/FUNK-BRESILIEN.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "funkcarioca",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Tom, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Tom, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(125, 130, 136), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 10),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 6,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (5, 12.5), (7, 12.5)],
            glide: (0.1, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: WAYS,
            over_kick: true,
            calls_on: None,
            calls: &[],
            relay: None,
        },
        READ,
    ),
    hats: known(&[], READ),
    rolls: known(
        Rolls {
            kinds: &[],
            starts: &[],
            most: 0,
        },
        READ,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::SPARE_FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 82,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le grave de chaque base, qui est aussi la 808.
const KICKS: &[Family] = &[
    Family {
        weight: 20.0,
        kick: often(&[0, 10, 16, 26], &[(12, 45), (28, 30)]),
        line: 0,
    },
    Family {
        weight: 20.0,
        kick: often(&[0, 16], &[(19, 40), (22, 40)]),
        line: 0,
    },
    Family {
        weight: 20.0,
        kick: bars(&[0], &[(4, 70), (6, 45), (8, 45), (10, 70)]),
        line: 0,
    },
    Family {
        weight: 20.0,
        kick: bars(&[0], &[(4, 55), (6, 55), (10, 55)]),
        line: 0,
    },
    Family {
        weight: 20.0,
        kick: bars(&[0], &[(2, 40), (4, 50), (10, 50)]),
        line: 0,
    },
];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Les frappes : 3, 6, 12, et souvent 10.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[3, 6, 12, 19, 22, 28])];

/// Les frappes douces du tamborzão plein, au tom, et la perc, rare.
const COLOURS: &[Colour] = &[
    groove(
        Tom,
        70,
        &[
            (10.0, often(&[], &[(8, 30), (30, 30)])),
            (20.0, bars(&[8, 10], &[(4, 60), (14, 60)])),
            (40.0, bars(&[4, 8, 10], &[(14, 55)])),
        ],
    ),
    groove(
        Perc,
        34,
        &[
            (10.0, often(&[], &[(31, 40)])),
            (8.0, often(&[], &[(30, 40)])),
            (16.0, often(&[], &[(31, 35)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (105, 122), (105, 122)]),
    forces(Tom, [(55, 78), (55, 78), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 5.5),
    band(Clap, 2.5, 3.75),
    band(Tom, 0.0, 4.75),
    band(Perc, 0.0, 1.25),
    band(Bass808, 0.75, 5.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[10]), 100.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Tom), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Bass808), 1.0),
];
