//! La drum and bass au moteur unique : les ingrédients de la version 4, lus dans un tuto et mesurés sur six morceaux.

use crate::maker::data::{
    ON_KICKS, band, bars, cross, eighths, forces, groove, held, manner, often, own_line, sound, sure, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Hat, Kick, OpenHat, Rim, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto lu et six morceaux mesurés (docs/rythmes/ROYAUME-UNI.md)");
const HEARD: Proof = Proof::Heard("dnb 4 validée (docs/rythmes/ROYAUME-UNI.md)");
const GUIDE: Proof = Proof::Read("un guide de drum and bass (docs/rythmes/ROYAUME-UNI.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "dnb",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, OpenHat, Rim, Shaker, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, GUIDE),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(OpenHat, GUIDE),
        sound(Rim, GUIDE),
        sound(Shaker, GUIDE),
        sound(Bass, HEARD),
    ],
    tempo: known(bpm(165, 174, 178), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 7),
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
        Proof::Unverified("les notes de la basse ne sont pas lues"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (3, 8.3), (5, 8.3), (-2, 8.3)],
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
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Clap, Hat, OpenHat],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick 0 et 10, puis 6.
const KICKS: &[Family] = &cross::<12>(
    &[
        (40.0, often(&[0, 10, 16, 26], &[(30, 20)])),
        (25.0, often(&[0, 10, 16, 22, 26], &[(30, 20)])),
        (20.0, often(&[0, 10, 16, 18, 26], &[(30, 20)])),
        (15.0, often(&[0, 6, 10, 16, 22, 26], &[(30, 20)])),
    ],
    &[45.0, 30.0, 25.0],
);

/// Les lignes de basse, estimées.
const LINES: &[Line] = &[
    own_line(sure(&[0, 10, 16, 23, 26])),
    held(3, own_line(sure(&[0, 3, 10, 16, 19, 27, 30]))),
    ON_KICKS,
];

/// La caisse claire sur 2 et 4, et ses fantômes.
const WAYS: &[(f64, &[u8])] = &[
    (28.0, &[4, 7, 9, 12, 20, 23, 25, 28]),
    (25.0, &[4, 9, 12, 20, 23, 25, 28, 31]),
    (20.0, &[4, 12, 20, 23, 25, 28]),
    (15.0, &[4, 12, 20, 28, 31]),
    (12.0, &[4, 12, 20, 28]),
];

/// La charleston en croches.
const HATS: &[Manner] = &[
    manner(55.0, eighths(0), 0.0),
    manner(25.0, bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(3, 60), (11, 60)]), 0.0),
    manner(20.0, eighths(45), 0.0),
];

/// Le clap en double, l'ouverte, le rim, rare, et le shaker, à peine audible.
const COLOURS: &[Colour] = &[
    groove(Clap, 12, &[(12.0, bars(&[4, 12], &[]))]),
    groove(
        OpenHat,
        50,
        &[(30.0, often(&[], &[(30, 90)])), (20.0, often(&[], &[(18, 90)]))],
    ),
    groove(Rim, 35, &[(20.0, sure(&[3, 19, 30])), (15.0, sure(&[22, 27]))]),
    groove(
        Shaker,
        40,
        &[
            (25.0, bars(&[1, 3, 5, 7, 9, 11, 13, 15], &[])),
            (15.0, bars(&[3, 7, 11, 15], &[])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(85, 105), (55, 78), (55, 78)]),
    forces(Snare, [(105, 122), (35, 105), (35, 55)]),
    forces(Hat, [(85, 105), (85, 105), (35, 78)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Rim, [(35, 55), (55, 78), (55, 78)]),
    forces(Shaker, [(22, 38), (22, 38), (22, 38)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.5, 4.25),
    band(Clap, 0.0, 2.75),
    band(Snare, 1.5, 5.25),
    band(Hat, 6.5, 14.25),
    band(OpenHat, 0.0, 1.5),
    band(Rim, 0.0, 2.5),
    band(Shaker, 0.0, 8.75),
    band(Bass, 1.75, 4.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 17.5),
    (Ending::Fill(Snare, &[240, 360]), 17.5),
    (Ending::Kick(&[10, 14]), 21.7),
    (Ending::LowRun(&[10, 14]), 21.7),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 21.7),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
