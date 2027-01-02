//! Le dancehall classique (la figure 3 + 3 + 2) au moteur unique : la fiche de la version 1, lue dans trois sources.

use crate::maker::data::{ON_KICKS, band, bars, forces, groove, manner, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Rim, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("`MusicRadar`, Missy Melon et `DancehallMag` (docs/rythmes/DANCEHALL.md)");
const HEARD: Proof = Proof::Heard("dancehallclassique 1 validée (docs/rythmes/DANCEHALL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "dancehallclassique",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Snare, Rim, Hat, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Rim, READ),
        sound(Hat, READ),
        sound(Perc, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(88, 96, 108), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(52, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 12),
            downbeat: true,
        },
        READ,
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
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (10, 10.0)],
            glide: (0.0, 0.0),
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

/// La même, avec les glissés de basse que l'ancien moteur perdait dès qu'il y avait du swing.
pub const GLIDING: Sheet = Sheet {
    version: 3,
    pitch: known(
        Pitch {
            glide: (0.1, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Le kick 0, 3, 8, 11.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0, 8], &[(3, 85), (6, 30), (11, 85), (14, 30)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire sur 6 et 14.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[6, 14, 22, 30])];

/// La charleston en croches.
const HATS: &[Manner] = &[manner(
    100.0,
    bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(5, 30), (13, 30)]),
    0.0,
)];

/// Le rim et la perc, rares.
const COLOURS: &[Colour] = &[
    groove(Rim, 57, &[(50.0, bars(&[], &[(2, 35), (10, 35)]))]),
    groove(Perc, 84, &[(50.0, bars(&[], &[(7, 14), (15, 14)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(85, 105), (105, 122), (85, 105)]),
    forces(Rim, [(35, 55), (35, 55), (35, 55)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 2.0, 6.5),
    band(Snare, 1.5, 2.75),
    band(Rim, 0.0, 2.75),
    band(Hat, 7.75, 10.75),
    band(Perc, 0.0, 2.25),
    band(Bass808, 2.0, 6.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[11]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
];
