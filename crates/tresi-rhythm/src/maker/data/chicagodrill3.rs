//! La drill de Chicago (Young Chop, Chief Keef) au moteur unique : la fiche de la version 2, lue dans trois projets.

use crate::maker::data::{ON_KICKS, band, eighths, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Crash, Hat, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois projets lus, dont deux de Young Chop (docs/rythmes/DRILL.md)");
const HEARD: Proof = Proof::Heard("chicagodrill 2 validée (docs/rythmes/DRILL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "chicagodrill",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Crash, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Crash, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(120, 135, 160), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 7),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 12,
        },
        Proof::Unverified("la 808 n'est sûre qu'à 70 % : un seul projet la décrit"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (1, 10.0), (3, 10.0), (-2, 10.0)],
            glide: (0.2, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
            ways: WAYS,
            over_kick: true,
            relay: None,
            calls_on: None,
            calls: &[],
        },
        READ,
    ),
    hats: known(HATS, READ),
    rolls: known(
        Rolls {
            kinds: &[(80, 2, 4.0), (80, 4, 1.0)],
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
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
/// Le kick de la version validée, ses coups tirés un par un.
const KICKS: &[Family] = &[Family {
    weight: 100.0,
    kick: often(&[0], &[(10, 55), (12, 40), (16, 25), (20, 50), (26, 30), (30, 25)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire et ses coups doux.
const WAYS: &[(f64, &[u8])] = &[
    (21.0, &[8, 18, 24]),
    (19.7, &[8, 24]),
    (7.6, &[2, 8, 18, 24]),
    (7.2, &[2, 8, 24]),
    (6.0, &[8, 18, 22, 24]),
    (5.5, &[8, 22, 24]),
    (5.1, &[8, 18, 24, 30]),
    (5.1, &[8, 14, 18, 24]),
    (5.0, &[8, 24, 30]),
    (4.6, &[8, 24, 28]),
    (4.6, &[8, 14, 24]),
    (4.5, &[8, 18, 24, 28]),
    (2.0, &[2, 8, 18, 24, 28]),
    (2.0, &[2, 8, 18, 22, 24]),
];

/// La charleston en croches, avec des roulements en triolets.
const HATS: &[Manner] = &[manner(100.0, eighths(0), 0.6)];

/// La cymbale « Lex Luger », 0, 12, 24.
const COLOURS: &[Colour] = &[groove(Crash, 71, &[(70.0, often(&[], &[(0, 70), (12, 40), (24, 40)]))])];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (35, 55), (35, 55)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(Crash, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.25, 4.0),
    band(Snare, 0.75, 4.0),
    band(Hat, 8.0, 10.25),
    band(Crash, 0.0, 2.25),
    band(Bass808, 0.25, 4.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[10]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 1.0), (Touch::Less(Bass808), 1.0)];
