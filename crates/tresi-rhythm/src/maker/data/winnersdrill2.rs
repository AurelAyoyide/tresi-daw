//! La Winners Circle drill (Sleepy Hallow, Sheff G) au moteur unique : la fiche de la version 1, mesurée sur deux instrumentales.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Crash, Hat, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux instrumentales mesurées et trois projets lus (docs/rythmes/DRILL.md)");
const HEARD: Proof = Proof::Heard("winnersdrill 1 validée (docs/rythmes/DRILL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "winnersdrill",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Crash, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Crash, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(138, 150, 162), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 5),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 16,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 68.8), (3, 6.3), (5, 6.3), (7, 6.3), (8, 6.3), (-2, 6.3)],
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
            relay: None,
            calls_on: None,
            calls: &[],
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
    forms: known(usual::SPARE_FORMS, usual::NO_FORM),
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
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0], &[(3, 15), (16, 25), (24, 15), (26, 60)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire et ses coups doux.
const WAYS: &[(f64, &[u8])] = &[(51.0, &[8, 30]), (49.0, &[8, 28, 30])];

/// La charleston, très clairsemée.
const HATS: &[Manner] = &[
    manner(90.0, bars(&[0], &[(4, 30), (6, 80), (8, 30), (12, 80)]), 0.54),
    manner(10.0, SILENT, 0.0),
];

/// La cymbale, au début de la phrase.
const COLOURS: &[Colour] = &[groove(Crash, 91, &[(70.0, often(&[], &[(0, 60)]))])];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (35, 55)]),
    forces(Hat, [(85, 105), (55, 78), (55, 78)]),
    forces(Crash, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.25, 3.0),
    band(Snare, 0.75, 2.25),
    band(Hat, 0.0, 6.75),
    band(Crash, 0.0, 1.25),
    band(Bass808, 0.25, 3.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[10]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 1.0), (Touch::Less(Bass808), 1.0)];
