//! La sexy drill (Cash Cobain, Ice Spice) au moteur unique : ce que joue la version 2, relevé sur 2 000 de ses boucles.

use crate::maker::data::{ALL, SILENT, band, each, forces, groove, line, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois projets lus (docs/rythmes/DRILL.md)");
const HEARD: Proof = Proof::Heard("sexydrill 2 validée (docs/rythmes/DRILL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "sexydrill",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Snare, Perc, Hat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Perc, READ),
        sound(Hat, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(138, 150, 160), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (0, 4),
            downbeat: false,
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
            degrees: &[(0, 81.8), (3, 4.4), (5, 4.7), (7, 4.7), (10, 4.4)],
            glide: (0.2, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
            ways: WAYS,
            over_kick: false,
            relay: None,
            calls_on: None,
            calls: &[],
        },
        READ,
    ),
    hats: known(HATS, READ),
    rolls: known(
        Rolls {
            kinds: &[(80, 2, 4.0), (80, 4, 1.0)],
            starts: &[(8, 1.0), (10, 1.0), (12, 1.0)],
            most: 4,
        },
        HEARD,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::FORMS, usual::NO_FORM),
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
/// Le kick de la version validée, ses coups tirés un par un.
const KICKS: &[Family] = &each::<7>(&[
    (40.0, SILENT),
    (24.0, often(&[], &[(0, 70), (12, 70), (22, 25), (24, 40)])),
    (10.2, often(&[], &[(0, 80), (22, 25), (24, 45)])),
    (9.1, often(&[], &[(0, 80), (12, 80), (22, 80), (24, 30)])),
    (6.5, often(&[12, 24], &[(0, 60), (22, 20)])),
    (6.0, often(&[12], &[(0, 40), (22, 10)])),
    (4.2, often(&[], &[(0, 75), (22, 35), (24, 45)])),
]);

/// Une basse longue, qui glisse peu.
const LINES: &[Line] = &[
    line(ALL, often(&[0], &[(10, 30), (20, 50), (24, 26)])),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100, 100, 100,
            0, 100, 39, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[0], &[(10, 30), (24, 15)]),
    ),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
            100, 0, 100, 39, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[0, 20], &[(10, 30), (24, 15)]),
    ),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100, 100, 100,
            0, 100, 39, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[0, 24], &[(10, 30), (20, 75)]),
    ),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100, 100, 100,
            0, 100, 30, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[0, 20], &[(10, 30)]),
    ),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 100, 100, 100, 100, 100, 100, 100, 100,
            0, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[0, 20], &[(10, 30), (24, 20)]),
    ),
    line(
        [
            100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
            100, 0, 100, 39, 100, 100, 100, 100, 100, 100, 100,
        ],
        often(&[0, 24], &[(10, 30)]),
    ),
];

/// La caisse claire et ses coups doux.
const WAYS: &[(f64, &[u8])] = &[(50.1, &[8, 28]), (49.9, &[8, 14, 28])];

/// La charleston, avec un trou en première mesure.
const HATS: &[Manner] = &[
    manner(
        50.6,
        often(&[0, 3, 6, 8, 11, 16, 19, 22, 24, 27, 30], &[(14, 40), (28, 15)]),
        0.5,
    ),
    manner(28.9, often(&[0, 3, 6, 8, 16, 19, 22, 24, 27, 30], &[(28, 15)]), 0.5),
    manner(20.5, often(&[0, 3, 6, 8, 14, 16, 19, 22, 24, 27, 30], &[(28, 15)]), 0.5),
];

/// Les « spins », des échantillons en rafale qui rebondissent.
const COLOURS: &[Colour] = &[groove(
    Perc,
    72,
    &[
        (
            24.1,
            [
                35, 0, 0, 0, 0, 0, 95, 0, 0, 0, 0, 0, 30, 0, 0, 0, 0, 0, 30, 0, 25, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            16.6,
            [
                90, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0, 40, 0, 85, 0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            16.5,
            [
                75, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 60, 0, 0, 0, 0, 0, 65, 0, 10, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            14.9,
            [
                15, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 70, 0, 0, 0, 0, 0, 25, 0, 80, 0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
    ],
)];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(86, 104), (86, 104), (86, 104)]),
    forces(Snare, [(106, 121), (36, 54), (36, 54)]),
    forces(Perc, [(56, 77), (56, 77), (56, 77)]),
    forces(Hat, [(86, 104), (64, 104), (57, 102)]),
    forces(Bass808, [(101, 117), (101, 117), (101, 117)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.0, 2.75),
    band(Snare, 0.75, 2.25),
    band(Perc, 0.0, 3.75),
    band(Hat, 5.25, 7.5),
    band(Bass808, 0.25, 2.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[10, 14]), 33.3),
    (Ending::LowRun(&[14]), 33.3),
    (Ending::Mute(&[Hat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
