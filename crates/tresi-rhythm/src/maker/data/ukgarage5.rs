//! Le UK garage (2-step) au moteur unique : les ingrédients de la version 4, lus dans un tuto et mesurés sur sept morceaux.

use crate::maker::data::{
    ON_KICKS, SILENT, band, bars, cross, forces, groove, held, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Push, Rolls, Sheet, Skeleton,
    known,
};
use crate::note::TrackKey::{Bass, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto et un guide lus, sept morceaux mesurés (docs/rythmes/ROYAUME-UNI.md)");
const HEARD: Proof = Proof::Heard("ukgarage 4 validée (docs/rythmes/ROYAUME-UNI.md)");
const GUIDE: Proof = Proof::Read("un guide et le contenu d'un kit de garage (docs/rythmes/ROYAUME-UNI.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "ukgarage",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, OpenHat, Rim, Shaker, Conga, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Rim, READ),
        sound(Shaker, GUIDE),
        sound(Conga, GUIDE),
        sound(Bass, HEARD),
    ],
    tempo: known(bpm(130, 132, 138), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(
        &[
            Push {
                key: Kick,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Clap,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Hat,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Rim,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Shaker,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Conga,
                ticks: &[0, 30, 0, 30],
            },
        ],
        READ,
    ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 7),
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
            degrees: &[(0, 66.7), (3, 8.3), (7, 8.3), (10, 8.3), (-2, 8.3)],
            glide: (0.1, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: WAYS,
            over_kick: false,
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
            kick: 60,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Hat, OpenHat, Rim, Shaker],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick qui saute le 2 et le 4 : 0, 3, 10.
const KICKS: &[Family] = &cross::<12>(
    &[
        (40.0, often(&[0, 10, 16, 26], &[(30, 20)])),
        (25.0, often(&[0, 3, 10, 16, 19, 26], &[(30, 20)])),
        (20.0, often(&[0, 10, 16, 23, 26], &[(30, 20)])),
        (15.0, often(&[0, 10, 16, 25], &[(30, 20)])),
    ],
    &[45.0, 30.0, 25.0],
);

/// Les lignes de basse, estimées.
const LINES: &[Line] = &[
    held(2, own_line(often(&[0, 3, 10, 16, 23, 26], &[(29, 60)]))),
    held(2, own_line(often(&[2, 6, 11, 14, 18, 22, 27], &[(31, 50)]))),
    ON_KICKS,
];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(75.0, &[4, 12, 20, 28]), (25.0, &[4, 12, 20, 27])];

/// La charleston fermée.
const HATS: &[Manner] = &[
    manner(40.0, bars(&[0, 1, 4, 5, 8, 9, 12, 13], &[]), 0.0),
    manner(25.0, bars(&[0, 4, 8, 12, 15], &[]), 0.0),
    manner(20.0, SILENT, 0.0),
    manner(15.0, bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(15, 50)]), 0.0),
];

/// L'ouverte entre les temps, le rim, le shaker et les congas.
const COLOURS: &[Colour] = &[
    groove(OpenHat, 85, &[(85.0, bars(&[2, 6, 10, 14], &[]))]),
    groove(
        Rim,
        60,
        &[
            (30.0, bars(&[], &[(7, 90), (9, 90)])),
            (30.0, bars(&[], &[(3, 90), (9, 90)])),
        ],
    ),
    groove(Shaker, 40, &[(40.0, [100; 32])]),
    groove(
        Conga,
        45,
        &[(25.0, often(&[30], &[(29, 60)])), (20.0, sure(&[7, 23, 30]))],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (85, 105), (105, 122)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Rim, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Conga, [(35, 55), (55, 78), (55, 78)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.5, 4.25),
    band(Clap, 1.5, 3.25),
    band(Hat, 0.0, 9.5),
    band(OpenHat, 0.0, 5.0),
    band(Rim, 0.0, 3.0),
    band(Shaker, 0.0, 16.75),
    band(Conga, 0.0, 2.5),
    band(Bass, 1.5, 4.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 12.5),
    (Ending::Fill(Clap, &[240, 360]), 12.5),
    (Ending::Kick(&[9, 10, 14]), 25.0),
    (Ending::LowRun(&[10, 14]), 25.0),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 25.0),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
