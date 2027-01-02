//! L'afro-pop française (Aya Nakamura) au moteur unique : la fiche de la version 2, lue dans quatre sources.

use crate::maker::data::{SILENT, band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("quatre projets lus (docs/rythmes/AFRO.md)");
const HEARD: Proof = Proof::Heard("afropop 2 validée (docs/rythmes/AFRO.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afropop",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Shaker, Hat, OpenHat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Shaker, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(85, 95, 105), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 8),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 8,
        },
        Proof::Unverified("la ligne de basse n'est lue nulle part, elle vient de l'afrobeats"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (5, 10.0), (-2, 10.0)],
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
    forms: known(usual::FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 0,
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
/// Le kick sur chaque temps, « comme dans la techno ».
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0, 4, 8, 12], &[]),
    line: 0,
}];

/// La 808, avec la ligne de l'afrobeats.
const LINES: &[Line] = &[own_line(often(&[0, 16], &[(8, 40), (26, 40)]))];

/// Le clap : 3 et 6, puis 11 et 14.
const WAYS: &[(f64, &[u8])] = &[
    (18.5, &[3, 6, 11, 14, 19, 22, 27, 30]),
    (15.2, &[3, 6, 14, 19, 22, 27, 30]),
    (13.6, &[3, 6, 11, 19, 22, 27, 30]),
    (13.2, &[3, 6, 19, 22, 27, 30]),
    (12.1, &[3, 6, 11, 14, 19, 22, 30]),
    (9.7, &[3, 6, 14, 19, 22, 30]),
    (8.9, &[3, 6, 19, 22, 30]),
    (8.8, &[3, 6, 11, 19, 22, 30]),
];

/// La charleston, une boucle sur deux.
const HATS: &[Manner] = &[
    manner(
        50.0,
        bars(&[], &[(0, 45), (3, 80), (6, 80), (8, 45), (11, 45), (14, 45)]),
        0.0,
    ),
    manner(50.0, SILENT, 0.0),
];

/// La seconde caisse claire sur 10, le shaker serré, l'ouverte, rare.
const COLOURS: &[Colour] = &[
    groove(Snare, 100, &[(100.0, bars(&[10], &[]))]),
    groove(
        Shaker,
        100,
        &[(
            100.0,
            bars(&[2, 3, 6, 7, 10, 11, 14, 15], &[(0, 45), (4, 45), (8, 45), (12, 45)]),
        )],
    ),
    groove(OpenHat, 51, &[(40.0, often(&[], &[(30, 70)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(85, 105), (105, 122), (105, 122)]),
    forces(Snare, [(35, 55), (35, 55), (35, 55)]),
    forces(Shaker, [(35, 55), (55, 78), (55, 78)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 4.75),
    band(Clap, 2.25, 4.75),
    band(Snare, 0.5, 1.75),
    band(Shaker, 7.75, 12.5),
    band(Hat, 0.0, 6.25),
    band(OpenHat, 0.0, 1.25),
    band(Bass808, 0.75, 2.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[12]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Shaker, Hat, OpenHat], 10), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
