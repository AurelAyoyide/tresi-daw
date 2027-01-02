//! La West Coast d'aujourd'hui (Shoreline Mafia, Larry June) au moteur unique : les ingrédients de la version 3, lus dans quatre modèles.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, Rim, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux morceaux mesurés et deux tutos (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("westcoast 3 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "westcoast",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, Rim, Cowbell, Shaker, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Rim, READ),
        sound(Cowbell, READ),
        sound(Shaker, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(88, 98, 120), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(
        50,
        Proof::Unverified("deux modèles droits, un à 52 et un à 54 ; la fiche n'en garde qu'un"),
    ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 12),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 6,
        },
        Proof::Unverified("deux morceaux mesurés, où la basse se mêle au kick"),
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
    forms: known(usual::SPARE_FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 60,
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

/// La même, avec les glissés de basse que l'ancien moteur perdait dès qu'il y avait du swing.
pub const GLIDING: Sheet = Sheet {
    version: 5,
    pitch: known(
        Pitch {
            glide: (0.2, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans les quatre modèles, entendus avec deux seulement"),
    ),
    ..SHEET
};
/// Les grosses caisses des quatre modèles.
const KICKS: &[Family] = &[
    Family {
        weight: 25.0,
        kick: often(&[0, 6, 16, 22], &[(3, 20), (11, 20), (19, 20), (27, 20), (30, 80)]),
        line: 0,
    },
    Family {
        weight: 25.0,
        kick: often(&[0, 6, 16, 19, 22, 26], &[(3, 20), (11, 20), (27, 20)]),
        line: 0,
    },
    Family {
        weight: 25.0,
        kick: often(
            &[0, 6, 8, 16, 18, 25],
            &[(3, 20), (11, 20), (15, 70), (19, 20), (27, 20), (31, 70)],
        ),
        line: 0,
    },
    Family {
        weight: 25.0,
        kick: often(&[0, 6, 8, 16, 22], &[(3, 20), (11, 20), (19, 20), (24, 60), (27, 20)]),
        line: 0,
    },
];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston « 2 step », ou presque rien.
const HATS: &[Manner] = &[
    manner(
        25.0,
        often(
            &[],
            &[
                (0, 85),
                (3, 85),
                (10, 85),
                (11, 85),
                (14, 85),
                (16, 85),
                (18, 85),
                (19, 85),
                (26, 85),
                (27, 85),
                (30, 85),
            ],
        ),
        0.0,
    ),
    manner(
        25.0,
        bars(&[], &[(0, 35), (2, 75), (6, 75), (8, 35), (10, 75), (14, 75)]),
        0.0,
    ),
    manner(10.0, bars(&[], &[(0, 30), (8, 30)]), 0.0),
    manner(17.5, SILENT, 0.0),
    manner(22.5, bars(&[], &[(2, 60), (6, 30), (10, 60), (14, 30)]), 0.0),
];

/// Les fantômes, le rim, la cloche et le shaker, chacun dans un modèle.
const COLOURS: &[Colour] = &[
    groove(Snare, 20, &[(17.5, bars(&[], &[(6, 35), (10, 35)]))]),
    groove(Rim, 17, &[(15.0, often(&[], &[(7, 50), (23, 50), (29, 30)]))]),
    groove(
        Cowbell,
        20,
        &[(20.0, often(&[], &[(2, 55), (10, 55), (18, 55), (26, 55), (30, 35)]))],
    ),
    groove(Shaker, 18, &[(17.5, bars(&[], &[(6, 60), (14, 60)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(35, 55), (35, 55), (35, 55)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(Rim, [(35, 55), (35, 55), (35, 55)]),
    forces(Cowbell, [(35, 55), (35, 55), (35, 55)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 6.0),
    band(Clap, 1.5, 2.75),
    band(Snare, 0.0, 2.75),
    band(Hat, 0.0, 6.5),
    band(Rim, 0.0, 2.25),
    band(Cowbell, 0.0, 3.25),
    band(Shaker, 0.0, 2.75),
    band(Bass808, 1.75, 6.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[9, 10, 11, 14, 15]), 50.0),
    (Ending::Mute(&[Hat, Shaker], 12), 50.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Bass808), 1.0),
];
