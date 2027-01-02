//! Le 3-step au moteur unique : les ingrédients de la version 3, lus dans un tuto et mesurés sur huit morceaux.

use crate::maker::data::{
    ON_KICKS, SILENT, band, bars, cross, forces, groove, held, manner, often, own_line, sound, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Clap, Conga, Hat, Kick, LogDrum, OpenHat, Rim, Shaker};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto lu et huit morceaux mesurés (docs/rythmes/AFRIQUE-DU-SUD.md)");
const HEARD: Proof = Proof::Heard("threestep 3 validée (docs/rythmes/AFRIQUE-DU-SUD.md)");
const GUIDE: Proof = Proof::Read("des guides sur la house sud-africaine (docs/rythmes/AFRIQUE-DU-SUD.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "threestep",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Rim, Shaker, Hat, OpenHat, Conga, LogDrum],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Rim, READ),
        sound(Shaker, GUIDE),
        sound(Hat, GUIDE),
        sound(OpenHat, GUIDE),
        sound(Conga, GUIDE),
        sound(LogDrum, HEARD),
    ],
    tempo: known(bpm(110, 118, 122), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(53, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (6, 7),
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
        Proof::Unverified("les notes du log drum ne sont pas lues"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (3, 10.0), (5, 10.0), (-2, 10.0)],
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
            moving: &[Rim, Shaker, Hat, OpenHat, Conga],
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
    version: 5,
    pitch: known(
        Pitch {
            glide: (0.3, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Le kick 0, 4, 12, et ses variantes.
const KICKS: &[Family] = &cross::<15>(
    &[
        (35.0, often(&[0, 4, 12, 16, 20, 28], &[(30, 20)])),
        (20.0, often(&[0, 4, 10, 16, 20, 26], &[(30, 20)])),
        (15.0, often(&[0, 4, 12, 16, 20, 26], &[(30, 20)])),
        (15.0, often(&[0, 10, 12, 16, 20, 28], &[(30, 20)])),
        (15.0, often(&[0, 4, 8, 16, 20, 24], &[(30, 20)])),
    ],
    &[40.0, 35.0, 25.0],
);

/// Les lignes de log drum, estimées.
const LINES: &[Line] = &[
    held(2, own_line(often(&[0, 7, 10, 14, 16, 23, 26], &[(31, 40)]))),
    held(2, own_line(often(&[0, 4, 8, 12, 16, 20, 24], &[(27, 60), (30, 60)]))),
    ON_KICKS,
];

/// Le clap.
const WAYS: &[(f64, &[u8])] = &[(62.0, &[4, 12, 20, 28]), (30.0, &[12, 28]), (8.0, &[4, 12, 20, 28, 31])];

/// La charleston, une boucle sur deux.
const HATS: &[Manner] = &[manner(75.0, SILENT, 0.0), manner(25.0, bars(&[2, 6, 10, 14], &[]), 0.0)];

/// Le rim, le shaker, l'ouverte et les congas.
const COLOURS: &[Colour] = &[
    groove(
        Rim,
        80,
        &[
            (
                35.0,
                often(
                    &[],
                    &[(2, 90), (7, 90), (10, 90), (18, 90), (23, 90), (26, 90), (31, 80)],
                ),
            ),
            (25.0, often(&[], &[(7, 90), (10, 90), (23, 90), (31, 90)])),
            (20.0, often(&[], &[(7, 90), (23, 90), (26, 90), (31, 90)])),
        ],
    ),
    groove(
        Shaker,
        100,
        &[
            (70.0, [100; 32]),
            (30.0, bars(&[0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15], &[])),
        ],
    ),
    groove(OpenHat, 30, &[(30.0, bars(&[2, 6, 10, 14], &[]))]),
    groove(
        Conga,
        65,
        &[
            (
                35.0,
                often(
                    &[],
                    &[
                        (2, 90),
                        (7, 90),
                        (15, 90),
                        (18, 90),
                        (23, 90),
                        (26, 60),
                        (29, 60),
                        (31, 90),
                    ],
                ),
            ),
            (30.0, often(&[], &[(10, 90), (15, 90), (23, 85), (25, 85), (26, 85)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Rim, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(35, 55), (85, 105), (35, 55)]),
    forces(Hat, [(55, 78), (85, 105), (55, 78)]),
    forces(OpenHat, [(55, 78), (85, 105), (55, 78)]),
    forces(Conga, [(55, 78), (55, 78), (55, 78)]),
    forces(LogDrum, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 2.5, 4.25),
    band(Clap, 0.5, 3.5),
    band(Rim, 0.0, 4.25),
    band(Shaker, 11.75, 16.75),
    band(Hat, 0.0, 5.0),
    band(OpenHat, 0.0, 5.0),
    band(Conga, 0.0, 4.75),
    band(LogDrum, 2.5, 5.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 12.5),
    (Ending::Fill(Clap, &[240, 360]), 12.5),
    (Ending::Kick(&[10, 14]), 25.0),
    (Ending::LowRun(&[10, 14]), 25.0),
    (Ending::Mute(&[Shaker, Hat, OpenHat], 12), 25.0),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Rim), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Conga), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(LogDrum), 1.0),
];
