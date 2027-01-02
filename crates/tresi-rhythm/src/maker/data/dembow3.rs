//! Le dembow dominicain (El Alfa) au moteur unique : la fiche de la version 2, lue dans deux projets et mesurée sur deux packs.

use crate::maker::data::{band, bars, forces, groove, manner, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Conga, Hat, Kick, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux projets lus et des boucles de deux packs mesurées (docs/rythmes/DEMBOW.md)");
const HEARD: Proof = Proof::Heard("dembow 2 validée (docs/rythmes/DEMBOW.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "dembow",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Shaker, Conga, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Shaker, READ),
        sound(Conga, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(110, 120, 135), READ),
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
            longest: 2,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (5, 12.5), (7, 12.5)],
            glide: (0.1, 0.0),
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
/// Le kick sur chaque temps.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0, 4, 8, 12], &[]),
    line: 0,
}];

/// La basse mesurée : 0, 4, 6, 8, 12, 14.
const LINES: &[Line] = &[own_line(bars(
    &[0],
    &[(4, 55), (6, 60), (8, 90), (11, 10), (12, 60), (14, 55)],
))];

/// La caisse claire : 0, 3, 6, 8, 11, 14.
const WAYS: &[(f64, &[u8])] = &[
    (45.1, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30]),
    (38.2, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 25, 27, 30]),
    (5.3, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 25, 27, 28, 29, 30, 31]),
    (5.2, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 25, 27, 30, 31]),
    (3.2, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30, 31]),
    (3.0, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 28, 29, 30, 31]),
];

/// La charleston « qui bouge ».
const HATS: &[Manner] = &[manner(
    100.0,
    bars(
        &[],
        &[
            (0, 80),
            (2, 80),
            (4, 80),
            (5, 25),
            (6, 80),
            (8, 80),
            (10, 80),
            (12, 80),
            (13, 25),
            (14, 80),
            (15, 25),
        ],
    ),
    0.0,
)];

/// La maraca et les congas.
const COLOURS: &[Colour] = &[
    groove(
        Shaker,
        70,
        &[(
            70.0,
            bars(
                &[],
                &[
                    (1, 35),
                    (2, 85),
                    (5, 35),
                    (6, 85),
                    (9, 35),
                    (10, 85),
                    (13, 35),
                    (14, 85),
                ],
            ),
        )],
    ),
    groove(
        Conga,
        81,
        &[(
            80.0,
            bars(
                &[],
                &[(2, 60), (3, 35), (6, 60), (10, 60), (11, 35), (12, 35), (14, 60)],
            ),
        )],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (105, 122)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Conga, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 4.75),
    band(Snare, 5.75, 8.0),
    band(Hat, 2.5, 11.0),
    band(Shaker, 0.0, 8.0),
    band(Conga, 0.0, 7.25),
    band(Bass808, 1.25, 7.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Snare, &[240, 360]), 50.0),
    (Ending::Kick(&[10, 14]), 6.7),
    (Ending::LowRun(&[10, 14]), 6.7),
    (Ending::Mute(&[Hat, Shaker], 12), 6.7),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
