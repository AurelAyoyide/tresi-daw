//! Le lo-fi au moteur unique : les ingrédients de la version 4, lus dans un tuto et mesurés sur sept morceaux.

use crate::maker::data::{
    ON_KICKS, band, bars, cross, eighths, forces, groove, held, manner, often, own_line, sound, usual,
};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Push, Rolls, Sheet, Skeleton,
    known,
};
use crate::note::TrackKey::{Bass, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un tuto lu et sept morceaux mesurés (docs/rythmes/RAP-SUD.md)");
const HEARD: Proof = Proof::Heard("lofi 4 validée (docs/rythmes/RAP-SUD.md)");
const GUIDE: Proof = Proof::Read("des guides de lo-fi (docs/rythmes/RAP-SUD.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "lofi",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Snare, Rim, Hat, OpenHat, Shaker, Perc, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Rim, GUIDE),
        sound(Hat, READ),
        sound(OpenHat, GUIDE),
        sound(Shaker, GUIDE),
        sound(Perc, GUIDE),
        sound(Bass, HEARD),
    ],
    tempo: known(bpm(66, 80, 92), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(58, READ),
    push: known(
        &[
            Push {
                key: Kick,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Hat,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Shaker,
                ticks: &[0, 30, 0, 30],
            },
            Push {
                key: Perc,
                ticks: &[0, 30, 0, 30],
            },
        ],
        READ,
    ),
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
        Proof::Unverified("ligne de basse estimée, aucune grille ne la donne"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 66.7), (3, 8.3), (5, 8.3), (7, 8.3), (10, 8.3)],
            glide: (0.0, 0.0),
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
            relay: Some(Rim),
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
    forms: known(usual::SPARE_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Hat, Shaker],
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
    version: 6,
    pitch: known(
        Pitch {
            glide: (0.2, 0.0),
            ..SHEET.pitch.value
        },
        Proof::Unverified("glissés écrits dans la fiche validée, jamais entendus"),
    ),
    ..SHEET
};
/// Les grosses caisses lues : 0 et 8, puis 0, 6, 10.
const KICKS: &[Family] = &cross::<12>(
    &[
        (30.0, often(&[0, 8, 16, 24], &[(30, 20)])),
        (30.0, often(&[0, 6, 10, 16, 22, 26], &[(30, 20)])),
        (25.0, often(&[0, 10, 16, 23, 26], &[(30, 20)])),
        (15.0, often(&[0, 6, 10, 16, 25, 26], &[(30, 20)])),
    ],
    &[45.0, 30.0, 25.0],
);

/// Les lignes de basse, estimées.
const LINES: &[Line] = &[
    held(7, own_line(bars(&[0, 10], &[]))),
    ON_KICKS,
    held(4, own_line(often(&[0, 7, 10, 16, 26], &[(30, 40)]))),
];

/// La caisse claire sur 2 et 4 ; quand elle se tait, le rim la remplace.
const WAYS: &[(f64, &[u8])] = &[(70.0, &[4, 12, 20, 28]), (30.0, &[])];

/// La charleston, en noires ou en croches.
const HATS: &[Manner] = &[
    manner(45.0, eighths(0), 0.0),
    manner(30.0, bars(&[0, 4, 8, 12], &[]), 0.0),
    manner(25.0, bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(7, 60), (15, 60)]), 0.0),
];

/// Le rim, l'ouverte, rare, le shaker, et un petit bois.
const COLOURS: &[Colour] = &[
    groove(Rim, 100, &[(30.0, bars(&[4, 12], &[]))]),
    groove(OpenHat, 25, &[(25.0, often(&[], &[(30, 80)]))]),
    groove(
        Shaker,
        50,
        &[
            (20.0, [100; 32]),
            (15.0, eighths(0)),
            (15.0, bars(&[2, 6, 10, 14], &[])),
        ],
    ),
    groove(
        Perc,
        45,
        &[
            (25.0, bars(&[], &[(11, 70)])),
            (20.0, often(&[], &[(19, 70), (30, 70)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Snare, [(105, 122), (85, 105), (85, 105)]),
    forces(Rim, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Shaker, [(55, 78), (55, 78), (35, 55)]),
    forces(Perc, [(35, 55), (35, 55), (35, 55)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.5, 4.25),
    band(Snare, 0.0, 3.25),
    band(Rim, 0.0, 3.0),
    band(Hat, 3.0, 10.5),
    band(OpenHat, 0.0, 1.25),
    band(Shaker, 0.0, 16.75),
    band(Perc, 0.0, 2.0),
    band(Bass, 1.5, 4.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Snare, &[0, 120, 240, 360]), 10.0),
    (Ending::Fill(Snare, &[240, 360]), 10.0),
    (Ending::Kick(&[9, 10, 14]), 26.7),
    (Ending::LowRun(&[10, 14]), 26.7),
    (Ending::Mute(&[Hat, OpenHat, Shaker], 12), 26.7),
];

/// Une section qui revient perd un coup hors des temps, ou gagne une note de basse.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Shaker), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Low, 1.0),
    (Touch::Less(Bass), 1.0),
];
