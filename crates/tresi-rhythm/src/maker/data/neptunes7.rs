//! Le son des Neptunes (Clipse, Nelly, Jay-Z) au moteur unique : les ingrédients de la version 6, lus dans sept modèles.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, cross, forces, groove, manner, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Cowbell, Hat, Kick, Rim, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux morceaux, trois boucles et deux tutos lus (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("neptunes 6 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "neptunes",
    version: 7,
    validated_on: None,
    tracks: &[Kick, Snare, Rim, Hat, Cowbell, Shaker, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Rim, READ),
        sound(Hat, READ),
        sound(Cowbell, READ),
        sound(Shaker, READ),
        sound(Bass, READ),
    ],
    tempo: known(bpm(88, 98, 108), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(54, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 10),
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
            degrees: &[(0, 70.0), (3, 10.0), (7, 10.0), (10, 10.0)],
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
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Rim, Cowbell, Shaker],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Les grosses caisses des sept modèles.
const KICKS: &[Family] = &cross::<7>(
    &[
        (16.0, often(&[0, 14, 16, 30], &[(15, 45), (24, 50), (31, 50)])),
        (14.0, often(&[0, 8, 16, 24], &[(9, 60), (21, 60), (25, 60)])),
        (14.0, often(&[0, 3, 16, 19, 26], &[(6, 45), (10, 45), (22, 35)])),
        (14.0, often(&[0, 16], &[(13, 40), (28, 50), (29, 50)])),
        (14.0, often(&[0, 2, 6, 9, 16, 18, 22, 25], &[(28, 40), (29, 40)])),
        (14.0, often(&[0, 10, 16], &[(26, 70)])),
        (14.0, often(&[0, 3, 6, 10, 16, 19, 22], &[(26, 35), (29, 35)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire sèche, sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston, rare.
const HATS: &[Manner] = &[
    manner(45.0, SILENT, 0.0),
    manner(25.0, often(&[6, 9, 10, 22, 25, 26, 29, 30], &[(13, 50), (14, 50)]), 0.0),
    manner(15.0, bars(&[2, 6, 10, 14], &[]), 0.0),
    manner(15.0, bars(&[0, 8], &[]), 0.0),
];

/// Le rim, la cloche décalée et le shaker lâche.
const COLOURS: &[Colour] = &[
    groove(
        Rim,
        50,
        &[(25.0, often(&[7, 23], &[(30, 60)])), (25.0, sure(&[7, 23, 29]))],
    ),
    groove(
        Cowbell,
        60,
        &[
            (30.0, sure(&[6, 11, 22, 26, 27])),
            (30.0, often(&[2, 6, 7, 14, 18, 22, 23], &[(25, 60), (26, 60)])),
        ],
    ),
    groove(
        Shaker,
        45,
        &[
            (
                25.0,
                sure(&[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 31]),
            ),
            (20.0, bars(&[2, 6, 10, 14], &[])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Snare, [(105, 122), (85, 105), (85, 105)]),
    forces(Rim, [(35, 55), (35, 55), (85, 105)]),
    forces(Hat, [(35, 55), (35, 55), (35, 55)]),
    forces(Cowbell, [(35, 55), (85, 105), (85, 105)]),
    forces(Shaker, [(85, 105), (35, 55), (35, 55)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 5.5),
    band(Snare, 1.5, 2.75),
    band(Rim, 0.0, 2.75),
    band(Hat, 0.0, 5.75),
    band(Cowbell, 0.0, 5.75),
    band(Shaker, 0.0, 9.25),
    band(Bass, 0.75, 5.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Cowbell, &[0, 120, 240, 360]), 20.0),
    (Ending::Fill(Cowbell, &[240, 360]), 20.0),
    (Ending::Fill(Rim, &[0, 120, 240, 360]), 15.0),
    (Ending::Fill(Rim, &[240, 360]), 15.0),
    (Ending::Kick(&[9, 10, 13, 14, 15]), 15.0),
    (Ending::Mute(&[Hat, Shaker], 12), 15.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Cowbell), 1.0),
    (Touch::Less(Shaker), 1.0),
];
