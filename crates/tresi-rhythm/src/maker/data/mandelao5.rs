//! Le mandelão et l'automotivo de São Paulo au moteur unique : les ingrédients de la version 4, lus dans cinq modèles.

use crate::maker::data::{ON_KICKS, band, bars, cross, forces, groove, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Kick, Perc};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois bases et deux instrumentales, mesurées (docs/rythmes/FUNK-BRESILIEN.md)");
const HEARD: Proof = Proof::Heard("mandelao 4 validée (docs/rythmes/FUNK-BRESILIEN.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "mandelao",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(125, 130, 140), READ),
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
            near: false,
            longest: 4,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (1, 12.5), (-2, 12.5)],
            glide: (0.3, 0.0),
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
            moving: &[Perc],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le grave : 0 et 8, ou un kick sur chaque temps.
const KICKS: &[Family] = &cross::<5>(
    &[
        (25.0, often(&[0, 8, 16, 24], &[(26, 50), (28, 50)])),
        (20.0, often(&[0, 4, 10, 16, 20, 26], &[(30, 45)])),
        (20.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 40)])),
        (15.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(23, 35)])),
        (20.0, often(&[0, 15, 16, 31], &[(26, 40)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Les frappes, avec toujours le 6.
const WAYS: &[(f64, &[u8])] = &[
    (30.3, &[3, 6, 10, 12, 19, 22, 26, 28]),
    (18.3, &[3, 6, 10, 19, 22, 26, 28]),
    (16.0, &[3, 6, 10, 12, 19, 22, 26, 28, 30]),
    (15.0, &[3, 6, 12, 19, 22, 26, 28]),
    (8.0, &[3, 6, 10, 19, 22, 26, 28, 31]),
    (6.3, &[3, 6, 10, 19, 22, 26]),
    (6.3, &[3, 6, 10, 12, 19, 22, 26]),
];

/// Les petits coups.
const COLOURS: &[Colour] = &[groove(
    Perc,
    80,
    &[
        (30.0, bars(&[8], &[])),
        (25.0, bars(&[2, 7], &[(8, 45), (14, 45)])),
        (25.0, often(&[14, 25], &[(30, 60)])),
    ],
)];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (105, 122), (105, 122)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.5, 5.25),
    band(Clap, 2.75, 5.5),
    band(Perc, 0.0, 4.5),
    band(Bass808, 1.5, 5.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 30.0),
    (Ending::Fill(Clap, &[240, 360]), 30.0),
    (Ending::Fill(Perc, &[0, 120, 240, 360]), 20.0),
    (Ending::Fill(Perc, &[240, 360]), 20.0),
    (Ending::Kick(&[10, 14]), 20.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Perc), 1.0), (Touch::Less(Bass808), 1.0)];
