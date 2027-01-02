//! Le jersey club au moteur unique : les ingrédients de la version 4, lus dans quatre modèles.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois tutos lus et un morceau mesuré (docs/rythmes/CLUB.md)");
const HEARD: Proof = Proof::Heard("jerseyclub 4 validée (docs/rythmes/CLUB.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "jerseyclub",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, OpenHat, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(125, 140, 165), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (10, 10),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 3,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (5, 10.0), (-2, 10.0)],
            glide: (0.05, 0.0),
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
            kick: 0,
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
/// Le kick du jersey, à chaque mesure : 0, 4, 8, 11, 14.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0, 4, 8, 11, 14], &[]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap : 10 et 12, une mesure sur deux.
const WAYS: &[(f64, &[u8])] = &[
    (25.0, &[10, 12]),
    (18.8, &[26, 28]),
    (17.5, &[8, 11, 24, 26, 27]),
    (9.0, &[12, 28]),
    (7.5, &[8, 11, 24, 27]),
    (6.3, &[14, 26, 28]),
    (6.0, &[12]),
    (6.0, &[12, 27, 28]),
    (4.0, &[12, 27]),
];

/// La charleston sur les contretemps.
const HATS: &[Manner] = &[
    manner(
        25.0,
        often(
            &[2, 6, 10, 14, 18, 22, 26, 30],
            &[(7, 60), (12, 60), (19, 50), (27, 50), (28, 50)],
        ),
        0.0,
    ),
    manner(32.5, SILENT, 0.0),
    manner(25.0, bars(&[4, 12], &[]), 0.0),
    manner(
        17.5,
        often(&[], &[(2, 50), (10, 50), (18, 40), (26, 40), (30, 40)]),
        0.0,
    ),
];

/// L'ouverte, et le grincement sur les temps.
const COLOURS: &[Colour] = &[
    groove(OpenHat, 26, &[(25.0, often(&[0, 8, 16, 24], &[(28, 30)]))]),
    groove(
        Perc,
        92,
        &[
            (25.0, bars(&[0, 4, 8, 12], &[])),
            (25.0, bars(&[], &[(0, 60), (4, 60), (8, 60), (12, 60)])),
            (17.5, often(&[], &[(2, 70), (6, 70), (18, 60), (19, 60), (22, 60)])),
            (25.0, often(&[], &[(6, 90), (22, 50), (30, 30)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(85, 105), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(OpenHat, [(85, 105), (55, 78), (55, 78)]),
    forces(Perc, [(85, 105), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 4.5, 5.75),
    band(Clap, 0.25, 3.25),
    band(Hat, 0.0, 7.25),
    band(OpenHat, 0.0, 3.25),
    band(Perc, 0.0, 4.75),
    band(Bass808, 4.5, 5.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[14]), 50.0), (Ending::Mute(&[Hat, OpenHat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Bass808), 1.0),
];
