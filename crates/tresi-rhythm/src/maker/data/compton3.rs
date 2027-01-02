//! La West Coast des années 2000 (son Dr. Dre, The Game) au moteur unique : la fiche de la version 2, mesurée dans 20 MIDI.

use crate::maker::data::{SILENT, band, eighths, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("20 MIDI d'un kit et un tuto (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("compton 2 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "compton",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Clap, Shaker, Hat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Shaker, READ),
        sound(Hat, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(90, 97, 104), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 11),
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
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 80.0), (7, 10.0), (8, 10.0)],
            glide: (0.15, 0.0),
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
    hats: known(
        HATS,
        Proof::Unverified("les deux sources ne s'accordent pas sur la charleston en croches"),
    ),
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
            calls: 40,
            hats: 0,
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
/// Le kick du kit : 0, puis 10 et 3.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(
        &[0, 16],
        &[
            (3, 40),
            (6, 20),
            (10, 75),
            (13, 20),
            (19, 50),
            (24, 40),
            (26, 50),
            (29, 25),
            (30, 25),
        ],
    ),
    line: 0,
}];

/// Une note longue, puis une reprise.
const LINES: &[Line] = &[own_line(often(
    &[0],
    &[(10, 25), (13, 25), (16, 70), (24, 40), (26, 30), (28, 40)],
))];

/// Le clap sur 2 et 4, et le « a » du 2 une mesure sur deux.
const WAYS: &[(f64, &[u8])] = &[
    (19.5, &[4, 12, 20, 23, 28]),
    (19.5, &[4, 12, 20, 28]),
    (15.7, &[4, 7, 12, 20, 28]),
    (15.3, &[4, 7, 12, 20, 23, 28]),
    (8.3, &[4, 12, 20, 23, 28, 30]),
    (8.3, &[4, 12, 20, 28, 30]),
    (7.1, &[4, 7, 12, 20, 23, 28, 30]),
    (6.3, &[4, 7, 12, 20, 28, 30]),
];

/// Des croches douces, dans 4 boucles sur 10 : les deux sources ne s'accordent pas.
const HATS: &[Manner] = &[manner(40.0, eighths(0), 0.0), manner(60.0, SILENT, 0.0)];

/// Le shaker du kit, en grappes.
const COLOURS: &[Colour] = &[groove(
    Shaker,
    100,
    &[(
        100.0,
        often(
            &[],
            &[
                (0, 70),
                (1, 70),
                (2, 45),
                (5, 25),
                (10, 70),
                (11, 70),
                (14, 25),
                (16, 35),
                (17, 35),
                (19, 45),
                (20, 45),
                (26, 70),
                (27, 70),
                (30, 70),
                (31, 35),
            ],
        ),
    )],
)];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Clap, [(105, 122), (55, 78), (55, 78)]),
    forces(Shaker, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(55, 78), (55, 78), (35, 55)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 5.5),
    band(Clap, 1.75, 4.25),
    band(Shaker, 0.25, 7.25),
    band(Hat, 0.0, 8.75),
    band(Bass808, 0.25, 4.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[10, 13]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Shaker, Hat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
