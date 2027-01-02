//! L'afroswing (le « bounce ») au moteur unique : la fiche de la version 3, lue dans cinq projets.

use crate::maker::data::{SILENT, band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("cinq projets lus, basse comprise (docs/rythmes/AFRO.md)");
const HEARD: Proof = Proof::Heard("afroswing 3 validée (docs/rythmes/AFRO.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afroswing",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Rim, Clap, Hat, OpenHat, Shaker, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Rim, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Shaker, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(88, 100, 112), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 9),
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
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (-2, 10.0)],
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
    hats: known(HATS, READ),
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
/// Le kick 0 et 6, puis 10 ou 14.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0, 6, 16, 22], &[(10, 45), (26, 40), (27, 10), (28, 10), (30, 30)]),
    line: 0,
}];

/// La 808 longue, sur 0 et 6, avec sa propre ligne.
const LINES: &[Line] = &[own_line(often(&[0, 16], &[(6, 55), (14, 20), (22, 45), (30, 45)]))];

/// Le rim : 3 et 12.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[3, 12, 19, 28])];

/// La charleston, « avec parcimonie ».
const HATS: &[Manner] = &[
    manner(
        90.0,
        bars(
            &[],
            &[
                (0, 80),
                (1, 15),
                (3, 30),
                (4, 15),
                (5, 15),
                (6, 55),
                (8, 30),
                (10, 55),
                (11, 15),
                (14, 55),
            ],
        ),
        0.54,
    ),
    manner(10.0, SILENT, 0.0),
];

/// Le clap sur le 4, l'ouverte, le shaker de deux coups, les percs rares.
const COLOURS: &[Colour] = &[
    groove(Clap, 61, &[(60.0, bars(&[12], &[]))]),
    groove(OpenHat, 61, &[(50.0, often(&[], &[(26, 60)]))]),
    groove(
        Shaker,
        63,
        &[(60.0, often(&[], &[(10, 70), (11, 70), (26, 40), (27, 40)]))],
    ),
    groove(Perc, 75, &[(75.0, bars(&[], &[(1, 35), (7, 20), (8, 45), (14, 20)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Rim, [(85, 105), (55, 78), (85, 105)]),
    forces(Clap, [(85, 105), (55, 78), (55, 78)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(35, 55), (35, 55), (35, 55)]),
    forces(Perc, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 5.0),
    band(Rim, 1.5, 2.75),
    band(Clap, 0.0, 1.75),
    band(Hat, 0.0, 8.0),
    band(OpenHat, 0.0, 1.25),
    band(Shaker, 0.0, 2.75),
    band(Perc, 0.0, 3.5),
    band(Bass808, 0.75, 3.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[10, 11, 14]), 33.3),
    (Ending::LowRun(&[10, 14]), 33.3),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
