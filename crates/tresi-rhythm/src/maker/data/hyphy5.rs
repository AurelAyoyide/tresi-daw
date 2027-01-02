//! Le hyphy de la Bay Area (2004 à 2008) au moteur unique : les ingrédients de la version 4, mesurés sur six morceaux.

use crate::maker::data::{ON_KICKS, SILENT, band, bars, cross, forces, groove, manner, often, sound, sure, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("six morceaux mesurés (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("hyphy 4 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "hyphy",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, Perc, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Perc, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(95, 101, 108), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 9),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 6,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (10, 10.0)],
            glide: (0.2, 0.0),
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
/// Les grosses caisses des six morceaux.
const KICKS: &[Family] = &cross::<6>(
    &[
        (20.0, often(&[0, 12, 16, 28], &[(9, 40), (10, 40)])),
        (15.0, often(&[0, 16], &[(3, 50), (6, 50), (22, 60), (28, 60)])),
        (20.0, often(&[0, 6, 10, 16, 22, 26], &[(13, 50), (14, 50), (30, 50)])),
        (15.0, often(&[0, 2, 16, 18], &[(10, 35), (24, 30), (29, 30)])),
        (15.0, often(&[0, 10, 16, 26], &[(14, 50), (27, 40), (30, 40)])),
        (15.0, often(&[0, 10, 16, 26], &[(11, 60), (13, 60), (23, 50), (29, 50)])),
    ],
    &[100.0],
);

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston, presque toujours absente.
const HATS: &[Manner] = &[
    manner(65.0, SILENT, 0.0),
    manner(20.0, often(&[0, 4, 8, 12, 16, 20, 24, 28], &[(26, 40), (30, 40)]), 0.0),
    manner(15.0, bars(&[15], &[]), 0.0),
];

/// Le coup juste avant le clap, et les percussions syncopées, la signature du genre.
const COLOURS: &[Colour] = &[
    groove(Snare, 25, &[(15.0, bars(&[3], &[])), (10.0, sure(&[19, 27]))]),
    groove(
        Perc,
        90,
        &[
            (30.0, often(&[3, 7, 9, 11, 19, 23, 25, 27], &[(30, 50)])),
            (20.0, often(&[10, 25, 26], &[(9, 50), (24, 40)])),
            (20.0, often(&[6, 10, 22, 26], &[(14, 40), (27, 60)])),
            (20.0, often(&[6, 9, 22, 25], &[(7, 60), (19, 50), (23, 50)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(55, 78), (55, 78), (55, 78)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Perc, [(55, 78), (85, 105), (85, 105)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.0, 4.75),
    band(Clap, 1.5, 2.75),
    band(Snare, 0.0, 2.0),
    band(Hat, 0.0, 6.0),
    band(Perc, 0.25, 5.25),
    band(Bass808, 1.0, 4.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Perc, &[0, 120, 240, 360]), 35.0),
    (Ending::Fill(Perc, &[240, 360]), 35.0),
    (Ending::Kick(&[10, 11, 13, 14]), 15.0),
    (Ending::Mute(&[Hat], 12), 15.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Snare), 1.0),
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
];
