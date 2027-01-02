//! Le dancehall de la génération `McGregor` au moteur unique : les ingrédients de la version 3, lus dans un projet.

use crate::maker::data::{ON_KICKS, band, bars, cross, forces, groove, manner, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un seul projet lu, celui de `TrackStar` (docs/rythmes/DANCEHALL.md)");
const HEARD: Proof = Proof::Heard("dancehallmcgregor 3 validée (docs/rythmes/DANCEHALL.md)");
const GUIDE: Proof = Proof::Read("une banque de sons de 2007, aucun projet de `McGregor` (docs/rythmes/DANCEHALL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "dancehallmcgregor",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Perc, GUIDE),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(90, 100, 110), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(52, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (6, 7),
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
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (10, 10.0)],
            glide: (0.0, 0.0),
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
            moving: &[Hat],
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
            glide: (0.1, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Le kick 0, 3, 10.
const KICKS: &[Family] = &cross::<4>(
    &[
        (40.0, often(&[0, 3, 10, 16, 19, 26], &[(30, 30)])),
        (25.0, often(&[0, 3, 10, 16, 19, 26], &[(24, 75)])),
        (20.0, often(&[0, 3, 10, 16, 19, 26], &[(30, 75)])),
        (15.0, often(&[0, 3, 10, 16, 19, 26], &[(6, 75)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire : 6, 12, puis 6, 14.
const WAYS: &[(f64, &[u8])] = &[
    (64.3, &[6, 12, 22, 30]),
    (13.0, &[6, 12, 22, 27, 30]),
    (13.0, &[3, 6, 12, 22, 30]),
    (9.8, &[6, 12, 19, 22, 30]),
];

/// La charleston en doubles croches, et ses trous.
const HATS: &[Manner] = &[
    manner(40.0, [100; 32], 0.0),
    manner(
        25.0,
        sure(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 24, 25, 26, 27, 28, 29,
        ]),
        0.0,
    ),
    manner(20.0, bars(&[0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 15], &[]), 0.0),
    manner(
        15.0,
        sure(&[
            0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
        ]),
        0.0,
    ),
];

/// La percussion, une boucle sur trois.
const COLOURS: &[Colour] = &[groove(
    Perc,
    35,
    &[(20.0, sure(&[7, 23, 31])), (15.0, bars(&[15], &[]))],
)];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Snare, [(105, 122), (105, 122), (85, 105)]),
    forces(Hat, [(85, 105), (35, 55), (35, 55)]),
    forces(Perc, [(35, 55), (35, 55), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 2.5, 4.25),
    band(Snare, 1.5, 3.75),
    band(Hat, 10.0, 16.75),
    band(Perc, 0.0, 2.5),
    band(Bass808, 2.5, 4.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 25.0),
    (Ending::Fill(Snare, &[240, 360]), 25.0),
    (Ending::Kick(&[10]), 25.0),
    (Ending::Mute(&[Hat], 12), 25.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Bass808), 1.0),
];
