//! Le G-funk des années 90 au moteur unique : les ingrédients de la version 3, lus dans trois tutos.

use crate::maker::data::{band, bars, cross, eighths, forces, groove, manner, often, own_line, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Cowbell, Hat, Kick, OpenHat};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois tutos lus (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("gfunk 3 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "gfunk",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, OpenHat, Cowbell, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Cowbell, READ),
        sound(Bass, READ),
    ],
    tempo: known(bpm(85, 92, 100), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(58, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (5, 7),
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
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 64.3), (3, 7.1), (5, 7.1), (7, 7.1), (10, 7.1), (12, 7.1)],
            glide: (0.0, 0.0),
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
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Hat, OpenHat],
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
            glide: (0.35, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Le kick des tutos : 0, 6, 8, et ses relances.
const KICKS: &[Family] = &cross::<4>(
    &[
        (35.0, often(&[0, 6, 8, 16, 22, 24], &[(26, 40)])),
        (25.0, sure(&[0, 8, 16, 22, 24])),
        (20.0, often(&[0, 6, 8, 16, 22], &[(26, 75)])),
        (20.0, often(&[0, 8, 16, 22, 24], &[(10, 60), (30, 35)])),
    ],
    &[100.0],
);

/// La basse de synthé, courte, avec sa propre ligne.
const LINES: &[Line] = &[own_line(often(
    &[0, 16],
    &[
        (3, 25),
        (6, 40),
        (8, 55),
        (11, 25),
        (14, 40),
        (19, 35),
        (22, 60),
        (24, 60),
        (26, 35),
        (30, 35),
    ],
))];

/// Le gros clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// Les croches, une sur deux plus douce.
const HATS: &[Manner] = &[
    manner(55.0, eighths(0), 0.0),
    manner(
        25.0,
        often(
            &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
            &[(23, 70), (31, 70)],
        ),
        0.0,
    ),
    manner(
        20.0,
        often(
            &[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30],
            &[(11, 70)],
        ),
        0.0,
    ),
];

/// L'ouverte sur 2 ou 8, et la cloche en ornement.
const COLOURS: &[Colour] = &[
    groove(
        OpenHat,
        55,
        &[(20.0, sure(&[2])), (20.0, sure(&[24])), (15.0, sure(&[2, 24]))],
    ),
    groove(
        Cowbell,
        50,
        &[
            (20.0, sure(&[30])),
            (15.0, sure(&[26, 30])),
            (15.0, bars(&[4, 12], &[])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (55, 78), (55, 78)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Cowbell, [(55, 78), (55, 78), (35, 55)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 2.0, 4.25),
    band(Clap, 1.5, 2.75),
    band(Hat, 6.0, 9.25),
    band(OpenHat, 0.0, 1.75),
    band(Cowbell, 0.0, 3.0),
    band(Bass, 0.75, 6.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[10, 14]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Hat, OpenHat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
