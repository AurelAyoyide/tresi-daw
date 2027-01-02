//! Le shatta de Martinique au moteur unique : la fiche de la version 1, lue dans deux tutos.

use crate::maker::data::{ON_KICKS, band, bars, forces, groove, manner, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Cowbell, Hat, Kick, Rim, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("deux projets lus dans des tutos, et un guide de Mandragonbeat (docs/rythmes/DANCEHALL.md)");
const HEARD: Proof = Proof::Heard("shatta 1 validée (docs/rythmes/DANCEHALL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "shatta",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Cowbell, Rim, Shaker, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Cowbell, READ),
        sound(Rim, READ),
        sound(Shaker, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(92, 100, 110), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (6, 6),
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
/// Le kick sur le 1, le 3 et le 4, jamais sur le 2.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0, 8, 12], &[]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire : 3, 11, 14.
const WAYS: &[(f64, &[u8])] = &[
    (16.2, &[3, 11, 14, 19, 27, 30]),
    (10.2, &[0, 3, 11, 14, 19, 27, 30]),
    (8.3, &[3, 11, 14, 16, 19, 27, 30]),
    (7.8, &[3, 11, 14, 19, 22, 27, 30]),
    (7.6, &[3, 6, 11, 14, 19, 27, 30]),
    (6.6, &[3, 11, 14, 19, 24, 27, 30]),
    (6.5, &[3, 8, 11, 14, 19, 27, 30]),
    (6.0, &[0, 3, 11, 14, 19, 22, 27, 30]),
    (5.8, &[0, 3, 8, 11, 14, 19, 27, 30]),
    (5.7, &[0, 3, 11, 14, 16, 19, 27, 30]),
    (5.1, &[0, 3, 6, 11, 14, 19, 27, 30]),
    (4.7, &[0, 3, 11, 14, 19, 24, 27, 30]),
    (4.7, &[3, 6, 11, 14, 19, 22, 27, 30]),
    (4.7, &[3, 11, 14, 19, 22, 24, 27, 30]),
];

/// La charleston sur la cellule 3 + 3 + 2.
const HATS: &[Manner] = &[manner(100.0, bars(&[0, 3, 6, 8, 11, 14], &[(2, 20), (10, 20)]), 0.6)];

/// La cloche, le rim sec sur 6 et 14, et le shaker.
const COLOURS: &[Colour] = &[
    groove(
        Cowbell,
        70,
        &[(70.0, bars(&[], &[(3, 85), (6, 85), (11, 85), (14, 85)]))],
    ),
    groove(Rim, 100, &[(100.0, bars(&[], &[(6, 90), (14, 90)]))]),
    groove(
        Shaker,
        63,
        &[(60.0, bars(&[], &[(6, 70), (7, 70), (8, 70), (11, 70), (14, 70)]))],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(85, 105), (105, 122), (105, 122)]),
    forces(Hat, [(85, 105), (85, 105), (85, 105)]),
    forces(Cowbell, [(55, 78), (55, 78), (55, 78)]),
    forces(Rim, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 2.5, 3.75),
    band(Snare, 2.75, 7.0),
    band(Hat, 6.25, 9.25),
    band(Cowbell, 0.0, 4.75),
    band(Rim, 0.25, 2.75),
    band(Shaker, 0.0, 5.75),
    band(Bass808, 2.5, 3.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Snare, &[240, 360]), 50.0),
    (Ending::Kick(&[12]), 50.0),
    (Ending::Mute(&[Hat, Shaker], 12), 50.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
];
