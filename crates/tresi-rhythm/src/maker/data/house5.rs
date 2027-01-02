//! La house au moteur unique : les ingrédients de la version 4, lus dans un projet et mesurés sur sept morceaux.

use crate::maker::data::{
    ON_KICKS, band, bars, cross, forces, groove, held, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Conga, Hat, Kick, OpenHat, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un projet lu et sept morceaux mesurés (docs/rythmes/HOUSE.md)");
const HEARD: Proof = Proof::Heard("house 4 validée (docs/rythmes/HOUSE.md)");
const GUIDE: Proof = Proof::Read("des guides de house (docs/rythmes/HOUSE.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "house",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, OpenHat, Shaker, Conga, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Shaker, GUIDE),
        sound(Conga, GUIDE),
        sound(Bass, HEARD),
    ],
    tempo: known(bpm(118, 121, 130), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(52, READ),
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
            longest: 4,
        },
        Proof::Unverified("les notes de la basse ne sont pas lues"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (12, 10.0)],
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
            moving: &[Snare, Hat, OpenHat, Shaker, Conga],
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
    version: 6,
    pitch: known(
        Pitch {
            glide: (0.1, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Le kick sur chaque temps.
const KICKS: &[Family] = &cross::<8>(
    &[
        (85.0, bars(&[0, 4, 8, 12], &[])),
        (15.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 40)])),
    ],
    &[45.0, 25.0, 20.0, 10.0],
);

/// Les lignes de basse, entre les kicks.
const LINES: &[Line] = &[
    held(
        2,
        own_line(often(&[2, 6, 10, 14, 18, 22, 26, 30], &[(29, 40), (31, 40)])),
    ),
    held(3, own_line(often(&[0, 3, 6, 10, 16, 19, 22, 26], &[(30, 60)]))),
    held(
        2,
        own_line(often(&[2, 6, 10, 14, 18, 22, 26, 30], &[(3, 50), (27, 50), (29, 50)])),
    ),
    ON_KICKS,
];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(94.0, &[4, 12, 20, 28]), (6.0, &[4, 12, 20, 28, 31])];

/// La charleston fermée.
const HATS: &[Manner] = &[
    manner(45.0, often(&[], &[(31, 20)]), 0.0),
    manner(
        35.0,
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
        0.0,
    ),
    manner(12.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(31, 20)]), 0.0),
    manner(8.0, often(&[2, 6, 10, 14, 18, 22, 26, 30], &[(31, 35)]), 0.0),
];

/// Les fantômes de caisse claire, l'ouverte entre les temps, le shaker et les congas.
const COLOURS: &[Colour] = &[
    groove(
        Snare,
        60,
        &[
            (30.0, often(&[], &[(15, 90), (17, 90), (31, 90)])),
            (30.0, often(&[], &[(30, 90), (31, 90)])),
        ],
    ),
    groove(OpenHat, 92, &[(92.0, bars(&[2, 6, 10, 14], &[]))]),
    groove(
        Shaker,
        50,
        &[
            (30.0, [100; 32]),
            (20.0, bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(3, 60), (11, 60)])),
        ],
    ),
    groove(
        Conga,
        50,
        &[
            (20.0, sure(&[3, 6, 11, 19, 22, 27, 30, 31])),
            (15.0, sure(&[6, 7, 14, 19, 22, 23, 30, 31])),
            (15.0, sure(&[26, 27, 30])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(35, 78), (55, 78), (35, 78)]),
    forces(Hat, [(35, 78), (85, 105), (35, 78)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Conga, [(35, 55), (55, 78), (55, 78)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.25, 5.25),
    band(Clap, 1.5, 3.5),
    band(Snare, 0.0, 2.25),
    band(Hat, 0.0, 11.0),
    band(OpenHat, 0.0, 5.0),
    band(Shaker, 0.0, 16.75),
    band(Conga, 0.0, 5.0),
    band(Bass, 3.25, 6.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 15.0),
    (Ending::Fill(Clap, &[240, 360]), 15.0),
    (Ending::Kick(&[14]), 23.3),
    (Ending::LowRun(&[10, 14]), 23.3),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 23.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
