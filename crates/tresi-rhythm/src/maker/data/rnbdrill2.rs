//! La R&B drill au moteur unique : le motif de la drill de Brooklyn à moitié vitesse, comme dans la version 1.

use crate::maker::data::{ON_KICKS, SILENT, band, forces, groove, manner, often, sound, usual};
use crate::maker::form::{Ending, Touch};
use crate::maker::sheet::{
    Answer, Backbeat, Band, Colour, Family, Forces, Line, Low, Manner, Pitch, Proof, Rolls, Sheet, Skeleton, known,
};
use crate::note::TrackKey::{Bass808, Crash, Hat, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("trois projets de drill de Brooklyn ; aucune source propre au style (docs/rythmes/DRILL.md)");
const HEARD: Proof = Proof::Heard("rnbdrill 1 validée (docs/rythmes/DRILL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "rnbdrill",
    version: 2,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Crash, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Crash, READ),
        sound(Bass808, READ),
    ],
    tempo: known(
        bpm(70, 80, 92),
        Proof::Unverified("aucune source propre : le tempo lent vient de l'oreille de l'utilisateur"),
    ),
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
            longest: 8,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 68.8), (3, 6.3), (5, 6.3), (7, 6.3), (8, 6.3), (-2, 6.3)],
            glide: (0.35, 0.0),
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
            kinds: &[(60, 2, 4.0), (60, 4, 1.0)],
            starts: &[(8, 1.0), (10, 1.0), (12, 1.0)],
            most: 4,
        },
        HEARD,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::SPARE_FORMS, usual::NO_FORM),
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
    kick: often(&[0], &[(2, 35), (3, 25), (16, 25), (24, 25), (26, 45), (28, 40)]),
    line: 0,
}];

/// Les lignes de basse de la version validée.
const LINES: &[Line] = &[ON_KICKS];

/// La caisse claire et ses coups doux.
const WAYS: &[(f64, &[u8])] = &[(51.4, &[8, 30]), (48.6, &[8, 24, 30])];

/// La charleston clairsemée, avec trois doubles croches avant le temps.
const HATS: &[Manner] = &[
    manner(
        85.0,
        often(
            &[0, 6, 16],
            &[
                (2, 35),
                (3, 35),
                (8, 25),
                (12, 60),
                (13, 45),
                (14, 60),
                (19, 70),
                (22, 35),
                (24, 70),
                (25, 45),
                (28, 60),
                (29, 45),
                (30, 60),
            ],
        ),
        0.51,
    ),
    manner(15.0, SILENT, 0.0),
];

/// La cymbale, au début de la phrase.
const COLOURS: &[Colour] = &[groove(Crash, 81, &[(70.0, often(&[], &[(0, 60), (8, 25)]))])];

/// Les vélocités de la version validée, du plus fort au plus doux.
const FORCES: &[Forces] = &[
    forces(Kick, [(105, 122), (85, 105), (85, 105)]),
    forces(Snare, [(105, 122), (105, 122), (35, 55)]),
    forces(Hat, [(85, 105), (85, 105), (55, 78)]),
    forces(Crash, [(55, 78), (55, 78), (55, 78)]),
    forces(Bass808, [(100, 118), (100, 118), (90, 110)]),
];

/// Les coups par mesure comptés dans 900 boucles de la version validée, avec un peu de marge.
const DENSITY: &[Band] = &[
    band(Kick, 0.25, 4.0),
    band(Snare, 0.75, 2.25),
    band(Hat, 0.0, 8.75),
    band(Crash, 0.0, 1.75),
    band(Bass808, 0.25, 4.0),
];

/// La fin de phrase : ses remplissages, sinon un petit changement.
const ENDINGS: &[(Ending, f64)] = &[(Ending::Kick(&[10, 12]), 50.0), (Ending::Mute(&[Hat], 12), 50.0)];

/// Une section qui revient perd un coup hors des temps.
const TOUCHES: &[(Touch, f64)] = &[(Touch::Less(Hat), 1.0), (Touch::Less(Bass808), 1.0)];
