//! Le dancehall de la génération rimshot au moteur unique : la fiche de la version 1, lue dans un projet.

use crate::maker::data::{ON_KICKS, band, bars, forces, groove, manner, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Rim, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("le projet de `TrackStar`, et le projet relomidi qui confirme le kick (docs/rythmes/DANCEHALL.md)");
const HEARD: Proof = Proof::Heard("dancehallrim 1 validée (docs/rythmes/DANCEHALL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "dancehallrim",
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
    tempo: known(bpm(90, 100, 110), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(52, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 8),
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
/// Le kick 0 et 10.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: bars(&[0, 10], &[(6, 35), (14, 20)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le rim : 3, 6, 12.
const WAYS: &[(f64, &[u8])] = &[
    (42.9, &[3, 6, 12, 19, 22, 28, 31]),
    (37.7, &[3, 6, 12, 14, 19, 22, 28, 31]),
    (11.2, &[3, 6, 12, 15, 19, 22, 28, 31]),
    (8.3, &[3, 6, 12, 14, 15, 19, 22, 28, 31]),
];

/// La charleston simple, et ses premiers roulements.
const HATS: &[Manner] = &[manner(100.0, sure(&[0, 3, 9, 10, 16, 19]), 0.6)];

/// La caisse claire et la perc, rares.
const COLOURS: &[Colour] = &[
    groove(Snare, 100, &[(100.0, bars(&[], &[(12, 35)]))]),
    groove(Perc, 84, &[(50.0, bars(&[], &[(7, 14), (15, 14)]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Snare, [(55, 78), (55, 78), (55, 78)]),
    forces(Rim, [(105, 122), (105, 122), (105, 122)]),
    forces(Hat, [(85, 105), (85, 105), (85, 105)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 4.5),
    band(Snare, 0.25, 1.75),
    band(Rim, 3.25, 5.25),
    band(Hat, 3.5, 5.75),
    band(Perc, 0.0, 2.25),
    band(Bass808, 1.75, 4.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[10, 14]), 50.0), (Ending::Mute(&[Hat], 0), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 1.0), (Touch::Less(Perc), 1.0)];
