//! Le phonk brésilien (montagem de São Paulo) au moteur unique : les ingrédients de la version 5, mesurés sur neuf morceaux et un kit.

use crate::maker::data::{ON_KICKS, band, bars, cross, forces, groove, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Kick, Perc};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("neuf morceaux et une batterie seule, mesurés (docs/rythmes/PHONK-BRESILIEN.md)");
const HEARD: Proof = Proof::Heard("brphonk 5 validée (docs/rythmes/PHONK-BRESILIEN.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "brphonk",
    version: 6,
    validated_on: None,
    tracks: &[Kick, Clap, Cowbell, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Cowbell, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(110, 130, 142), READ),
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
            degrees: &[(0, 75.0), (1, 12.5), (7, 12.5)],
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
            relay: None,
            calls_on: None,
            calls: &[],
        },
        Proof::Unverified("le clap est mal séparé de la cloche dans les morceaux mixés"),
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
            moving: &[Cowbell],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le grave : sur chaque temps avec ses levées, ou une grosse 808 sur le 1.
const KICKS: &[Family] = &cross::<6>(
    &[
        (
            20.0,
            often(&[0, 3, 4, 8, 12, 16, 20, 24, 28], &[(19, 45), (26, 45), (27, 45)]),
        ),
        (20.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(30, 75)])),
        (15.0, bars(&[0, 4, 8, 12], &[(6, 45), (14, 45)])),
        (15.0, bars(&[0], &[(4, 55), (8, 55), (12, 55), (14, 55)])),
        (15.0, bars(&[0], &[(3, 55), (6, 55)])),
        (15.0, often(&[0, 16], &[(4, 40), (9, 40)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap à part, absent deux boucles sur trois.
const WAYS: &[(f64, &[u8])] = &[
    (65.0, &[]),
    (15.0, &[10, 26]),
    (10.0, &[11, 15, 27, 31]),
    (10.0, &[2, 12, 18, 28]),
];

/// La cloche, la mélodie du genre, et les petites frappes, rares.
const COLOURS: &[Colour] = &[
    groove(
        Cowbell,
        100,
        &[
            (25.0, bars(&[0, 3, 6, 10], &[(14, 50)])),
            (15.0, sure(&[0, 3, 6, 10, 12, 14, 16, 19, 22, 24, 26, 28, 30])),
            (
                15.0,
                often(&[0, 3, 6, 19, 22, 26, 28], &[(2, 60), (8, 60), (14, 60), (30, 60)]),
            ),
            (15.0, sure(&[0, 10, 12, 16, 19, 22, 24, 26, 28])),
            (15.0, often(&[0, 2, 4, 8, 16, 18, 20, 22], &[(15, 60), (29, 60)])),
            (15.0, bars(&[0, 4, 6, 8, 10, 12], &[(5, 60), (13, 60)])),
        ],
    ),
    groove(Perc, 35, &[(20.0, sure(&[15, 23])), (15.0, sure(&[31]))]),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(85, 105), (85, 105), (55, 78)]),
    forces(Cowbell, [(105, 122), (105, 122), (105, 122)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 6.25),
    band(Clap, 0.0, 2.75),
    band(Cowbell, 3.5, 8.25),
    band(Perc, 0.0, 2.0),
    band(Bass808, 0.75, 6.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Cowbell, &[0, 120, 240, 360]), 25.0),
    (Ending::Fill(Cowbell, &[240, 360]), 25.0),
    (Ending::Kick(&[14]), 25.0),
    (Ending::Mute(&[Cowbell], 12), 25.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Cowbell), 1.0), (Touch::Less(Perc), 1.0)];
