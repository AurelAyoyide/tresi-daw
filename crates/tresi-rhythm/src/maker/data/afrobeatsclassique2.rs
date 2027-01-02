//! L'afrobeats classique (2014 à 2018) au moteur unique : la fiche de la version 1, lue dans trois refaits.

use crate::maker::data::{SILENT, band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Conga, Hat, Kick, OpenHat, Rim, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois refaits lus (« Fall », « Ojuelegba », « Pana ») (docs/rythmes/AFRO.md)");
const HEARD: Proof = Proof::Heard("afrobeatsclassique 1 validée (docs/rythmes/AFRO.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afrobeatsclassique",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Clap, Rim, Shaker, OpenHat, Hat, Conga, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Rim, READ),
        sound(Shaker, READ),
        sound(OpenHat, READ),
        sound(Hat, READ),
        sound(Conga, READ),
        sound(Bass, READ),
    ],
    tempo: known(bpm(95, 102, 112), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 8),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 6,
        },
        Proof::Unverified("la basse n'est lue que dans un refait sur trois"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (-2, 10.0)],
            glide: (0.0, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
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
/// Le kick 0 et 12, puis 6 et 10.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0], &[(6, 50), (10, 50), (12, 90)]),
    line: 0,
}];

/// La basse tenue par demi-mesure.
const LINES: &[Line] = &[own_line(often(&[0, 16], &[(8, 60), (24, 50)]))];

/// Le clap sur la clave : 0, 3, 6, 10, 12.
const WAYS: &[(f64, &[u8])] = &[
    (45.5, &[0, 3, 6, 10, 12, 16, 19, 22, 26, 28]),
    (41.0, &[3, 6, 10, 12, 16, 19, 22, 26, 28]),
    (7.1, &[0, 3, 6, 10, 12, 19, 22, 26, 28]),
    (6.4, &[3, 6, 10, 12, 19, 22, 26, 28]),
];

/// La charleston, rare.
const HATS: &[Manner] = &[
    manner(
        40.0,
        often(
            &[],
            &[
                (5, 60),
                (7, 60),
                (8, 60),
                (21, 60),
                (23, 60),
                (24, 60),
                (26, 60),
                (28, 60),
            ],
        ),
        0.0,
    ),
    manner(60.0, SILENT, 0.0),
];

/// Le rim, le shaker serré, l'ouverte et le bongo.
const COLOURS: &[Colour] = &[
    groove(Rim, 71, &[(70.0, bars(&[0, 3, 6, 10, 12], &[]))]),
    groove(
        Shaker,
        100,
        &[(
            100.0,
            bars(
                &[0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 15],
                &[(1, 40), (5, 40), (9, 40), (13, 40)],
            ),
        )],
    ),
    groove(
        OpenHat,
        50,
        &[(50.0, often(&[], &[(6, 70), (16, 25), (20, 25), (22, 70)]))],
    ),
    groove(Conga, 50, &[(50.0, bars(&[6, 14], &[]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Clap, [(105, 122), (105, 122), (105, 122)]),
    forces(Rim, [(35, 55), (35, 55), (35, 55)]),
    forces(Shaker, [(55, 78), (55, 78), (55, 78)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(Conga, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 4.75),
    band(Clap, 3.75, 5.75),
    band(Rim, 0.0, 5.75),
    band(Shaker, 11.75, 16.5),
    band(OpenHat, 0.0, 2.75),
    band(Hat, 0.0, 4.5),
    band(Conga, 0.0, 2.75),
    band(Bass, 0.75, 2.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[10, 14]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Shaker, OpenHat, Hat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
