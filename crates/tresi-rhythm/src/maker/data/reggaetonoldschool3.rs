//! Le reggaeton old school (« Tiburón ») au moteur unique : la fiche de la version 2, lue dans deux projets.

use crate::maker::data::{band, bars, forces, groove, manner, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Conga, Hat, Kick, Snare, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux projets lus (docs/rythmes/DEMBOW.md)");
const HEARD: Proof = Proof::Heard("reggaetonoldschool 2 validée (docs/rythmes/DEMBOW.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "reggaetonoldschool",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Tom, Conga, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Tom, READ),
        sound(Conga, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(85, 92, 100), READ),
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
            longest: 3,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (5, 12.5), (7, 12.5)],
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

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[own_line(bars(&[0, 8], &[(3, 40), (6, 60), (11, 40), (14, 50)]))];

/// La caisse claire : 0, 3, 6, 8, 11, 14.
const WAYS: &[(f64, &[u8])] = &[
    (51.8, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30]),
    (48.2, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30, 31]),
];

/// La charleston en doubles croches.
const HATS: &[Manner] = &[manner(
    100.0,
    bars(
        &[0, 2, 4, 8, 10, 12],
        &[
            (1, 70),
            (3, 70),
            (5, 70),
            (6, 20),
            (9, 70),
            (11, 70),
            (13, 70),
            (14, 20),
        ],
    ),
    0.0,
)];

/// Le tom de Crivas et la conga, plus rare.
const COLOURS: &[Colour] = &[
    groove(
        Tom,
        70,
        &[(
            70.0,
            bars(&[], &[(0, 70), (2, 60), (6, 40), (7, 40), (8, 70), (10, 60)]),
        )],
    ),
    groove(Conga, 41, &[(40.0, bars(&[], &[(2, 70), (7, 45), (10, 70), (15, 45)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (105, 122)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(Tom, [(55, 78), (55, 78), (55, 78)]),
    forces(Conga, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 4.75),
    band(Snare, 5.75, 7.25),
    band(Hat, 6.5, 14.5),
    band(Tom, 0.0, 6.25),
    band(Conga, 0.0, 4.5),
    band(Bass808, 1.75, 6.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[12]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Hat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Tom), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
