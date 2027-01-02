//! Le ratchet (YG, DJ Mustard) au moteur unique : les ingrédients de la version 3, mesurés sur sept instrumentales.

use crate::maker::data::{ON_KICKS, band, bars, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Voice};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("sept instrumentales mesurées et trois tutos (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("ratchet 3 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "ratchet",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, OpenHat, Voice, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Voice, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(84, 97, 104), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (5, 9),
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
            degrees: &[(0, 66.7), (3, 8.3), (5, 8.3), (7, 8.3), (10, 8.3)],
            glide: (0.1, 0.0),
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
            kinds: &[(60, 2, 4.0), (60, 4, 1.0)],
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
/// Les grosses caisses des sept morceaux ; 0, 6, 10 dans cinq.
const KICKS: &[Family] = &[
    Family {
        weight: 14.3,
        kick: often(&[0, 6, 10, 16, 22, 26], &[(28, 50)]),
        line: 0,
    },
    Family {
        weight: 14.3,
        kick: often(&[0, 8, 16, 24, 30], &[(1, 60), (14, 60), (22, 40), (27, 40)]),
        line: 0,
    },
    Family {
        weight: 14.3,
        kick: often(&[0, 7, 16, 23, 26], &[(10, 60), (19, 30)]),
        line: 0,
    },
    Family {
        weight: 14.3,
        kick: often(&[0, 6, 10, 16, 22, 26], &[(27, 50)]),
        line: 0,
    },
    Family {
        weight: 14.3,
        kick: often(&[0, 6, 10, 16, 22, 26], &[(20, 40)]),
        line: 0,
    },
    Family {
        weight: 14.3,
        kick: often(&[0, 6, 10, 16, 22, 26], &[(12, 50), (18, 30), (20, 30)]),
        line: 0,
    },
    Family {
        weight: 14.3,
        kick: often(&[0, 6, 16, 22, 26], &[(3, 60), (10, 60), (29, 50)]),
        line: 0,
    },
];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// Les croches, plus légères dans deux morceaux.
const HATS: &[Manner] = &[
    manner(14.3, bars(&[0, 2, 4, 6, 10, 12, 14], &[(8, 60)]), 0.6),
    manner(14.3, bars(&[0, 4, 8, 12], &[(2, 60), (6, 60), (10, 60), (14, 60)]), 0.6),
    manner(14.3, bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(11, 40), (15, 40)]), 0.6),
    manner(14.3, bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(15, 30)]), 0.6),
    manner(
        14.3,
        bars(&[], &[(0, 70), (4, 70), (6, 50), (8, 70), (10, 50), (12, 70)]),
        0.6,
    ),
    manner(14.3, bars(&[0, 2, 4, 6, 8, 10, 12, 14], &[(11, 40)]), 0.6),
    manner(
        14.3,
        bars(
            &[],
            &[
                (0, 70),
                (2, 40),
                (4, 70),
                (6, 40),
                (8, 70),
                (10, 40),
                (12, 70),
                (14, 40),
            ],
        ),
        0.6,
    ),
];

/// L'ouverte, rare, et la voix « hey » sur les contretemps.
const COLOURS: &[Colour] = &[
    groove(OpenHat, 36, &[(28.6, bars(&[], &[(6, 35)]))]),
    groove(
        Voice,
        59,
        &[
            (10.0, bars(&[6, 10, 14], &[(2, 50)])),
            (8.6, bars(&[], &[(6, 60), (10, 60), (14, 60)])),
            (7.1, bars(&[], &[(10, 60)])),
            (10.0, bars(&[10], &[])),
            (4.3, bars(&[], &[(6, 40), (14, 40)])),
            (10.0, bars(&[2, 6, 10, 14], &[])),
            (8.6, bars(&[], &[(6, 70), (10, 70), (14, 70)])),
        ],
    ),
];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (105, 122)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(OpenHat, [(55, 78), (55, 78), (55, 78)]),
    forces(Voice, [(55, 78), (85, 105), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 2.25, 5.25),
    band(Clap, 1.5, 3.5),
    band(Hat, 2.0, 11.5),
    band(OpenHat, 0.0, 1.75),
    band(Voice, 0.0, 4.75),
    band(Bass808, 2.25, 5.25),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Clap, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Clap, &[240, 360]), 50.0),
    (Ending::Kick(&[10, 11, 13, 14]), 50.0),
    (Ending::Mute(&[Hat, OpenHat], 12), 50.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(OpenHat), 1.0),
    (Touch::Less(Voice), 1.0),
];
