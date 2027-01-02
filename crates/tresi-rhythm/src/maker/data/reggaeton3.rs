//! Le reggaeton classique (dembow « pareo ») au moteur unique : la fiche de la version 2, lue dans deux projets.

use crate::maker::data::{band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Rim, Snare, Timbal};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux projets lus et des boucles de deux packs mesurées (docs/rythmes/DEMBOW.md)");
const HEARD: Proof = Proof::Heard("reggaeton 2 validée (docs/rythmes/DEMBOW.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "reggaeton",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Rim, Snare, Hat, Timbal, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Rim, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Timbal, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(85, 95, 105), READ),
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

/// La caisse claire du dembow : 3, 6, 11, 14.
const WAYS: &[(f64, &[u8])] = &[
    (83.8, &[3, 6, 11, 14, 19, 22, 27, 30]),
    (8.3, &[3, 6, 11, 14, 19, 22, 27, 28, 29, 30, 31]),
    (8.0, &[3, 6, 11, 14, 19, 22, 27, 30, 31]),
];

/// La charleston en croches.
const HATS: &[Manner] = &[manner(
    100.0,
    bars(
        &[],
        &[
            (0, 85),
            (2, 85),
            (4, 85),
            (6, 85),
            (7, 12),
            (8, 85),
            (10, 85),
            (12, 85),
            (14, 85),
            (15, 12),
        ],
    ),
    0.0,
)];

/// Le palito sur 2 et 10, et le timbal, un ornement.
const COLOURS: &[Colour] = &[
    groove(Rim, 80, &[(80.0, bars(&[2, 10], &[(6, 12), (14, 12)]))]),
    groove(
        Timbal,
        95,
        &[(60.0, often(&[], &[(15, 8), (23, 18), (29, 18), (31, 18)]))],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Rim, [(55, 78), (55, 78), (55, 78)]),
    forces(Snare, [(55, 78), (105, 122), (105, 122)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Timbal, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 4.75),
    band(Rim, 0.0, 4.5),
    band(Snare, 3.5, 5.5),
    band(Hat, 2.25, 10.0),
    band(Timbal, 0.0, 2.25),
    band(Bass808, 1.75, 6.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Snare, &[240, 360]), 50.0),
    (Ending::Kick(&[10, 14]), 6.7),
    (Ending::LowRun(&[10, 14]), 6.7),
    (Ending::Mute(&[Hat], 12), 6.7),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Timbal), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
