//! L'afrobeats au moteur unique : la fiche de la version 4, lue dans cinq projets.

use crate::maker::data::{band, bars, forces, groove, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Push, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Conga, Kick, Perc, Rim, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("cinq projets lus (docs/rythmes/AFRO.md)");
const HEARD: Proof = Proof::Heard("afrobeats 4 validée (docs/rythmes/AFRO.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afrobeats",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Rim, Conga, Perc, Shaker, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Rim, READ),
        sound(Conga, READ),
        sound(Perc, READ),
        sound(Shaker, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(95, 100, 118), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(
        &[Push {
            key: Shaker,
            ticks: &[0, 0, -30, 0],
        }],
        READ,
    ),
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
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (8, 10.0), (10, 10.0)],
            glide: (0.1, 0.0),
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

/// La 808 aérée, avec sa propre ligne.
const LINES: &[Line] = &[own_line(often(
    &[0, 16],
    &[(8, 25), (10, 30), (12, 30), (28, 40), (30, 25)],
))];

/// Le rim : 0, 3, 6, 8, 11, 14.
const WAYS: &[(f64, &[u8])] = &[
    (44.2, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30]),
    (39.1, &[0, 3, 6, 11, 14, 16, 19, 22, 24, 27, 30]),
    (9.1, &[0, 3, 6, 8, 11, 14, 16, 19, 22, 27, 30]),
    (7.6, &[0, 3, 6, 11, 14, 16, 19, 22, 27, 30]),
];

/// Les congas, les percs qui esquivent le kick, et le shaker serré, dont la croche du milieu part en avance.
const COLOURS: &[Colour] = &[
    groove(Conga, 100, &[(100.0, bars(&[6, 14], &[(13, 15)]))]),
    groove(
        Perc,
        100,
        &[(100.0, often(&[2, 26], &[(10, 40), (11, 25), (18, 40), (29, 25)]))],
    ),
    groove(
        Shaker,
        100,
        &[(
            100.0,
            bars(&[2, 3, 6, 7, 10, 11, 14, 15], &[(0, 60), (4, 60), (8, 60), (12, 60)]),
        )],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Rim, [(85, 105), (85, 105), (85, 105)]),
    forces(Conga, [(55, 78), (55, 78), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(55, 78), (85, 105), (85, 105)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 4.75),
    band(Rim, 4.75, 6.75),
    band(Conga, 1.75, 3.75),
    band(Perc, 0.75, 3.75),
    band(Shaker, 8.0, 12.5),
    band(Bass808, 0.75, 4.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[12]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Shaker], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Conga), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
