//! L'afro house au moteur unique : les ingrédients de la version 3, lus dans un tuto et mesurés sur sept morceaux.

use crate::maker::data::{
    SILENT, band, bars, cross, forces, groove, held, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto lu et sept morceaux mesurés (docs/rythmes/HOUSE.md)");
const HEARD: Proof = Proof::Heard("afrohouse 3 validée (docs/rythmes/HOUSE.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afrohouse",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Rim, Hat, OpenHat, Shaker, Conga, Tom, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Rim, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Shaker, READ),
        sound(Conga, READ),
        sound(Tom, READ),
        sound(Bass, HEARD),
    ],
    tempo: known(bpm(118, 120, 126), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(54, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 9),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 6,
        },
        Proof::Unverified("les notes de la basse ne sont pas lues"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (7, 10.0), (10, 10.0)],
            glide: (0.0, 0.0),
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
            kinds: &[],
            starts: &[],
            most: 0,
        },
        READ,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 0,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Rim, Hat, OpenHat, Conga, Tom],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};

/// La même, avec les glissés de basse que l'ancien moteur perdait dès qu'il y avait du swing.
pub const GLIDING: Sheet = Sheet {
    version: 5,
    pitch: known(
        Pitch {
            glide: (0.2, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Le kick sur chaque temps.
const KICKS: &[Family] = &cross::<3>(
    &[(100.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(31, 20)]))],
    &[45.0, 30.0, 25.0],
);

/// Les lignes de basse.
const LINES: &[Line] = &[
    held(3, own_line(often(&[0, 3, 6, 16, 19, 22, 26], &[(30, 50)]))),
    held(2, own_line(often(&[2, 6, 10, 14, 18, 22, 26, 30], &[(19, 60)]))),
    own_line(sure(&[0, 10, 16, 23, 26])),
];

/// Le clap sur 2 et 4, et ses coups en plus.
const WAYS: &[(f64, &[u8])] = &[
    (85.3, &[4, 12, 20, 28]),
    (8.0, &[4, 12, 20, 28, 31]),
    (6.8, &[4, 12, 20, 27, 28]),
];

/// La charleston fermée, une boucle sur deux.
const HATS: &[Manner] = &[manner(75.0, SILENT, 0.0), manner(25.0, bars(&[2, 6, 10, 14], &[]), 0.0)];

/// Le rim, l'ouverte, le shaker continu, les congas et les toms.
const COLOURS: &[Colour] = &[
    groove(
        Rim,
        60,
        &[
            (30.0, bars(&[], &[(3, 90), (11, 90)])),
            (30.0, often(&[], &[(6, 90), (9, 90), (22, 90), (25, 90), (30, 90)])),
        ],
    ),
    groove(OpenHat, 35, &[(35.0, bars(&[2, 6, 10, 14], &[]))]),
    groove(
        Shaker,
        100,
        &[
            (60.0, [100; 32]),
            (40.0, bars(&[0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15], &[])),
        ],
    ),
    groove(
        Conga,
        100,
        &[
            (30.0, sure(&[3, 6, 10, 19, 22, 27, 30])),
            (25.0, sure(&[3, 7, 11, 19, 26, 30])),
            (25.0, bars(&[6, 11], &[(14, 70)])),
            (20.0, sure(&[2, 7, 10, 18, 23, 26, 29])),
        ],
    ),
    groove(
        Tom,
        40,
        &[
            (25.0, often(&[], &[(29, 70), (31, 70)])),
            (15.0, bars(&[], &[(15, 60)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Rim, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(55, 78), (85, 105), (55, 78)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Shaker, [(35, 55), (85, 105), (35, 55)]),
    forces(Conga, [(55, 78), (85, 105), (85, 105)]),
    forces(Tom, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 5.25),
    band(Clap, 1.5, 3.5),
    band(Rim, 0.0, 3.5),
    band(Hat, 0.0, 5.0),
    band(OpenHat, 0.0, 5.0),
    band(Shaker, 11.75, 16.75),
    band(Conga, 1.75, 4.5),
    band(Tom, 0.0, 1.75),
    band(Bass, 2.0, 5.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 15.0),
    (Ending::Fill(Clap, &[240, 360]), 15.0),
    (Ending::Kick(&[10, 14]), 23.3),
    (Ending::LowRun(&[10, 14]), 23.3),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 23.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Less(Tom), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
