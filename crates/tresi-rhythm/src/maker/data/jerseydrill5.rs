//! Le jersey drill (Kyle Richh, Sdot Go) au moteur unique : les ingrédients de la version 4, lus dans quatre modèles.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, OpenHat, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("quatre modèles tirés des tutos de Jay Cactus (docs/rythmes/CLUB.md)");
const HEARD: Proof = Proof::Heard("jerseydrill 4 validée (docs/rythmes/CLUB.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "jerseydrill",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, OpenHat, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, HEARD),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(124, 145, 150), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (10, 12),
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
            degrees: &[(0, 66.7), (1, 8.3), (3, 8.3), (5, 8.3), (-2, 8.3)],
            glide: (0.5, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
            ways: WAYS,
            over_kick: true,
            calls_on: None,
            calls: &[],
            relay: None,
        },
        Proof::Unverified("la caisse claire vient de la drill, le tuto ne la montre pas nettement"),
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
            kick: 0,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Perc],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick du jersey, celui de la partie drill, ou celui du tuto pour Sdot Go.
const KICKS: &[Family] = &[
    Family {
        weight: 50.0,
        kick: bars(&[0, 4, 8, 11, 14], &[]),
        line: 0,
    },
    Family {
        weight: 25.0,
        kick: bars(&[0, 3, 6, 8, 11, 14], &[]),
        line: 0,
    },
    Family {
        weight: 25.0,
        kick: often(&[0, 3, 6, 8, 12, 16, 19, 22, 24, 28], &[(30, 35)]),
        line: 0,
    },
];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire de la drill, absente d'une partie des boucles.
const WAYS: &[(f64, &[u8])] = &[
    (50.0, &[8, 24]),
    (18.8, &[26, 28]),
    (10.0, &[]),
    (7.5, &[8, 24, 30]),
    (7.5, &[8, 24, 31]),
    (6.3, &[14, 26, 28]),
];

/// La charleston serrée.
const HATS: &[Manner] = &[
    manner(25.0, SILENT, 0.0),
    manner(
        50.0,
        often(
            &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30],
            &[(2, 40), (10, 40), (21, 40), (29, 40)],
        ),
        0.45,
    ),
    manner(
        25.0,
        often(
            &[0, 1, 3, 4, 7, 8, 9, 11, 12, 15, 16, 17, 19, 20, 23, 24, 25, 27, 28, 31],
            &[(5, 45), (13, 45), (18, 45), (22, 45), (30, 45)],
        ),
        0.45,
    ),
];

/// L'ouverte et la perc.
const COLOURS: &[Colour] = &[
    groove(
        OpenHat,
        38,
        &[
            (25.0, often(&[0, 8, 16, 24], &[(28, 30)])),
            (12.5, often(&[], &[(0, 60), (24, 50)])),
        ],
    ),
    groove(
        Perc,
        55,
        &[
            (25.0, often(&[], &[(6, 35), (19, 35), (31, 35)])),
            (12.5, often(&[], &[(7, 40), (31, 40)])),
            (17.5, often(&[], &[(10, 40), (22, 35), (30, 35)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Snare, [(85, 105), (85, 105), (55, 78)]),
    forces(Hat, [(85, 105), (85, 105), (85, 105)]),
    forces(OpenHat, [(85, 105), (55, 78), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 4.5, 6.75),
    band(Snare, 0.0, 2.25),
    band(Hat, 0.0, 13.75),
    band(OpenHat, 0.0, 3.25),
    band(Perc, 0.0, 2.25),
    band(Bass808, 4.5, 6.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[11, 14]), 50.0),
    (Ending::Mute(&[Hat, OpenHat], 12), 50.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Bass808), 1.0),
];
