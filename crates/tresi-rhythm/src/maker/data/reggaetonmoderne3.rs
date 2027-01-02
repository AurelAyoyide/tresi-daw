//! Le reggaeton moderne (Tainy) au moteur unique : la fiche de la version 2, lue dans trois projets.

use crate::maker::data::{band, bars, forces, groove, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Kick, Perc, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois projets lus (docs/rythmes/DEMBOW.md)");
const HEARD: Proof = Proof::Heard("reggaetonmoderne 2 validée (docs/rythmes/DEMBOW.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "reggaetonmoderne",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Snare, Shaker, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Shaker, READ),
        sound(Perc, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(80, 90, 100), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (7, 9),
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
            degrees: &[(0, 66.7), (3, 8.3), (5, 8.3), (7, 8.3), (-2, 8.3)],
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
/// Le kick sur chaque temps ; le dernier avance parfois.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0, 4, 8, 12, 16, 20, 24], &[(27, 25), (28, 75)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[own_line(bars(&[0, 8], &[(3, 40), (6, 60), (11, 40), (14, 50)]))];

/// La caisse claire du dembow : 3, 6, 11, 14.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[3, 6, 11, 14, 19, 22, 27, 30])];

/// Le shaker léger, et la perc, un ornement.
const COLOURS: &[Colour] = &[
    groove(
        Shaker,
        85,
        &[(
            85.0,
            bars(
                &[],
                &[
                    (0, 30),
                    (2, 85),
                    (3, 30),
                    (4, 30),
                    (6, 85),
                    (8, 30),
                    (10, 85),
                    (11, 30),
                    (12, 30),
                    (14, 85),
                ],
            ),
        )],
    ),
    groove(Perc, 100, &[(60.0, often(&[], &[(23, 22), (31, 22)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(55, 78), (105, 122), (105, 122)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.25, 5.25),
    band(Snare, 3.5, 4.75),
    band(Shaker, 0.0, 9.0),
    band(Perc, 0.0, 1.75),
    band(Bass808, 1.75, 6.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[12]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Shaker], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
