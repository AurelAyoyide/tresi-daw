//! La drill de New York (Pop Smoke, Fivio Foreign) au moteur unique : la fiche de la version 2, lue dans trois projets.

use crate::maker::data::{band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("trois projets lus et les kits HELLSCAPE, LEGION et SYFER mesurés (docs/rythmes/DRILL.md)");
const HEARD: Proof = Proof::Heard("nydrill 2 validée (docs/rythmes/DRILL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "nydrill",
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
    tempo: known(bpm(138, 144, 152), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 9),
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
            degrees: &[(0, 64.3), (1, 7.1), (3, 7.1), (5, 7.1), (7, 7.1), (-2, 7.1)],
            glide: (0.45, 0.0),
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
/// Le kick de la version validée, ses coups tirés un par un.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(
        &[0],
        &[
            (3, 25),
            (6, 25),
            (12, 15),
            (16, 25),
            (20, 35),
            (24, 50),
            (26, 25),
            (30, 25),
        ],
    ),
    line: 0,
}];

/// La 808 a sa propre ligne et glisse beaucoup.
const LINES: &[Line] = &[own_line(often(
    &[0],
    &[(6, 20), (20, 50), (24, 70), (26, 35), (30, 35)],
))];

/// La caisse claire et ses coups doux.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[8, 28])];

/// La charleston en 3 + 3 + 2, avec ses roulements en triolets.
const HATS: &[Manner] = &[manner(100.0, bars(&[0, 3, 6, 8, 11, 14], &[]), 0.6)];

/// Les contre-snares, absentes d'une boucle sur sept.
const COLOURS: &[Colour] = &[groove(
    Perc,
    85,
    &[(
        85.0,
        often(
            &[],
            &[
                (3, 35),
                (6, 45),
                (7, 30),
                (14, 45),
                (19, 35),
                (22, 45),
                (25, 30),
                (27, 30),
            ],
        ),
    )],
)];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (85, 105), (85, 105)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.25, 4.25),
    band(Snare, 0.5, 1.75),
    band(Perc, 0.0, 4.0),
    band(Hat, 6.0, 8.0),
    band(Bass808, 0.25, 3.5),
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
