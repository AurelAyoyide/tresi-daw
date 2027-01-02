//! Le funk 150 (baile de Rio) au moteur unique : les ingrédients de la version 4, lus dans trois modèles.

use crate::maker::data::{ON_KICKS, band, bars, cross, forces, groove, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux bases et une instrumentale, mesurées (docs/rythmes/FUNK-BRESILIEN.md)");
const HEARD: Proof = Proof::Heard("funkcent 4 validée (docs/rythmes/FUNK-BRESILIEN.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "funkcent",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(145, 150, 155), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 12),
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
            degrees: &[(0, 83.3), (7, 16.7)],
            glide: (0.0, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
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
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Snare],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le grave de chaque base, qui est aussi la 808.
const KICKS: &[Family] = &cross::<4>(
    &[
        (35.0, bars(&[0, 12], &[(4, 50), (6, 50), (8, 50), (14, 50)])),
        (25.0, bars(&[0], &[(3, 60), (8, 60), (12, 60)])),
        (25.0, bars(&[0, 4], &[(7, 60), (12, 60)])),
        (15.0, often(&[0, 12, 16, 20, 28], &[(30, 70)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Les frappes, avec toujours le 6.
const WAYS: &[(f64, &[u8])] = &[
    (40.0, &[3, 6, 12, 19, 22, 28]),
    (30.0, &[3, 6, 10, 19, 22, 26, 28]),
    (22.5, &[6, 12, 19, 22, 28]),
    (7.5, &[6, 12, 22, 28]),
];

/// Les frappes douces, à la caisse claire.
const COLOURS: &[Colour] = &[groove(
    Snare,
    100,
    &[
        (35.0, bars(&[8, 10], &[])),
        (25.0, bars(&[8, 10], &[(2, 45), (14, 45)])),
        (25.0, bars(&[12], &[(8, 50), (14, 50)])),
        (15.0, sure(&[8, 10, 24, 26, 30, 31])),
    ],
)];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (105, 122), (105, 122)]),
    forces(Snare, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.25, 5.75),
    band(Clap, 1.75, 4.5),
    band(Snare, 1.0, 4.75),
    band(Bass808, 1.25, 5.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 30.0),
    (Ending::Fill(Snare, &[240, 360]), 30.0),
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 20.0),
    (Ending::Fill(Clap, &[240, 360]), 20.0),
    (Ending::Kick(&[14]), 20.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Snare), 1.0), (Touch::Less(Bass808), 1.0)];
