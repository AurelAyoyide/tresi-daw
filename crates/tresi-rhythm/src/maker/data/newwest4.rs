//! La West Coast trap (son `PayGotti`) au moteur unique : les ingrédients de la version 3, lus dans douze modèles.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, forces, groove, manner, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("onze morceaux mesurés et un tuto (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("newwest 3 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "newwest",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Perc, Rim, Hat, OpenHat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Perc, READ),
        sound(Rim, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(68, 93, 100), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 9),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 8,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 66.7), (3, 8.3), (5, 8.3), (7, 8.3), (10, 8.3)],
            glide: (0.3, 0.0),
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
    hats: known(HATS, READ),
    rolls: known(
        Rolls {
            kinds: &[(80, 2, 4.0), (80, 4, 1.0)],
            starts: &[(8, 1.0), (10, 1.0), (12, 1.0)],
            most: 4,
        },
        HEARD,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::SPARE_FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 81,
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
/// Les grosses caisses des douze modèles, chacune avec sa 808.
const KICKS: &[Family] = &[
    Family {
        weight: 8.3,
        kick: often(&[0, 6, 16, 22], &[(12, 50), (25, 50)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 18, 24], &[(27, 60)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: sure(&[0, 6, 26, 30]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 7, 16], &[(10, 60)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: bars(&[0, 10], &[]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 10, 16, 26], &[(3, 35), (6, 35)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 16], &[(3, 40), (6, 40), (28, 40)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 6, 10, 16, 22, 26], &[(12, 40), (19, 30)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 6, 10, 16, 22, 26, 30], &[(3, 30), (27, 30)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 3, 6, 16, 19, 22], &[(28, 40)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 10, 16, 26], &[(31, 40)]),
        line: 0,
    },
    Family {
        weight: 8.3,
        kick: often(&[0, 16], &[(3, 30), (6, 30), (26, 60)]),
        line: 0,
    },
];

/// La 808 : sous le kick, ou avec sa propre ligne.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston, presque toujours absente.
const HATS: &[Manner] = &[manner(97.1, SILENT, 0.0), manner(2.9, often(&[], &[(30, 70)]), 0.02)];

/// Les percussions sur 3 et 6, l'ouverte et le rim, rares.
const COLOURS: &[Colour] = &[
    groove(
        Perc,
        93,
        &[
            (8.3, sure(&[28, 29, 30])),
            (8.3, often(&[18, 22, 24, 30], &[(19, 60), (27, 60)])),
            (8.3, often(&[6, 26], &[(0, 60), (3, 60), (24, 60), (30, 60)])),
            (8.3, often(&[3, 11, 19], &[(29, 50)])),
            (8.3, often(&[0, 3, 6, 7], &[(19, 50)])),
            (5.8, bars(&[], &[(10, 60)])),
            (8.3, often(&[6, 10, 22, 26], &[(14, 50), (30, 60)])),
            (8.3, often(&[8, 24], &[(3, 50), (6, 50), (22, 50)])),
            (4.2, bars(&[], &[(8, 40)])),
            (8.3, often(&[10, 26, 30], &[(14, 50), (19, 40)])),
            (8.3, often(&[6, 8, 22], &[(3, 50), (19, 50), (30, 50)])),
            (8.3, often(&[3, 25], &[(6, 50), (26, 50)])),
        ],
    ),
    groove(
        Rim,
        12,
        &[
            (5.0, bars(&[], &[(1, 45), (8, 45)])),
            (3.3, bars(&[], &[(10, 40)])),
            (4.2, often(&[], &[(23, 50)])),
        ],
    ),
    groove(OpenHat, 6, &[(3.3, often(&[], &[(30, 50)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Perc, [(85, 105), (85, 105), (85, 105)]),
    forces(Rim, [(35, 55), (35, 55), (35, 55)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(OpenHat, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 5.25),
    band(Clap, 1.5, 2.75),
    band(Perc, 0.0, 3.75),
    band(Rim, 0.0, 2.5),
    band(Hat, 0.0, 2.25),
    band(OpenHat, 0.0, 1.25),
    band(Bass808, 0.75, 5.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[9, 10, 11, 14, 15]), 50.0),
    (Ending::Mute(&[Hat, OpenHat], 12), 50.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Bass808), 1.0),
];
