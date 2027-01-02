//! Le neoperreo au moteur unique : la fiche de la version 1, validée à l'écoute. Aucune position n'a été relevée.

use crate::maker::data::{ON_KICKS, band, bars, forces, manner, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("un tuto qui joue des boucles toutes faites, et la fiche du reggaeton (docs/rythmes/DEMBOW.md)");
const HEARD: Proof = Proof::Heard("neoperreo 1 validée (docs/rythmes/DEMBOW.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "neoperreo",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(88, 98, 110), READ),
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
        Proof::Unverified("aucune position relevée, les tutos jouent des boucles"),
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 4,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (5, 10.0), (-2, 10.0)],
            glide: (0.3, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
            ways: WAYS,
            over_kick: false,
            calls_on: None,
            calls: &[],
            relay: None,
        },
        Proof::Unverified("aucune position relevée, les tutos jouent des boucles"),
    ),
    hats: known(
        HATS,
        Proof::Unverified("aucune position relevée, « des charlestons de trap »"),
    ),
    rolls: known(
        Rolls {
            kinds: &[(60, 2, 4.0), (60, 4, 1.0)],
            starts: &[(8, 1.0), (10, 1.0), (12, 1.0)],
            most: 4,
        },
        HEARD,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::SPARE_FORMS, usual::NO_FORM),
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
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire du dembow.
const WAYS: &[(f64, &[u8])] = &[
    (14.1, &[3, 6, 11, 14, 19, 22, 27, 30]),
    (12.3, &[3, 6, 14, 19, 22, 27, 30]),
    (8.2, &[3, 6, 11, 14, 19, 22, 30]),
    (7.5, &[3, 6, 11, 19, 22, 27, 30]),
    (7.4, &[3, 6, 11, 14, 19, 22, 27]),
    (6.7, &[3, 6, 14, 19, 22, 30]),
    (6.4, &[3, 6, 19, 22, 27, 30]),
    (6.4, &[3, 6, 14, 19, 22, 27]),
    (6.0, &[3, 6, 11, 14, 19, 22]),
    (5.6, &[3, 6, 14, 19, 22]),
    (5.2, &[3, 6, 11, 19, 22, 30]),
    (5.2, &[3, 6, 11, 19, 22, 27]),
    (4.6, &[3, 6, 11, 19, 22]),
    (4.5, &[3, 6, 19, 22]),
];

/// La charleston de la trap, et ses roulements.
const HATS: &[Manner] = &[manner(
    100.0,
    bars(&[0, 4, 8, 12], &[(2, 50), (6, 50), (10, 50), (14, 50)]),
    0.6,
)];

/// Les autres pistes : leur part des boucles, puis leurs manières.
const COLOURS: &[Colour] = &[];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(55, 78), (105, 122), (105, 122)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.5, 4.75),
    band(Snare, 1.75, 4.75),
    band(Hat, 4.5, 9.75),
    band(Bass808, 3.5, 4.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[12]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 1.0), (Touch::Less(Bass808), 1.0)];
