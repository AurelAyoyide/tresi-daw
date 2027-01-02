//! Le West Coast bounce (YG, « Still Brazy ») au moteur unique : la fiche de la version 3, lue dans le son de trois morceaux.

use crate::maker::data::{ON_KICKS, band, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass, Clap, Hat, Kick, Perc};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois morceaux mesurés (docs/rythmes/RAP-2000.md)");
const HEARD: Proof = Proof::Heard("westbounce 3 validée (docs/rythmes/RAP-2000.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "westbounce",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, Perc, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(Perc, READ),
        sound(Bass, READ),
    ],
    tempo: known(bpm(92, 99, 110), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (4, 11),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 3,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 66.7), (3, 8.3), (5, 8.3), (7, 8.3), (10, 8.3)],
            glide: (0.25, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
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
/// Le kick de « Still Brazy » : 0, 6, 8, puis une seconde mesure plus légère.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(
        &[0, 6, 8, 22],
        &[(9, 15), (14, 15), (16, 55), (18, 55), (24, 75), (27, 15), (30, 15)],
    ),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le clap sur 2 et 4.
const WAYS: &[(f64, &[u8])] = &[(100.0, &[4, 12, 20, 28])];

/// La charleston qui respire : 2 et 10, puis deux paires collées.
const HATS: &[Manner] = &[manner(
    100.0,
    often(
        &[2, 10, 22, 30],
        &[
            (0, 35),
            (6, 12),
            (8, 35),
            (14, 12),
            (16, 25),
            (18, 40),
            (23, 80),
            (24, 25),
            (31, 80),
        ],
    ),
    0.0,
)];

/// La percussion, rare.
const COLOURS: &[Colour] = &[groove(Perc, 65, &[(35.0, often(&[], &[(7, 10), (31, 30)]))])];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (105, 122), (85, 105)]),
    forces(Clap, [(105, 122), (85, 105), (85, 105)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Perc, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 1.75, 5.5),
    band(Clap, 1.5, 2.75),
    band(Hat, 1.75, 6.5),
    band(Perc, 0.0, 1.75),
    band(Bass, 1.75, 5.5),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[11, 14]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[
    (Touch::Less(Hat), 1.0),
    (Touch::Less(Perc), 1.0),
    (Touch::Less(Bass), 1.0),
];
