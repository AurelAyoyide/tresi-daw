//! La tech house au moteur unique : les ingrédients de la version 4, lus dans un tuto et mesurés sur quatre morceaux.

use crate::maker::data::{
    SILENT, band, bars, cross, forces, groove, held, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto lu et quatre morceaux mesurés (docs/rythmes/HOUSE.md)");
const HEARD: Proof = Proof::Heard("techhouse 4 validée (docs/rythmes/HOUSE.md)");
const GUIDE: Proof = Proof::Read("des guides de house (docs/rythmes/HOUSE.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "techhouse",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, OpenHat, Rim, Shaker, Conga, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Rim, READ),
        sound(Shaker, GUIDE),
        sound(Conga, GUIDE),
        sound(Bass, HEARD),
    ],
    tempo: known(bpm(122, 125, 130), READ),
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
            longest: 2,
        },
        Proof::Unverified("les notes de la basse ne sont pas lues"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 80.0), (7, 10.0), (10, 10.0)],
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
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Hat, OpenHat, Rim, Shaker, Conga],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick sur chaque temps.
const KICKS: &[Family] = &cross::<6>(
    &[
        (90.0, bars(&[0, 4, 8, 12], &[])),
        (10.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(31, 30)])),
    ],
    &[35.0, 35.0, 30.0],
);

/// Les lignes de basse, courtes, qui roulent.
const LINES: &[Line] = &[
    held(
        1,
        own_line(often(
            &[],
            &[
                (2, 90),
                (3, 90),
                (6, 90),
                (10, 90),
                (11, 90),
                (14, 90),
                (18, 90),
                (19, 90),
                (22, 90),
                (26, 90),
                (27, 60),
                (30, 90),
            ],
        )),
    ),
    own_line(often(&[2, 6, 10, 14, 18, 22, 26, 30], &[(19, 60)])),
    held(1, own_line(often(&[3, 6, 7, 11, 14, 19, 22, 27, 30], &[(31, 50)]))),
];

/// Le clap sur 2 et 4, et sa levée.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston en doubles croches.
const HATS: &[Manner] = &[
    manner(
        40.0,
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
    manner(30.0, bars(&[3, 11], &[]), 0.0),
    manner(30.0, SILENT, 0.0),
];

/// La caisse claire, l'ouverte entre les temps, le rim, le shaker et les congas.
const COLOURS: &[Colour] = &[
    groove(Snare, 25, &[(25.0, often(&[], &[(30, 45), (31, 45)]))]),
    groove(OpenHat, 100, &[(100.0, bars(&[2, 6, 10, 14], &[]))]),
    groove(
        Rim,
        75,
        &[
            (30.0, bars(&[3, 10], &[])),
            (25.0, sure(&[3, 6, 11, 19, 27, 30])),
            (20.0, bars(&[], &[(7, 80), (15, 80)])),
        ],
    ),
    groove(Shaker, 50, &[(50.0, [100; 32])]),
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
    forces(Snare, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(35, 55), (35, 78), (85, 105)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Rim, [(85, 105), (105, 122), (105, 122)]),
    forces(Shaker, [(35, 55), (55, 78), (35, 55)]),
    forces(Conga, [(35, 55), (55, 78), (55, 78)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.25, 5.25),
    band(Clap, 1.5, 3.25),
    band(Snare, 0.0, 1.75),
    band(Hat, 0.0, 10.5),
    band(OpenHat, 3.0, 5.0),
    band(Rim, 0.0, 4.0),
    band(Shaker, 0.0, 16.75),
    band(Conga, 0.0, 5.0),
    band(Bass, 1.75, 6.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 12.5),
    (Ending::Fill(Clap, &[240, 360]), 12.5),
    (Ending::Kick(&[15]), 25.0),
    (Ending::LowRun(&[10, 14]), 25.0),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 25.0),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
