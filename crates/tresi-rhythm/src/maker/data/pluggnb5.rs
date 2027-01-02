//! Le pluggnb (le son de Summrs et Autumn!) au moteur unique : les ingrédients de la version 4, lus dans quatre tutos.

use crate::maker::data::{ON_KICKS, band, cross, eighths, forces, groove, manner, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Perc, Rim, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("six grilles lues dans quatre tutos (docs/rythmes/PLUGGNB.md)");
const HEARD: Proof = Proof::Heard("pluggnb 4 validée (docs/rythmes/PLUGGNB.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "pluggnb",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, Perc, Rim, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Perc, READ),
        sound(Rim, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(127, 140, 160), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 5),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 16,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 66.7), (4, 8.3), (7, 8.3), (9, 8.3), (11, 8.3)],
            glide: (0.25, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: WAYS,
            over_kick: true,
            relay: None,
            calls_on: None,
            calls: &[],
        },
        READ,
    ),
    hats: known(HATS, READ),
    rolls: known(
        Rolls {
            kinds: &[(60, 2, 4.0), (60, 4, 1.0)],
            starts: &[(8, 1.0), (10, 1.0), (12, 1.0)],
            most: 4,
        },
        HEARD,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Snare, Hat, Perc, Rim],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Les six graves lus : la 808 fait le rythme, le moteur la double d'un kick.
const KICKS: &[Family] = &cross::<6>(
    &[
        (18.0, often(&[0, 6, 20], &[(30, 40)])),
        (17.0, often(&[0, 12, 22, 26], &[(6, 70)])),
        (17.0, often(&[0, 20, 26], &[(12, 35)])),
        (16.0, often(&[0, 26], &[(12, 70), (22, 60)])),
        (16.0, often(&[0, 12, 20, 30], &[(10, 60)])),
        (16.0, often(&[0, 8, 20, 26], &[(30, 55)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur le 3 de chaque mesure.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[8, 24])];

/// La charleston trouée, en rafales de doubles, ou en croches.
const HATS: &[Manner] = &[
    manner(18.0, sure(&[0, 2, 6, 8, 12, 14, 18, 22, 24, 28, 30]), 0.3),
    manner(16.0, sure(&[0, 1, 2, 3, 4, 5, 14, 15, 16, 17, 18, 19, 29, 30, 31]), 0.3),
    manner(18.0, sure(&[0, 4, 6, 10, 12, 14, 18, 20, 22, 26, 28, 30]), 0.3),
    manner(18.0, sure(&[0, 2, 4, 6, 10, 12, 18, 20, 22, 26, 30]), 0.3),
    manner(30.0, eighths(0), 0.3),
];

/// La caisse claire en petites figures, la percussion sans nom et le rim des grilles.
const COLOURS: &[Colour] = &[
    groove(
        Snare,
        60,
        &[
            (15.0, often(&[], &[(14, 90), (15, 90), (16, 90), (18, 90)])),
            (
                15.0,
                often(&[], &[(10, 90), (16, 75), (18, 75), (26, 75), (28, 75), (30, 75)]),
            ),
            (
                15.0,
                often(&[], &[(10, 90), (12, 90), (18, 80), (22, 80), (26, 80), (28, 80)]),
            ),
            (15.0, often(&[], &[(10, 90), (12, 90), (18, 90), (22, 90)])),
        ],
    ),
    groove(
        Perc,
        25,
        &[
            (15.0, often(&[], &[(10, 90), (30, 90)])),
            (
                10.0,
                often(&[], &[(2, 80), (3, 80), (4, 80), (6, 80), (30, 80), (31, 80)]),
            ),
        ],
    ),
    groove(Rim, 25, &[(13.0, sure(&[2, 10, 30])), (12.0, sure(&[2, 10, 22]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(85, 105), (85, 105), (85, 105)]),
    forces(Perc, [(55, 78), (85, 105), (55, 78)]),
    forces(Rim, [(55, 78), (85, 105), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.5, 3.25),
    band(Clap, 0.5, 1.75),
    band(Snare, 0.0, 4.0),
    band(Hat, 4.5, 8.75),
    band(Perc, 0.0, 3.75),
    band(Rim, 0.0, 3.75),
    band(Bass808, 0.5, 3.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 25.0),
    (Ending::Fill(Snare, &[240, 360]), 25.0),
    (Ending::Kick(&[10, 14]), 25.0),
    (Ending::Mute(&[Hat], 12), 25.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Rim), 1.0),
];
