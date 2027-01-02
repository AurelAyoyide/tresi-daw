//! Le dancehall d'aujourd'hui (Skillibeng) au moteur unique : la fiche de la version 2, lue dans quatre projets.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Perc, Rim, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("quatre projets lus (docs/rythmes/DANCEHALL.md)");
const HEARD: Proof = Proof::Heard("dancehall 2 validée (docs/rythmes/DANCEHALL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "dancehall",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Rim, Snare, Clap, Hat, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Rim, READ),
        sound(Snare, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(Perc, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(88, 102, 112), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(52, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 11),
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
            key: Rim,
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
    forms: known(usual::SPARE_FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 40,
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
    version: 4,
    pitch: known(
        Pitch {
            glide: (0.15, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Le kick des quatre projets : 0 et 10.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(
        &[0, 10, 16, 26],
        &[(3, 15), (6, 45), (14, 15), (19, 25), (22, 25), (25, 25), (30, 25)],
    ),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le rim : 3 et 12, puis 6 ou 14.
const WAYS: &[(f64, &[u8])] = &[
    (21.4, &[3, 12, 19, 28]),
    (16.3, &[3, 12, 19, 22, 28]),
    (12.0, &[3, 12, 19, 28, 30]),
    (10.5, &[3, 12, 19, 28, 31]),
    (7.8, &[3, 12, 19, 22, 28, 31]),
    (7.5, &[3, 12, 19, 22, 28, 30]),
    (7.0, &[3, 12, 19, 28, 30, 31]),
    (4.6, &[3, 12, 19, 22, 28, 30, 31]),
    (3.5, &[3, 6, 12, 19, 28]),
    (2.3, &[3, 6, 12, 19, 22, 28]),
    (2.1, &[3, 6, 12, 19, 28, 30]),
    (1.9, &[3, 6, 12, 19, 28, 31]),
    (1.7, &[3, 6, 12, 19, 22, 28, 31]),
    (1.5, &[3, 6, 12, 19, 22, 28, 30]),
];

/// La charleston, douce, une boucle sur deux.
const HATS: &[Manner] = &[
    manner(
        50.0,
        bars(
            &[],
            &[
                (0, 60),
                (2, 35),
                (4, 60),
                (6, 35),
                (8, 60),
                (10, 35),
                (12, 60),
                (14, 35),
            ],
        ),
        0.0,
    ),
    manner(50.0, SILENT, 0.0),
];

/// La caisse claire et le clap, une mesure sur deux, et la perc, rare.
const COLOURS: &[Colour] = &[
    groove(Snare, 63, &[(50.0, often(&[], &[(22, 70)]))]),
    groove(Clap, 65, &[(60.0, often(&[], &[(28, 80)]))]),
    groove(Perc, 87, &[(50.0, bars(&[], &[(7, 14), (15, 14)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Rim, [(105, 122), (85, 105), (105, 122)]),
    forces(Snare, [(55, 78), (55, 78), (55, 78)]),
    forces(Clap, [(85, 105), (85, 105), (85, 105)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 5.5),
    band(Rim, 1.75, 4.5),
    band(Snare, 0.0, 1.25),
    band(Clap, 0.0, 1.25),
    band(Hat, 0.0, 7.0),
    band(Perc, 0.0, 2.5),
    band(Bass808, 1.75, 5.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[9, 10]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Bass808), 1.0),
];
