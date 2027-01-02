//! L'afro-dancehall (« BADMAN GANGSTA ») au moteur unique : la fiche de la version 2, lue dans un seul projet.

use crate::maker::data::{ON_KICKS, band, bars, forces, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Hat, Kick, Rim};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("un seul projet lu, celui de DJ Toka (docs/rythmes/DANCEHALL.md)");
const HEARD: Proof = Proof::Heard("afrodancehall 2 validée (docs/rythmes/DANCEHALL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "afrodancehall",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Rim, Hat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Rim, READ),
        sound(Hat, READ),
        sound(Bass808, HEARD),
    ],
    tempo: known(bpm(92, 97, 112), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (2, 4),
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
            degrees: &[(0, 70.0), (3, 10.0), (5, 10.0), (7, 10.0)],
            glide: (0.1, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Rim,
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
            calls: 40,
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
    variety: known(0.6, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick 0, puis 11 et 13.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0, 27], &[(24, 35), (29, 60)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// Le rim : 6 et 14, et le 3 une mesure sur deux.
const WAYS: &[(f64, &[u8])] = &[(50.2, &[6, 14, 19, 22, 30]), (49.8, &[6, 14, 22, 30])];

/// La charleston 0, 3, 6, 9, 11, 13, 14, et son petit roulement.
const HATS: &[Manner] = &[manner(100.0, bars(&[0, 3, 6, 9, 11, 13, 14], &[]), 0.0)];

/// Les autres pistes : leur part des boucles, puis leurs manières.
const COLOURS: &[Colour] = &[];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (105, 122)]),
    forces(Rim, [(85, 105), (105, 122), (85, 105)]),
    forces(Hat, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.75, 2.75),
    band(Rim, 1.75, 3.25),
    band(Hat, 6.5, 8.25),
    band(Bass808, 0.75, 2.75),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[
    (Ending::Fill(Hat, &[0, 120, 240, 360]), 50.0),
    (Ending::Fill(Hat, &[240, 360]), 50.0),
    (Ending::Kick(&[11, 13]), 10.0),
    (Ending::Mute(&[Hat], 12), 10.0),
];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 1.0), (Touch::Less(Bass808), 1.0)];
