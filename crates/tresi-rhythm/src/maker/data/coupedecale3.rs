//! Le coupé-décalé au moteur unique : les ingrédients de la version 2, lus dans deux projets.

use crate::maker::data::{band, bars, cross, forces, groove, often, own_line, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Pitch, Proof, Push, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Conga, Kick, Rim, Shaker, Snap, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux projets lus (docs/rythmes/AFRO.md)");
const HEARD: Proof = Proof::Heard("coupedecale 2 validée (docs/rythmes/AFRO.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "coupedecale",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Rim, Snare, Conga, Snap, Shaker, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Rim, READ),
        sound(Snare, READ),
        sound(Conga, READ),
        sound(Snap, READ),
        sound(Shaker, READ),
        sound(Bass, HEARD),
    ],
    tempo: known(bpm(128, 135, 150), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(
        &[
            Push {
                key: Conga,
                ticks: &[0, 60, 0, 0],
            },
            Push {
                key: Snap,
                ticks: &[0, 90, 0, 0],
            },
        ],
        READ,
    ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 8),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 4,
        },
        Proof::Unverified("la basse n'est lue dans aucun projet"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (-2, 10.0)],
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
            kick: 0,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Snare, Conga, Snap, Shaker],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick sur chaque temps.
const KICKS: &[Family] = &cross::<1>(&[(100.0, bars(&[0, 4, 8, 12], &[]))], &[100.0]);

/// La ligne de basse, supposée.
const LINES: &[Line] = &[own_line(often(&[0, 16], &[(6, 50), (8, 50), (24, 50), (30, 50)]))];

/// Le rim sur la clave doublée : 0, 3, 6, 7, 10, 12.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[0, 3, 6, 7, 10, 12, 16, 19, 22, 23, 26, 28])];

/// La caisse claire et ses notes douces, la conga, le claquement en croches pointées et le shaker.
const COLOURS: &[Colour] = &[
    groove(
        Snare,
        100,
        &[
            (30.0, sure(&[3, 6, 7, 10, 19, 22, 23, 26, 28])),
            (25.0, bars(&[0, 3, 6, 7, 10, 12], &[])),
            (
                25.0,
                sure(&[0, 3, 6, 7, 9, 10, 12, 13, 16, 19, 22, 23, 24, 25, 26, 27, 28, 29, 31]),
            ),
            (20.0, sure(&[3, 6, 7, 10, 16, 19, 22, 23, 26, 28, 29, 30, 31])),
        ],
    ),
    groove(
        Conga,
        85,
        &[
            (40.0, bars(&[0, 1, 3, 5, 8, 9, 11, 13], &[])),
            (25.0, sure(&[0, 1, 3, 8, 9, 11, 16, 17, 19, 21, 24, 25, 27, 29])),
            (20.0, sure(&[0, 1, 3, 5, 8, 9, 11, 13, 16, 17, 19, 21, 24])),
        ],
    ),
    groove(
        Snap,
        60,
        &[
            (35.0, bars(&[0, 1, 3, 9, 12], &[])),
            (25.0, sure(&[0, 1, 3, 16, 17, 19, 25, 28])),
        ],
    ),
    groove(
        Shaker,
        55,
        &[
            (35.0, [100; 32]),
            (20.0, bars(&[0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 15], &[])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Rim, [(85, 105), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (105, 122)]),
    forces(Conga, [(85, 105), (55, 78), (85, 105)]),
    forces(Snap, [(85, 105), (55, 78), (85, 105)]),
    forces(Shaker, [(35, 55), (55, 78), (35, 55)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 3.25, 4.75),
    band(Rim, 5.25, 7.0),
    band(Snare, 4.0, 10.5),
    band(Conga, 0.0, 9.25),
    band(Snap, 0.0, 6.0),
    band(Shaker, 0.0, 16.75),
    band(Bass, 0.75, 3.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 32.5),
    (Ending::Fill(Snare, &[240, 360]), 32.5),
    (Ending::Fill(Conga, &[0, 120, 240, 360]), 17.5),
    (Ending::Fill(Conga, &[240, 360]), 17.5),
    (Ending::Kick(&[10, 14]), 6.7),
    (Ending::LowRun(&[10, 14]), 6.7),
    (Ending::Mute(&[Shaker], 12), 6.7),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Less(Snap), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
