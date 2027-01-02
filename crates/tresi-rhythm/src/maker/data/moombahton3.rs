//! Le moombahton au moteur unique : la fiche de la version 2, lue dans deux projets.

use crate::maker::data::{band, bars, forces, groove, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Conga, Cowbell, Kick, Rim, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux projets lus (docs/rythmes/DEMBOW.md)");
const HEARD: Proof = Proof::Heard("moombahton 2 validée (docs/rythmes/DEMBOW.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "moombahton",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Snare, Rim, Shaker, Cowbell, Conga, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Rim, READ),
        sound(Shaker, READ),
        sound(Cowbell, READ),
        sound(Conga, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(96, 105, 118), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 10),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 3,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (3, 12.5), (7, 12.5)],
            glide: (0.15, 0.0),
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
    hats: known(&[], READ),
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
            kick: 26,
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
/// Le kick sur chaque temps.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 15), (31, 15)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[own_line(bars(&[0, 8], &[(3, 40), (6, 60), (11, 40), (14, 50)]))];

/// La caisse claire du dembow : 3, 6, 11, 14.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[3, 6, 11, 14, 19, 22, 27, 30])];

/// Le rim, le shaker, la cloche et la conga.
const COLOURS: &[Colour] = &[
    groove(
        Rim,
        71,
        &[(
            70.0,
            bars(&[], &[(0, 85), (3, 50), (6, 50), (8, 85), (11, 50), (14, 50)]),
        )],
    ),
    groove(
        Shaker,
        80,
        &[(
            80.0,
            bars(
                &[],
                &[
                    (0, 85),
                    (2, 15),
                    (3, 85),
                    (6, 85),
                    (8, 85),
                    (10, 15),
                    (11, 85),
                    (14, 85),
                ],
            ),
        )],
    ),
    groove(Cowbell, 71, &[(70.0, bars(&[], &[(0, 80), (8, 80), (14, 30)]))]),
    groove(Conga, 52, &[(50.0, bars(&[], &[(2, 50), (5, 50), (10, 50), (13, 50)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(55, 78), (105, 122), (105, 122)]),
    forces(Rim, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Cowbell, [(55, 78), (55, 78), (55, 78)]),
    forces(Conga, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.75, 5.75),
    band(Snare, 3.5, 4.75),
    band(Rim, 0.0, 6.5),
    band(Shaker, 0.0, 8.0),
    band(Cowbell, 0.0, 3.5),
    band(Conga, 0.0, 4.5),
    band(Bass808, 1.75, 6.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[12, 15]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Shaker], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
