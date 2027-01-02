//! Le « 2000s swag » (prodbycircus, Lil Tecca) au moteur unique : les ingrédients de la version 6, lus dans six tutos.

use crate::maker::data::{
    ON_KICKS, SILENT, band, bars, cross, eighths, forces, groove, manner, often, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("six tutos lus (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("swag 6 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "swag",
    version: 7,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, OpenHat, Shaker, Perc, Cowbell, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Shaker, READ),
        sound(Perc, READ),
        sound(Cowbell, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(68, 104, 112), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(54, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 8),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 4,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (8, 10.0)],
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
            moving: &[Hat, OpenHat, Shaker, Perc],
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
    version: 8,
    pitch: known(
        Pitch {
            glide: (0.15, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Les grosses caisses des six tutos.
const KICKS: &[Family] = &cross::<6>(
    &[
        (20.0, sure(&[0, 10, 16, 23, 26])),
        (16.0, often(&[0, 10, 16, 26], &[(30, 60)])),
        (16.0, sure(&[0, 11, 16, 23, 27])),
        (16.0, sure(&[0, 10, 16, 18, 25])),
        (16.0, often(&[0, 7, 16, 23], &[(30, 50)])),
        (16.0, sure(&[0, 5, 8, 13, 16, 21, 24, 31])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston : deux temps, croches, ou rien.
const HATS: &[Manner] = &[
    manner(20.0, SILENT, 0.0),
    manner(12.0, bars(&[2, 10], &[]), 0.0),
    manner(20.0, bars(&[6, 10, 14], &[]), 0.0),
    manner(32.0, eighths(0), 0.0),
    manner(16.0, bars(&[2, 6, 10, 14], &[]), 0.0),
];

/// L'ouverte, le shaker qui rebondit, la perc après le clap, et la cloche, rare.
const COLOURS: &[Colour] = &[
    groove(
        OpenHat,
        58,
        &[
            (20.0, bars(&[2], &[])),
            (20.0, often(&[], &[(2, 90), (18, 90), (30, 70)])),
            (18.0, often(&[], &[(30, 60)])),
        ],
    ),
    groove(
        Shaker,
        50,
        &[
            (25.0, sure(&[0, 3, 6, 7, 10, 14, 15, 18, 22, 24, 25, 27, 30, 31])),
            (10.0, bars(&[0, 4, 8, 12], &[])),
            (15.0, eighths(0)),
        ],
    ),
    groove(
        Perc,
        60,
        &[
            (22.0, often(&[5, 13, 21, 29], &[(2, 55), (3, 55), (28, 45), (30, 45)])),
            (14.0, bars(&[7], &[])),
            (8.0, sure(&[0, 11, 16, 23, 27])),
            (8.0, sure(&[22])),
            (8.0, often(&[], &[(3, 80), (11, 80), (27, 80)])),
        ],
    ),
    groove(Cowbell, 25, &[(25.0, sure(&[14]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (35, 78)]),
    forces(OpenHat, [(35, 55), (35, 55), (35, 55)]),
    forces(Shaker, [(55, 78), (55, 78), (35, 55)]),
    forces(Perc, [(35, 55), (35, 55), (35, 55)]),
    forces(Cowbell, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.5, 4.75),
    band(Clap, 1.5, 2.75),
    band(Hat, 0.0, 8.75),
    band(OpenHat, 0.0, 2.5),
    band(Shaker, 0.0, 8.75),
    band(Perc, 0.25, 4.25),
    band(Cowbell, 0.0, 1.5),
    band(Bass808, 1.5, 4.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Perc, &[0, 120, 240, 360]), 30.0),
    (Ending::Fill(Perc, &[240, 360]), 30.0),
    (Ending::Kick(&[9, 10, 11, 14, 15]), 20.0),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 20.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Cowbell), 1.0),
];
