//! L'afro-drill (Asakaa) au moteur unique : la fiche de la version 2, lue dans deux projets du même producteur.

use crate::maker::data::{SILENT, band, bars, forces, groove, manner, often, own_line, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Bongo, Conga, Hat, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux projets du même producteur, des sources minces (docs/rythmes/DRILL.md)");
const HEARD: Proof = Proof::Heard("afrodrill 2 validée (docs/rythmes/DRILL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afrodrill",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Bongo, Conga, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Bongo, READ),
        sound(Conga, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(138, 144, 150), READ),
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
            near: true,
            longest: 6,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 66.7), (1, 8.3), (3, 8.3), (7, 8.3), (-2, 8.3)],
            glide: (0.35, 0.0),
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
    hats: known(
        HATS,
        Proof::Unverified("le producteur dit « pas beaucoup de charleston », ses places sont choisies"),
    ),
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
    kick: often(&[0], &[(10, 60), (16, 25), (19, 25), (26, 60)]),
    line: 0,
}];

/// Une 808 simple, qui glisse en fin de phrase.
const LINES: &[Line] = &[own_line(often(&[0], &[(26, 60), (30, 35)]))];

/// La caisse claire et ses coups doux.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[8, 28])];

/// La charleston, rare.
const HATS: &[Manner] = &[
    manner(60.0, bars(&[], &[(0, 70), (3, 60), (6, 70), (10, 50), (12, 60)]), 0.36),
    manner(40.0, SILENT, 0.0),
];

/// Les bongos et les congas, qui s'emboîtent partout.
const COLOURS: &[Colour] = &[
    groove(
        Bongo,
        100,
        &[(100.0, bars(&[], &[(0, 70), (3, 80), (6, 50), (14, 50)]))],
    ),
    groove(
        Conga,
        100,
        &[(100.0, bars(&[], &[(7, 55), (10, 60), (12, 35), (15, 35)]))],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Bongo, [(55, 78), (55, 78), (55, 78)]),
    forces(Conga, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.25, 3.25),
    band(Snare, 0.5, 1.75),
    band(Hat, 0.0, 6.5),
    band(Bongo, 0.25, 4.5),
    band(Conga, 0.25, 4.5),
    band(Bass808, 0.25, 2.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Kick(&[10]), 33.3),
    (Ending::LowRun(&[14]), 33.3),
    (Ending::Mute(&[Hat], 12), 33.3),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Bongo), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass808), 1.0),
];
